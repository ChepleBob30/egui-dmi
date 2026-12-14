//! DMI 组件：对 egui 基础控件的声明式封装，统一颜色与圆角风格。
//! DMI widgets: declarative wrappers over egui base widgets.

use crate::dmi::observe::{self, DMIBasics, DMIFlags, DMIWidgetSnapshot};
use crate::dmi::state;
use crate::dmi::widgets as state_overrides;
use crate::ui::design::DesignLanguages;
use crate::ui::id::{self, DMIId, DMIWidgetKind};
use egui::emath::Numeric;
use egui::{
    Color32, ComboBox, Id, IdSalt, Margin, RadioButton, Response, RichText, Sense, Stroke,
    StrokeKind, TextEdit, TextStyle, TextWrapMode, Ui, WidgetText,
};
use serde_json::Value;
use std::collections::HashMap;
use std::ops::RangeInclusive;
use std::sync::{Mutex, OnceLock};

/// 登记要求显式名称；没有名称的组件返回 SYSTEM，不写入条目。
/// Registration needs an explicit name; unnamed widgets stay unregistered.
fn register(egui_id: Id, kind: DMIWidgetKind, name: &Option<String>) -> DMIId {
    let Some(given) = name else {
        return DMIId::SYSTEM;
    };
    id::allocate(egui_id, kind, given.as_str())
}

/// 取回并处理发给该编号的 State 请求。
/// 通用校验通过后执行组件专属预检，全部合法才写入并回 OK；
/// 返回 clicked 与 changed 两个一次性触发标志。
/// Handles one pending state request; returns one-shot trigger flags.
fn handle_state(
    dmi_id: DMIId,
    accepted: &[state::DMIStateArgument],
    frame: state::DMIFrameState,
    mut check_value: impl FnMut(&str, &Value) -> Result<(), state::DMIValueError>,
    mut bind: impl FnMut(&str, &Value),
) -> (bool, bool) {
    let Some((values, reply, complexity)) = state::take_validated(dmi_id, accepted, frame) else {
        return (false, false);
    };
    for (name, value) in &values {
        if let Err(error) = check_value(name, value) {
            let _ = reply.send(state::argument_invalid(name, dmi_id, error, complexity));
            return (false, false);
        }
    }
    let applied = state::apply_common(dmi_id, accepted, &values);
    for (name, value) in &applied.bindings {
        bind(name, value);
    }
    state::reply_ok(reply);
    (applied.clicked, applied.changed)
}

/// 读取覆盖表中本帧生效的可见性。 / Reads the effective visibility flag.
fn visible_effective(known_id: Option<DMIId>, declared: bool) -> bool {
    match known_id.and_then(|probe| state_overrides::bool_override(probe, "visible")) {
        Some(value) => value,
        None => declared,
    }
}

/// 读取覆盖表中本帧生效的可用性。 / Reads the effective enablement flag.
fn enabled_effective(known_id: Option<DMIId>, declared: bool) -> bool {
    if !declared {
        return false;
    }
    known_id
        .and_then(|probe| state_overrides::bool_override(probe, "enabled"))
        .unwrap_or(true)
}

/// 焦点覆盖是否要求获得键盘焦点。 / Whether the focus override asks for keyboard focus.
fn focus_requested(known_id: DMIId) -> bool {
    state_overrides::bool_override(known_id, "focused") == Some(true)
}

/// 读取覆盖表中本帧生效的主文本。 / Reads the effective primary text.
fn text_effective(known_id: Option<DMIId>, declared: &str) -> String {
    known_id
        .and_then(|probe| state_overrides::string_override(probe, "widget_text"))
        .unwrap_or_else(|| declared.to_owned())
}

/// 按"父名称_选项文本"找到子项的已登记编号；父名称为空时返回 None。
/// Resolves a child record id; an unnamed parent has no child ids.
fn option_known(base_name: &str, option: &str) -> Option<DMIId> {
    if base_name.is_empty() {
        return None;
    }
    id::id_by_name(&format!("{base_name}_{}", child_slot(base_name, option)))
}

/// 弹出层选项行：覆盖值决定显示文本、禁用与隐藏绘制。
/// Popup option row; overrides decide text, enablement and painting.
fn option_row(ui: &mut Ui, base_name: &str, option: &str, is_selected: bool) -> (String, Response) {
    let known = option_known(base_name, option);
    let shown = text_effective(known, option);
    let row_enabled = enabled_effective(known, true);
    let row_visible = visible_effective(known, true);
    let response = if row_visible {
        ui.add_enabled(
            row_enabled,
            egui::Button::selectable(is_selected, shown.as_str()),
        )
    } else {
        ui.scope_builder(egui::UiBuilder::new().invisible(), |ui| {
            ui.add_enabled(
                row_enabled,
                egui::Button::selectable(is_selected, shown.as_str()),
            )
        })
        .inner
    };
    (shown, response)
}

/// 弹出层组头行：只有显示文本可被覆盖，其余跟随父级状态。
/// Header row; only the display text is overridable.
fn header_row(ui: &mut Ui, base_name: &str, group_name: &str) -> (String, Response) {
    let shown = text_effective(option_known(base_name, group_name), group_name);
    let response =
        ui.add(egui::Label::new(RichText::new(shown.clone()).weak().small()).selectable(false));
    (shown, response)
}

/// 各组件的 State 受理表：每一格写入都有真实效果，表外一律拒绝。
/// Per-widget state tables; each entry has a real effect, others refused.
const BUTTON_ARGS: [state::DMIStateArgument; 5] = [
    state::TEXT_OVERRIDE_ARG,
    state::ENABLED_ARG,
    state::VISIBLE_ARG,
    state::CLICKED_ARG,
    state::FOCUSED_ARG,
];
const LABEL_ARGS: [state::DMIStateArgument; 3] = [
    state::TEXT_OVERRIDE_ARG,
    state::ENABLED_ARG,
    state::VISIBLE_ARG,
];
const FIELD_ARGS: [state::DMIStateArgument; 6] = [
    state::TEXT_BINDING_ARG,
    state::ENABLED_ARG,
    state::VISIBLE_ARG,
    state::CLICKED_ARG,
    state::FOCUSED_ARG,
    state::CHANGED_ARG,
];
const CHECKBOX_ARGS: [state::DMIStateArgument; 7] = [
    state::CHECKED_ARG,
    state::TEXT_OVERRIDE_ARG,
    state::ENABLED_ARG,
    state::VISIBLE_ARG,
    state::CLICKED_ARG,
    state::FOCUSED_ARG,
    state::CHANGED_ARG,
];
const RADIO_ARGS: [state::DMIStateArgument; 7] = [
    state::SELECTED_ARG,
    state::TEXT_OVERRIDE_ARG,
    state::ENABLED_ARG,
    state::VISIBLE_ARG,
    state::CLICKED_ARG,
    state::FOCUSED_ARG,
    state::CHANGED_ARG,
];
/// 单选组成员：启用与可见跟随组父编号，点选与文本覆盖归自己。
/// Members inherit enablement and visibility from the group parent.
const RADIO_MEMBER_ARGS: [state::DMIStateArgument; 4] = [
    state::TEXT_OVERRIDE_ARG,
    state::CLICKED_ARG,
    state::FOCUSED_ARG,
    state::CHANGED_ARG,
];
const RADIO_GROUP_ARGS: [state::DMIStateArgument; 3] =
    [state::CURRENT_ARG, state::ENABLED_ARG, state::VISIBLE_ARG];
const SELECT_ARGS: [state::DMIStateArgument; 6] = [
    state::CURRENT_ARG,
    state::ENABLED_ARG,
    state::VISIBLE_ARG,
    state::CLICKED_ARG,
    state::FOCUSED_ARG,
    state::CHANGED_ARG,
];
/// 下拉子项与孙项：接受点选触发与覆盖，不提供键盘焦点。
/// Options take the click trigger and overrides, never keyboard focus.
const OPTION_ARGS: [state::DMIStateArgument; 5] = [
    state::TEXT_OVERRIDE_ARG,
    state::ENABLED_ARG,
    state::VISIBLE_ARG,
    state::CLICKED_ARG,
    state::CHANGED_ARG,
];
const HEADER_ARGS: [state::DMIStateArgument; 1] = [state::TEXT_OVERRIDE_ARG];
const SLIDER_ARGS: [state::DMIStateArgument; 7] = [
    state::VALUE_ARG,
    state::TEXT_OVERRIDE_ARG,
    state::ENABLED_ARG,
    state::VISIBLE_ARG,
    state::CLICKED_ARG,
    state::FOCUSED_ARG,
    state::CHANGED_ARG,
];

// ============================================================================
// 统一返回载体 DMI update
// ============================================================================

/// 组件 show() 的统一返回值：只包含数据，不携带 egui::Response。
/// Shared widget return as pure DMI data; the egui Response stays inside show().
///
/// `DMI标记`：id 是将来 JSON 调用中的 target_id；两个布尔值
/// 将由运行时通道序列化回传模型，更细状态按需增补字段而不回引 Response。
/// Marker: id feeds future JSON target_id; flags serialize over the runtime channel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DMIUpdate {
    /// 组件的 DMI 编号（未来 JSON target_id 来源）。
    /// DMI id of the widget, the future JSON target_id source.
    pub id: DMIId,
    /// 本次交互是否被点击。 / Whether the widget was clicked this frame.
    pub clicked: bool,
    /// 本次交互是否改变了绑定数据。 / Whether bound data changed this frame.
    pub changed: bool,
}

impl DMIUpdate {
    /// 用编号和两个布尔值构造返回值。 / Build from id and the two state flags.
    pub fn new(id: DMIId, clicked: bool, changed: bool) -> Self {
        Self {
            id,
            clicked,
            changed,
        }
    }
}

// ============================================================================
// 按钮 Button
// ============================================================================

/// 按钮视觉类别。 / Visual kind of a button.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DMIButtonKind {
    /// 主要操作，强调色底。 / Primary action with accent fill.
    Primary,
    /// 普通操作，表面色底加描边。 / Normal action, surface fill with outline.
    Secondary,
    /// 危险操作，危险色底。 / Destructive action with danger fill.
    Destructive,
    /// 无边框文本按钮。 / Frameless text button.
    Text,
}

/// 封装按钮：按悬停、按下、禁用等状态着色，带悬停提示和圆角。
/// Button wrapper: four-state fills, tooltip and unified radius.
#[derive(Debug, Clone)]
pub struct DMIButton<'a> {
    /// 按钮文字。 / Button label text.
    text: &'a str,
    /// 视觉类别。 / Visual kind.
    kind: DMIButtonKind,
    /// 是否可交互。 / Whether interactive.
    enabled: bool,
    /// 悬停提示文本。 / Hover tooltip text.
    tooltip: Option<String>,
    /// DMI 注册名称（命名不同则额外分配编号）。
    /// Explicit DMI name; a different name allocates its own id.
    dmi_name: Option<String>,
}

impl<'a> DMIButton<'a> {
    /// 构建普通按钮。 / Build a secondary button.
    pub fn new(text: &'a str) -> Self {
        Self {
            text,
            kind: DMIButtonKind::Secondary,
            enabled: true,
            tooltip: None,
            dmi_name: None,
        }
    }

    /// 构建主要操作按钮。 / Build a primary action button.
    pub fn primary(text: &'a str) -> Self {
        Self {
            kind: DMIButtonKind::Primary,
            ..Self::new(text)
        }
    }

    /// 构建危险操作按钮（删除等）。 / Build a destructive button (remove etc.).
    pub fn destructive(text: &'a str) -> Self {
        Self {
            kind: DMIButtonKind::Destructive,
            ..Self::new(text)
        }
    }

    /// 构建无边框文本按钮。 / Build a frameless text button.
    pub fn text(text: &'a str) -> Self {
        Self {
            kind: DMIButtonKind::Text,
            ..Self::new(text)
        }
    }

    /// 设置是否可交互。 / Set interactivity.
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// 设置悬停提示。 / Set hover tooltip text.
    pub fn tooltip(mut self, text: impl Into<String>) -> Self {
        self.tooltip = Some(text.into());
        self
    }

    /// 设置 DMI 注册名称。 / Set the DMI registry name.
    pub fn dmi_name(mut self, name: impl Into<String>) -> Self {
        self.dmi_name = Some(name.into());
        self
    }

    /// 显示按钮：测量文字大小，按当前状态绘制底色和文字。
    /// Renders: measures text, allocates rect, paints fill and label by state.
    #[must_use = "交互组件结果应被检查 / inspect the interactive widget result"]
    pub fn show(self, ui: &mut Ui) -> DMIUpdate {
        let tokens = DesignLanguages::from_ui(ui);
        let colors = tokens.colors;
        let base = match self.kind {
            DMIButtonKind::Primary => colors.accent,
            DMIButtonKind::Destructive => colors.destructive,
            DMIButtonKind::Secondary => colors.surface,
            DMIButtonKind::Text => Color32::TRANSPARENT,
        };
        let known_id = self.dmi_name.as_deref().and_then(id::id_by_name);
        let enabled = enabled_effective(known_id, self.enabled);
        let text = text_effective(known_id, self.text);
        // 可见性覆盖为 false 时跳过绘制，但仍处理请求并更新记录，保证之后能改回来。
        // Hidden by override: skip drawing, still serve requests, stay recoverable.
        if let Some(known) = known_id
            && !visible_effective(Some(known), true)
        {
            handle_state(
                known,
                &BUTTON_ARGS,
                state::DMIFrameState {
                    visible: false,
                    enabled,
                },
                |_, _| Ok(()),
                |_, _| {},
            );
            if let Some(mut snapshot) = observe::snapshot_of(known) {
                snapshot.visible = false;
                observe::observe(known, snapshot);
            }
            return DMIUpdate::new(known, false, false);
        }
        // 以按钮文本样式测量文字，加上内边距得到目标尺寸。
        // Measure with button text style, add padding for desired size.
        let label = WidgetText::from(RichText::new(&text).color(colors.text_primary));
        let galley = label.into_galley(
            ui,
            Some(TextWrapMode::Extend),
            f32::INFINITY,
            TextStyle::Button,
        );
        let mut size = galley.size() + ui.spacing().button_padding * 2.0;
        size.y = size.y.max(tokens.spacing.control_height);
        // 禁用时只保留悬停感应，不再响应点击。
        // When disabled keep hover sense only, drop clicks.
        let (rect, response) = ui.allocate_at_least(size, Sense::hover());
        let response = if enabled {
            ui.interact(rect, response.id, Sense::click())
        } else {
            response
        };
        let hovered = response.hovered();
        // 状态优先级：禁用 > 按下 > 悬停 > 常态。
        // State priority: disabled > pressed > hover > idle.
        let fill = if !enabled {
            colors.disabled_of(base)
        } else if response.is_pointer_button_down_on() {
            colors.pressed_of(base)
        } else if hovered {
            colors.hover_of(base)
        } else {
            base
        };
        // 文本按钮不画底，次要按钮加分隔色描边。
        // Text kind skips fill; secondary kind gets a separator outline.
        if self.kind != DMIButtonKind::Text {
            let stroke = if self.kind == DMIButtonKind::Secondary {
                Stroke::new(
                    1.0,
                    if enabled {
                        colors.separator
                    } else {
                        colors.disabled_of(colors.separator)
                    },
                )
            } else {
                Stroke::NONE
            };
            ui.painter().rect(
                rect,
                tokens.spacing.corner(tokens.spacing.radius_sm),
                fill,
                stroke,
                StrokeKind::Inside,
            );
        }
        // 文字居中绘制。 / Paint the label centered.
        let text_pos = rect.center() - galley.size() * 0.5;
        ui.painter().galley(text_pos, galley, colors.text_primary);
        // 组装悬停提示并封装统一返回。
        // Attach tooltip then wrap into the shared return type.
        let response = match &self.tooltip {
            Some(hover_text) => response.on_hover_text(hover_text.clone()),
            None => response,
        };
        let dmi_id = register(response.id, DMIWidgetKind::Button, &self.dmi_name);
        let (trigger_click, trigger_changed) = handle_state(
            dmi_id,
            &BUTTON_ARGS,
            state::DMIFrameState {
                visible: true,
                enabled,
            },
            |_, _| Ok(()),
            |_, _| {},
        );
        if focus_requested(dmi_id) {
            response.request_focus();
        }
        let mut basics = DMIBasics::Button { text };
        let mut flags = DMIFlags::from_response(&response, enabled);
        flags.clicked |= trigger_click;
        flags.changed |= trigger_changed;
        let mut visible = response.visible();
        state_overrides::merge_into(dmi_id, &mut basics, &mut flags, &mut visible);
        observe::observe(
            dmi_id,
            DMIWidgetSnapshot {
                basics,
                flags,
                visible,
            },
        );
        let clicked = response.clicked() || trigger_click;
        DMIUpdate::new(dmi_id, clicked, clicked)
    }
}

// ============================================================================
// 标签文本 Label
// ============================================================================

/// 封装标签：标题/正文/说明/等宽四档；显式 dmi_name 才登记编号。
/// Label wrapper: four tiers; registers only when explicitly named.
#[derive(Debug, Clone)]
pub struct DMILabel<'a> {
    /// 标签文本。 / Label text.
    text: &'a str,
    /// 是否弱色（说明档）。 / Weak (caption) color flag.
    caption: bool,
    /// 使用的 egui 文本样式，四种文字形式之一。 / egui text style tier.
    style: TextStyle,
    /// 悬停提示文本。 / Hover tooltip text.
    tooltip: Option<String>,
    /// 可选文字颜色；None 使用调色板默认色。 / Optional text color.
    color: Option<Color32>,
    /// DMI 注册名称（命名不同则额外分配编号）。
    /// Explicit DMI name; a different name allocates its own id.
    dmi_name: Option<String>,
}

impl<'a> DMILabel<'a> {
    /// 构建正文标签。 / Build a body label.
    pub fn body(text: &'a str) -> Self {
        Self {
            text,
            caption: false,
            style: TextStyle::Body,
            tooltip: None,
            color: None,
            dmi_name: None,
        }
    }

    /// 构建标题标签。 / Build a heading label.
    pub fn heading(text: &'a str) -> Self {
        Self {
            style: TextStyle::Heading,
            ..Self::body(text)
        }
    }

    /// 构建次要说明标签。 / Build a secondary caption label.
    pub fn caption(text: &'a str) -> Self {
        Self {
            caption: true,
            style: TextStyle::Small,
            ..Self::body(text)
        }
    }

    /// 构建等宽标签（代码/数据）。 / Build a monospace label (code/data).
    pub fn mono(text: &'a str) -> Self {
        Self {
            style: TextStyle::Monospace,
            ..Self::body(text)
        }
    }

    /// 设置悬停提示。 / Set hover tooltip text.
    pub fn tooltip(mut self, text: impl Into<String>) -> Self {
        self.tooltip = Some(text.into());
        self
    }

    /// 设置文字颜色。 / Set the text color.
    pub fn color(mut self, color: Color32) -> Self {
        self.color = Some(color);
        self
    }

    /// 设置 DMI 注册名称。 / Set the DMI registry name.
    pub fn dmi_name(mut self, name: impl Into<String>) -> Self {
        self.dmi_name = Some(name.into());
        self
    }

    /// 显示标签：字号使用 egui 文本样式，颜色取自调色板。
    /// Renders label: size via egui text styles, color via palette.
    pub fn show(self, ui: &mut Ui) -> DMIUpdate {
        let colors = DesignLanguages::from_ui(ui).colors;
        let known_id = self.dmi_name.as_deref().and_then(id::id_by_name);
        let text = text_effective(known_id, self.text);
        let enabled = enabled_effective(known_id, true);
        // 可见性覆盖为 false 时跳过绘制，但仍处理请求并更新记录。
        // Hidden by override: skip drawing, still serve requests.
        if let Some(known) = known_id
            && !visible_effective(Some(known), true)
        {
            handle_state(
                known,
                &LABEL_ARGS,
                state::DMIFrameState {
                    visible: false,
                    enabled,
                },
                |_, _| Ok(()),
                |_, _| {},
            );
            if let Some(mut snapshot) = observe::snapshot_of(known) {
                snapshot.visible = false;
                observe::observe(known, snapshot);
            }
            return DMIUpdate::new(known, false, false);
        }
        let color = self.color.unwrap_or(if self.caption {
            colors.text_secondary
        } else {
            colors.text_primary
        });
        let rich = match self.style {
            TextStyle::Heading => RichText::new(&text).heading(),
            TextStyle::Small => RichText::new(&text).small(),
            TextStyle::Monospace => RichText::new(&text).monospace(),
            _ => RichText::new(&text),
        }
        // 禁用覆盖生效时整行灰显，与 egui 的禁用观感一致。
        // Dim the whole line when the enablement override hides it.
        .color(if enabled {
            color
        } else {
            colors.text_secondary
        });
        let response = ui.add_enabled(enabled, egui::Label::new(WidgetText::from(rich)));
        let response = match &self.tooltip {
            Some(hover_text) => response.on_hover_text(hover_text.clone()),
            None => response,
        };
        // 匿名标签不登记：显示文本频繁变动，登记会反哺编号表自我增长。
        // Unnamed labels skip registration to stop registry self-amplification.
        let dmi_id = register(response.id, DMIWidgetKind::Label, &self.dmi_name);
        handle_state(
            dmi_id,
            &LABEL_ARGS,
            state::DMIFrameState {
                visible: true,
                enabled,
            },
            |_, _| Ok(()),
            |_, _| {},
        );
        let mut basics = DMIBasics::Label {
            text,
            tier: match self.style {
                TextStyle::Heading => "heading",
                TextStyle::Small => "caption",
                TextStyle::Monospace => "mono",
                _ => "body",
            },
        };
        let mut flags = DMIFlags::from_response(&response, enabled);
        let mut visible = response.visible();
        state_overrides::merge_into(dmi_id, &mut basics, &mut flags, &mut visible);
        observe::observe(
            dmi_id,
            DMIWidgetSnapshot {
                basics,
                flags,
                visible,
            },
        );
        DMIUpdate::new(dmi_id, response.clicked(), response.changed())
    }
}

// ============================================================================
// 文本输入框 Text input
// ============================================================================

/// 封装单行文本输入框：占位符、密码模式与统一框体风格。
/// Single-line field wrapper: placeholder, password and styled frame.
pub struct DMITextInput<'a> {
    /// 绑定文本缓冲。 / Bound text buffer.
    buffer: &'a mut String,
    /// 占位提示文本。 / Placeholder hint text.
    placeholder: String,
    /// 是否密码模式。 / Password masking flag.
    password: bool,
    /// 是否可交互。 / Whether interactive.
    enabled: bool,
    /// DMI 注册名称（命名不同则额外分配编号）。
    /// Explicit DMI name; a different name allocates its own id.
    dmi_name: Option<String>,
}

impl<'a> DMITextInput<'a> {
    /// 构建输入框并绑定文本。 / Build a field bound to the text.
    pub fn new(buffer: &'a mut String) -> Self {
        Self {
            buffer,
            placeholder: String::new(),
            password: false,
            enabled: true,
            dmi_name: None,
        }
    }

    /// 设置占位提示文本。 / Set the placeholder text.
    pub fn placeholder(mut self, text: impl Into<String>) -> Self {
        self.placeholder = text.into();
        self
    }

    /// 开启密码掩码模式。 / Enable password masking mode.
    pub fn password(mut self, password: bool) -> Self {
        self.password = password;
        self
    }

    /// 设置是否可交互。 / Set interactivity.
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// 设置 DMI 注册名称。 / Set the DMI registry name.
    pub fn dmi_name(mut self, name: impl Into<String>) -> Self {
        self.dmi_name = Some(name.into());
        self
    }

    /// 显示输入框：底色、描边和圆角都来自设计参数。
    /// Renders the field with frame colors and radius from the design parameters.
    #[must_use = "交互组件结果应被检查 / inspect the interactive widget result"]
    pub fn show(mut self, ui: &mut Ui) -> DMIUpdate {
        let tokens = DesignLanguages::from_ui(ui);
        let known_id = self.dmi_name.as_deref().and_then(id::id_by_name);
        let enabled = enabled_effective(known_id, self.enabled);
        let hidden_buffer = &mut self.buffer;
        // 可见性覆盖为 false 时跳过绘制，但仍处理请求并更新记录。
        // Hidden by override: skip drawing, still serve requests.
        if let Some(known) = known_id
            && !visible_effective(Some(known), true)
        {
            handle_state(
                known,
                &FIELD_ARGS,
                state::DMIFrameState {
                    visible: false,
                    enabled,
                },
                |_, _| Ok(()),
                |name, value| {
                    if name == "widget_text" {
                        **hidden_buffer = value.as_str().unwrap_or_default().to_owned();
                    }
                },
            );
            if let Some(mut snapshot) = observe::snapshot_of(known) {
                snapshot.visible = false;
                observe::observe(known, snapshot);
            }
            return DMIUpdate::new(known, false, false);
        }
        let mut edit = TextEdit::singleline(self.buffer)
            .margin(Margin::same(tokens.spacing.pad_vertical.round() as i8))
            .interactive(enabled);
        if !self.placeholder.is_empty() {
            edit = edit.hint_text(self.placeholder.clone());
        }
        if self.password {
            edit = edit.password(true);
        }
        // 框体：表面底色 + 分隔描边 + 小圆角。
        // Frame: surface fill, separator outline, small radius.
        let frame = egui::Frame::default()
            .fill(tokens.colors.surface)
            .stroke(Stroke::new(1.0, tokens.colors.separator))
            .corner_radius(tokens.spacing.corner(tokens.spacing.radius_sm));
        let response = ui.add(edit.frame(frame));
        let dmi_id = register(response.id, DMIWidgetKind::TextInput, &self.dmi_name);
        let (trigger_click, trigger_changed) = handle_state(
            dmi_id,
            &FIELD_ARGS,
            state::DMIFrameState {
                visible: true,
                enabled,
            },
            |_, _| Ok(()),
            |name, value| {
                if name == "widget_text" {
                    *self.buffer = value.as_str().unwrap_or_default().to_owned();
                }
            },
        );
        if trigger_click || focus_requested(dmi_id) {
            response.request_focus();
        }
        let mut basics = DMIBasics::TextInput {
            text: self.buffer.clone(),
            placeholder: self.placeholder.clone(),
            password: self.password,
        };
        let mut flags = DMIFlags::from_response(&response, enabled);
        flags.clicked |= trigger_click;
        flags.changed |= trigger_changed;
        let mut visible = response.visible();
        state_overrides::merge_into(dmi_id, &mut basics, &mut flags, &mut visible);
        observe::observe(
            dmi_id,
            DMIWidgetSnapshot {
                basics,
                flags,
                visible,
            },
        );
        DMIUpdate::new(
            dmi_id,
            response.clicked() || trigger_click,
            response.changed() || trigger_changed,
        )
    }
}

// ============================================================================
// 复选框 Checkbox
// ============================================================================

/// 封装复选框：绑定布尔值，统一启用与悬停提示。
/// Checkbox wrapper: binds a bool with shared enable and tooltip.
pub struct DMICheckbox<'a> {
    /// 绑定布尔值。 / Bound boolean value.
    checked: &'a mut bool,
    /// 标签文本。 / Label text.
    text: &'a str,
    /// 是否可交互。 / Whether interactive.
    enabled: bool,
    /// 悬停提示文本。 / Hover tooltip text.
    tooltip: Option<String>,
    /// DMI 注册名称（命名不同则额外分配编号）。
    /// Explicit DMI name; a different name allocates its own id.
    dmi_name: Option<String>,
}

impl<'a> DMICheckbox<'a> {
    /// 构建复选框并绑定布尔值。 / Build a checkbox bound to the bool.
    pub fn new(checked: &'a mut bool, text: &'a str) -> Self {
        Self {
            checked,
            text,
            enabled: true,
            tooltip: None,
            dmi_name: None,
        }
    }

    /// 设置是否可交互。 / Set interactivity.
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// 设置悬停提示。 / Set hover tooltip text.
    pub fn tooltip(mut self, text: impl Into<String>) -> Self {
        self.tooltip = Some(text.into());
        self
    }

    /// 设置 DMI 注册名称。 / Set the DMI registry name.
    pub fn dmi_name(mut self, name: impl Into<String>) -> Self {
        self.dmi_name = Some(name.into());
        self
    }

    /// 显示复选框。 / Renders the checkbox.
    #[must_use = "交互组件结果应被检查 / inspect the interactive widget result"]
    pub fn show(self, ui: &mut Ui) -> DMIUpdate {
        let known_id = self.dmi_name.as_deref().and_then(id::id_by_name);
        let enabled = enabled_effective(known_id, self.enabled);
        // 可见性覆盖为 false 时跳过绘制，但仍处理请求并更新记录。
        // Hidden by override: skip drawing, still serve requests.
        if let Some(known) = known_id
            && !visible_effective(Some(known), true)
        {
            handle_state(
                known,
                &CHECKBOX_ARGS,
                state::DMIFrameState {
                    visible: false,
                    enabled,
                },
                |_, _| Ok(()),
                |name, value| {
                    if name == "checked" {
                        *self.checked = value.as_bool().unwrap_or_default();
                    }
                },
            );
            if let Some(mut snapshot) = observe::snapshot_of(known) {
                snapshot.visible = false;
                observe::observe(known, snapshot);
            }
            return DMIUpdate::new(known, false, false);
        }
        // 标签文本与覆盖值同步绘制（与上报一致）。
        // The drawn label matches the reported override.
        let label = text_effective(known_id, self.text);
        let box_widget = egui::Checkbox::new(self.checked, label.as_str());
        let response = ui.add_enabled(enabled, box_widget);
        let response = match &self.tooltip {
            Some(hover_text) => response.on_hover_text(hover_text.clone()),
            None => response,
        };
        let dmi_id = register(response.id, DMIWidgetKind::Checkbox, &self.dmi_name);
        let (trigger_click, trigger_changed) = handle_state(
            dmi_id,
            &CHECKBOX_ARGS,
            state::DMIFrameState {
                visible: true,
                enabled,
            },
            |_, _| Ok(()),
            |name, value| {
                if name == "checked" {
                    *self.checked = value.as_bool().unwrap_or_default();
                }
            },
        );
        if focus_requested(dmi_id) {
            response.request_focus();
        }
        // clicked 触发等价于一次真实点击：没有虚拟动作后由组件自己翻转。
        // A click trigger flips the binding now that virtual actions are gone.
        let trigger_flip = trigger_click && !response.changed();
        if trigger_flip {
            *self.checked = !*self.checked;
        }
        let mut basics = DMIBasics::Checkbox {
            text: label,
            checked: *self.checked,
        };
        let mut flags = DMIFlags::from_response(&response, enabled);
        flags.clicked |= trigger_click;
        flags.changed |= trigger_changed || trigger_flip;
        let mut visible = response.visible();
        state_overrides::merge_into(dmi_id, &mut basics, &mut flags, &mut visible);
        observe::observe(
            dmi_id,
            DMIWidgetSnapshot {
                basics,
                flags,
                visible,
            },
        );
        let clicked = response.clicked() || trigger_click;
        let changed = response.changed() || trigger_flip || trigger_changed;
        DMIUpdate::new(dmi_id, clicked, changed)
    }
}

// ============================================================================
// 单选框 Radio
// ============================================================================

/// 封装单选框：独立使用，或以组绑定值编入单选组。
/// Radio wrapper: standalone, or bound into a radio group by value.
#[derive(Debug)]
pub struct DMIRadio<'a> {
    /// 组模式绑定值；None 表示独立单选框。
    /// Group mode binding; None means a standalone radio.
    bound: Option<&'a mut String>,
    /// 独立模式的调用方选中状态。
    /// Caller-side selection for standalone radios.
    selected: bool,
    /// 选项文本。 / Option label.
    text: &'a str,
    /// 是否可交互。 / Whether interactive.
    enabled: bool,
    /// DMI 注册名称（独立单选框使用）。
    /// Registry name for standalone radios.
    dmi_name: Option<String>,
    /// 组名：登记为共享父编号的名称（组模式使用）。
    /// Group name; the shared parent record's registry name.
    group: Option<String>,
}

impl<'a> DMIRadio<'a> {
    /// 构建独立单选框。 / Build a standalone radio.
    pub fn new(selected: bool, text: &'a str) -> Self {
        Self {
            bound: None,
            selected,
            text,
            enabled: true,
            dmi_name: None,
            group: None,
        }
    }

    /// 构建单选组成员：选中态即组绑定值等于本成员文本；
    /// 同名同绑定的成员共用一个父编号，父编号可用 `current` 直写。
    /// Build a member of a radio group bound to the shared group value;
    /// the parent id takes `current` writes directly.
    pub fn in_group(group: &str, bound: &'a mut String, text: &'a str) -> Self {
        Self {
            bound: Some(bound),
            selected: false,
            text,
            enabled: true,
            dmi_name: None,
            group: Some(group.to_owned()),
        }
    }

    /// 设置是否可交互（独立单选框）。 / Set interactivity (standalone).
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// 设置 DMI 注册名称（独立单选框）。 / Registry name (standalone).
    pub fn dmi_name(mut self, name: impl Into<String>) -> Self {
        self.dmi_name = Some(name.into());
        self
    }

    /// 显示单选框；`changed` 的含义是"本次被点选"。
    /// Renders the radio; changed means picked during this call.
    #[must_use = "交互组件结果应被检查 / inspect the interactive widget result"]
    pub fn show(self, ui: &mut Ui) -> DMIUpdate {
        if self.bound.is_some() {
            self.show_member(ui)
        } else {
            self.show_standalone(ui)
        }
    }

    /// 独立单选框：selected 覆盖参与绘制，点选回执交给调用方。
    /// Standalone radio: the selected override feeds drawing; the caller
    /// flips its own state on the returned click.
    fn show_standalone(self, ui: &mut Ui) -> DMIUpdate {
        let known_id = self.dmi_name.as_deref().and_then(id::id_by_name);
        let enabled = enabled_effective(known_id, self.enabled);
        let selected_now =
            state_overrides::bool_override(known_id.unwrap_or(DMIId::SYSTEM), "selected")
                .unwrap_or(self.selected);
        // 可见性覆盖为 false 时跳过绘制，但仍处理请求并更新记录。
        // Hidden by override: skip drawing, still serve requests.
        if let Some(known) = known_id
            && !visible_effective(Some(known), true)
        {
            handle_state(
                known,
                &RADIO_ARGS,
                state::DMIFrameState {
                    visible: false,
                    enabled,
                },
                |_, _| Ok(()),
                |_, _| {},
            );
            if let Some(mut snapshot) = observe::snapshot_of(known) {
                snapshot.visible = false;
                observe::observe(known, snapshot);
            }
            return DMIUpdate::new(known, false, false);
        }
        let label = text_effective(known_id, self.text);
        let radio = RadioButton::new(selected_now, label.as_str());
        let response = ui.add_enabled(enabled, radio);
        let clicked = response.clicked();
        let dmi_id = register(response.id, DMIWidgetKind::Radio, &self.dmi_name);
        let (trigger_click, trigger_changed) = handle_state(
            dmi_id,
            &RADIO_ARGS,
            state::DMIFrameState {
                visible: true,
                enabled,
            },
            |_, _| Ok(()),
            |_, _| {},
        );
        if focus_requested(dmi_id) {
            response.request_focus();
        }
        let mut basics = DMIBasics::Radio {
            text: label,
            selected: selected_now,
        };
        let mut flags = DMIFlags::from_response(&response, enabled);
        flags.clicked |= trigger_click;
        flags.changed |= trigger_changed;
        let mut visible = response.visible();
        state_overrides::merge_into(dmi_id, &mut basics, &mut flags, &mut visible);
        observe::observe(
            dmi_id,
            DMIWidgetSnapshot {
                basics,
                flags,
                visible,
            },
        );
        let clicked = clicked || trigger_click;
        DMIUpdate::new(dmi_id, clicked, clicked || trigger_changed)
    }

    /// 单选组成员：绘制与点选都读写组绑定值，父编号当帧同步。
    /// Group member: drawing and picking read and write the group binding;
    /// the parent record is refreshed in the same frame.
    fn show_member(mut self, ui: &mut Ui) -> DMIUpdate {
        let Some(bound) = self.bound.as_deref_mut() else {
            return DMIUpdate::new(DMIId::SYSTEM, false, false);
        };
        let group_name = self.group.clone().unwrap_or_default();
        let child_name = format!("{}_{}", group_name, child_slot(&group_name, self.text));
        let parent_known = id::id_by_name(&group_name);
        let child_known = id::id_by_name(&child_name);
        let parent_enabled = enabled_effective(parent_known, self.enabled);
        let parent_visible = visible_effective(parent_known, true);
        // 组父编号被隐藏：整组不绘制，但请求照常处理。
        // Group hidden by override: skip drawing, still serve requests.
        if !parent_visible {
            if let Some(child) = child_known {
                let (pick, _) = handle_state(
                    child,
                    &RADIO_MEMBER_ARGS,
                    state::DMIFrameState {
                        visible: false,
                        enabled: parent_enabled,
                    },
                    |_, _| Ok(()),
                    |_, _| {},
                );
                if pick {
                    *bound = self.text.to_owned();
                }
                if let Some(mut snapshot) = observe::snapshot_of(child) {
                    snapshot.visible = false;
                    observe::observe(child, snapshot);
                }
            }
            if let Some(parent_id) = parent_known {
                handle_group_state(
                    parent_id,
                    &group_name,
                    bound,
                    state::DMIFrameState {
                        visible: false,
                        enabled: parent_enabled,
                    },
                );
                observe_group_parent(parent_id, bound.as_str(), parent_enabled);
            }
            return DMIUpdate::new(child_known.unwrap_or(DMIId::SYSTEM), false, false);
        }
        let label = text_effective(child_known, self.text);
        let selected_now = bound.as_str() == self.text;
        let radio = RadioButton::new(selected_now, label.as_str());
        let response = ui.add_enabled(parent_enabled, radio);
        let parent_id = id::allocate(response.id, DMIWidgetKind::Radio, &group_name);
        let dmi_id = id::allocate_child(response.id, DMIWidgetKind::Radio, &child_name, parent_id);
        let (trigger_click, trigger_changed) = handle_state(
            dmi_id,
            &RADIO_MEMBER_ARGS,
            state::DMIFrameState {
                visible: true,
                enabled: parent_enabled,
            },
            |_, _| Ok(()),
            |_, _| {},
        );
        // 父编号受理：`current` 直写组绑定值，当帧生效并可复查。
        // Parent accepts `current`; the group binding is written at once.
        handle_group_state(
            parent_id,
            &group_name,
            bound,
            state::DMIFrameState {
                visible: true,
                enabled: parent_enabled,
            },
        );
        if focus_requested(dmi_id) {
            response.request_focus();
        }
        let clicked = response.clicked() || trigger_click;
        if clicked {
            *bound = self.text.to_owned();
        }
        let mut basics = DMIBasics::OptionItem { text: label };
        let mut flags = DMIFlags::from_response(&response, parent_enabled);
        flags.changed |= trigger_changed;
        let mut visible = response.visible();
        state_overrides::merge_into(dmi_id, &mut basics, &mut flags, &mut visible);
        observe::observe(
            dmi_id,
            DMIWidgetSnapshot {
                basics,
                flags,
                visible,
            },
        );
        let enabled_now = enabled_effective(Some(parent_id), self.enabled);
        observe_group_parent(parent_id, bound.as_str(), enabled_now);
        DMIUpdate::new(dmi_id, clicked, clicked || trigger_changed)
    }
}

/// 处理单选组父编号的 State 请求；`current` 必须对上某个成员文本。
/// Handles group-parent requests; `current` must match a member text.
fn handle_group_state(
    parent_id: DMIId,
    group_name: &str,
    bound: &mut String,
    frame: state::DMIFrameState,
) {
    handle_state(
        parent_id,
        &RADIO_GROUP_ARGS,
        frame,
        |name, value| {
            if name != "current" || group_member_id(group_name, value).is_some() {
                return Ok(());
            }
            let labels = group_member_texts(group_name).join(", ");
            Err(state::DMIValueError {
                detail: format!(
                    "\"{}\" is not one of this group's member labels ({labels})",
                    value.as_str().unwrap_or_default()
                ),
                suggestion: format!("Pass one of these labels exactly as shown: {labels}."),
            })
        },
        |name, value| {
            if name == "current" && group_member_id(group_name, value).is_some() {
                *bound = value.as_str().unwrap_or_default().to_owned();
            }
        },
    );
}

// ============================================================================
// 下拉菜单 Select
// ============================================================================

/// 封装下拉菜单：绑定当前值与候选列表，选中后写回；支持分组多层编号。
/// Select wrapper: binds value and options; grouped mode adds grandchild ids.
pub struct DMISelect<'a, Value: PartialEq + Clone + std::fmt::Display> {
    /// 菜单标识文本（兼作 id 盐）。 / Label acting as combo id salt.
    label: &'a str,
    /// 绑定当前值。 / Bound current value.
    current: &'a mut Value,
    /// 候选项列表（扁平模式）。 / Flat candidate options list.
    options: &'a [Value],
    /// 分组列表（组名 + 组内选项），非空即分组模式。
    /// Named groups of options; non-empty switches to grouped mode.
    groups: &'a [(&'a str, &'a [Value])],
    /// 是否可交互。 / Whether interactive.
    enabled: bool,
    /// DMI 注册名称（命名不同则额外分配编号）。
    /// Explicit DMI name; a different name allocates its own id.
    dmi_name: Option<String>,
    /// 子项单独编号开关（扁平模式用；分组模式自动启用）。
    /// Dotted ids for flat options; grouped mode implies it.
    individual_ids: bool,
}

/// 按显示文本在扁平选项与分组选项里查找原始候选值。
/// Finds an option by display text across flat and grouped lists.
fn find_option_value<'v, V: std::fmt::Display>(
    options: &'v [V],
    groups: &'v [(&'v str, &'v [V])],
    text: &str,
) -> Option<&'v V> {
    options
        .iter()
        .find(|option| option.to_string() == text)
        .or_else(|| {
            groups
                .iter()
                .flat_map(|(_, group_options)| group_options.iter())
                .find(|option| option.to_string() == text)
        })
}

/// 校验下拉的 current 文本；不命中时在原因中列出全部候选。
/// Checks a select's current text and lists every option on failure.
fn check_current<T: std::fmt::Display>(
    options: &[T],
    groups: &[(&str, &[T])],
    value: &serde_json::Value,
) -> Result<(), state::DMIValueError> {
    let requested = value.as_str().unwrap_or_default();
    if find_option_value(options, groups, requested).is_some() {
        return Ok(());
    }
    let mut texts: Vec<String> = options.iter().map(ToString::to_string).collect();
    for (_, group_options) in groups {
        texts.extend(group_options.iter().map(ToString::to_string));
    }
    let list = texts.join(", ");
    Err(state::DMIValueError {
        detail: format!("\"{requested}\" is not one of the options ({list})"),
        suggestion: format!("Pass one of these options exactly as shown: {list}."),
    })
}

impl<'a, Value: PartialEq + Clone + std::fmt::Display> DMISelect<'a, Value> {
    /// 全部候选显示文本（扁平选项 + 各组内选项）。
    /// Every option's display text, flat and grouped together.
    fn option_texts(&self) -> Vec<String> {
        let mut texts: Vec<String> = self.options.iter().map(ToString::to_string).collect();
        for (_, group_options) in self.groups {
            texts.extend(group_options.iter().map(ToString::to_string));
        }
        texts
    }

    /// 构建下拉菜单并绑定当前值与候选项。
    /// Build a select bound to current value and options.
    pub fn new(label: &'a str, current: &'a mut Value, options: &'a [Value]) -> Self {
        Self {
            label,
            current,
            options,
            groups: &[],
            enabled: true,
            dmi_name: None,
            individual_ids: false,
        }
    }

    /// 构建分组下拉菜单：组登记为子号（父号.n），组内选项登记为孙号（父号.n.m）。
    /// Grouped select: groups get child ids, options get grandchild ids.
    pub fn grouped(
        label: &'a str,
        current: &'a mut Value,
        groups: &'a [(&'a str, &'a [Value])],
    ) -> Self {
        Self {
            options: &[],
            groups,
            ..Self::new(label, current, &[])
        }
    }

    /// 设置是否可交互。 / Set interactivity.
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// 设置 DMI 注册名称。 / Set the DMI registry name.
    pub fn dmi_name(mut self, name: impl Into<String>) -> Self {
        self.dmi_name = Some(name.into());
        self
    }

    /// 开启子项"父号.序号"独立编号模式。
    /// Enable dotted child ids like parent.1, parent.2.
    pub fn individual_ids(mut self) -> Self {
        self.individual_ids = true;
        self
    }

    /// 显示下拉菜单：弹出层逐项可选，选中后写回并置 changed。
    /// Renders combo; picking an option writes back with changed set.
    #[must_use = "交互组件结果应被检查 / inspect the interactive widget result"]
    pub fn show(self, ui: &mut Ui) -> DMIUpdate {
        let tokens = DesignLanguages::from_ui(ui);
        let known_id = self.dmi_name.as_deref().and_then(id::id_by_name);
        let enabled = enabled_effective(known_id, self.enabled);
        // 可见性覆盖为 false 时跳过绘制，但仍处理请求并更新记录。
        // Hidden by override: skip drawing, still serve requests.
        if let Some(known) = known_id
            && !visible_effective(Some(known), true)
        {
            handle_state(
                known,
                &SELECT_ARGS,
                state::DMIFrameState {
                    visible: false,
                    enabled,
                },
                |name, value| {
                    if name == "current" {
                        check_current(self.options, self.groups, value)
                    } else {
                        Ok(())
                    }
                },
                |name, value| {
                    if name == "current"
                        && let Some(option) = find_option_value(
                            self.options,
                            self.groups,
                            value.as_str().unwrap_or_default(),
                        )
                    {
                        *self.current = option.clone();
                    }
                },
            );
            if let Some(mut snapshot) = observe::snapshot_of(known) {
                snapshot.visible = false;
                observe::observe(known, snapshot);
            }
            return DMIUpdate::new(known, false, false);
        }
        let combo = ComboBox::from_id_salt(IdSalt::new(self.label.to_owned()))
            .width(tokens.spacing.combo_width)
            .selected_text(self.current.to_string());
        // 禁用态通过 add_enabled_ui 屏蔽整棵子 UI。
        // Disabled state blocks the whole child ui via add_enabled_ui.
        let mut picked: Option<Value> = None;
        let mut trigger_pick: Option<Value> = None;
        // 先收集登记所需信息：组头与选项的名称和 egui 身份。
        // Collected for registration: group headers and options with slot info.
        let base_name = self.dmi_name.clone().unwrap_or_default();
        let mut drawn_groups: Vec<(String, String, Response)> = Vec::new();
        let mut drawn_options: Vec<(Option<usize>, String, String, bool, Response)> = Vec::new();
        let outer = ui.add_enabled_ui(enabled, |ui| {
            combo.show_ui(ui, |ui| {
                if self.groups.is_empty() {
                    for option in self.options {
                        let option_selected = option == self.current;
                        let (shown, option_response) =
                            option_row(ui, &base_name, &option.to_string(), option_selected);
                        let option_clicked = option_response.clicked();
                        drawn_options.push((
                            None,
                            option.to_string(),
                            shown,
                            option_selected,
                            option_response,
                        ));
                        if option_clicked {
                            picked = Some(option.clone());
                        }
                    }
                } else {
                    for (group_index, (group_name, group_options)) in self.groups.iter().enumerate()
                    {
                        let (header_shown, header) = header_row(ui, &base_name, group_name);
                        drawn_groups.push(((*group_name).to_owned(), header_shown, header));
                        for option in *group_options {
                            let option_selected = option == self.current;
                            let (shown, option_response) =
                                option_row(ui, &base_name, &option.to_string(), option_selected);
                            let option_clicked = option_response.clicked();
                            drawn_options.push((
                                Some(group_index),
                                option.to_string(),
                                shown,
                                option_selected,
                                option_response,
                            ));
                            if option_clicked {
                                picked = Some(option.clone());
                            }
                        }
                    }
                }
                picked.clone()
            })
        });
        let inner = outer.inner;
        let dmi_id = register(inner.response.id, DMIWidgetKind::Select, &self.dmi_name);
        let (trigger_click, trigger_changed) = handle_state(
            dmi_id,
            &SELECT_ARGS,
            state::DMIFrameState {
                visible: true,
                enabled,
            },
            |name, value| {
                if name == "current" {
                    check_current(self.options, self.groups, value)
                } else {
                    Ok(())
                }
            },
            |name, value| {
                if name == "current"
                    && let Some(option) = find_option_value(
                        self.options,
                        self.groups,
                        value.as_str().unwrap_or_default(),
                    )
                {
                    *self.current = option.clone();
                }
            },
        );
        if trigger_click {
            // clicked 触发等价于点击一次组合框：切换弹出层开合。
            // A click trigger toggles the popup, exactly like one real click.
            egui::Popup::toggle_id(ui.ctx(), inner.response.id.with("popup"));
        }
        if focus_requested(dmi_id) {
            inner.response.request_focus();
        }
        let clicked = inner.response.clicked() || trigger_click;
        // 子项提前登记：独立编号或分组模式下，全部选项与组头每帧登记。
        // 未绘制的登记为标记不可见的状态记录，并照常处理 State 请求。
        // Children are registered every frame; undrawn ones keep invisible
        // snapshot records and still handle state requests when closed.
        let mut child_ids: std::collections::HashMap<String, DMIId> =
            std::collections::HashMap::new();
        let mut group_full_names: Vec<String> = Vec::new();
        let mut group_ids: Vec<DMIId> = Vec::new();
        if self.individual_ids || !self.groups.is_empty() {
            let base_name = id::name_of(dmi_id).unwrap_or_default();
            let button_egui = inner.response.id;
            let drawn_texts: std::collections::HashSet<String> = drawn_options
                .iter()
                .map(|(_, text, ..)| text.clone())
                .collect();
            let drawn_visible_texts: std::collections::HashSet<String> = drawn_options
                .iter()
                .filter(|(_, _, _, _, response)| response.visible())
                .map(|(_, text, _, _, _)| text.clone())
                .collect();
            if self.groups.is_empty() {
                for (index, option) in self.options.iter().enumerate() {
                    let child_name = format!(
                        "{base_name}_{}",
                        child_slot(&base_name, &option.to_string())
                    );
                    let child_id = id::allocate_child(
                        button_egui.with(("dmi_option", index)),
                        DMIWidgetKind::Select,
                        &child_name,
                        dmi_id,
                    );
                    let text = option.to_string();
                    child_ids.insert(text.clone(), child_id);
                    let child_enabled = enabled_effective(Some(child_id), enabled);
                    let child_frame = state::DMIFrameState {
                        visible: drawn_visible_texts.contains(&text),
                        enabled: child_enabled,
                    };
                    let (child_click, _) = handle_state(
                        child_id,
                        &OPTION_ARGS,
                        child_frame,
                        |_, _| Ok(()),
                        |_, _| {},
                    );
                    if child_click {
                        trigger_pick = Some(option.clone());
                    }
                    if !drawn_texts.contains(&text) {
                        observe::observe(
                            child_id,
                            DMIWidgetSnapshot {
                                basics: DMIBasics::OptionItem {
                                    text: text_effective(Some(child_id), &text),
                                },
                                flags: DMIFlags {
                                    enabled: child_enabled,
                                    clicked: false,
                                    focused: false,
                                    changed: false,
                                },
                                visible: false,
                            },
                        );
                    }
                }
            } else {
                let drawn_group_names: std::collections::HashSet<&str> = drawn_groups
                    .iter()
                    .map(|(name, ..)| name.as_str())
                    .collect();
                let drawn_visible_group_names: std::collections::HashSet<&str> = drawn_groups
                    .iter()
                    .filter(|(_, _, response)| response.visible())
                    .map(|(name, ..)| name.as_str())
                    .collect();
                for (group_index, (group_name, group_options)) in self.groups.iter().enumerate() {
                    let group_full = format!("{base_name}_{}", child_slot(&base_name, group_name));
                    let group_id = id::allocate_child(
                        button_egui.with(("dmi_group", group_index)),
                        DMIWidgetKind::Select,
                        &group_full,
                        dmi_id,
                    );
                    group_full_names.push(group_full.clone());
                    group_ids.push(group_id);
                    let header_frame = state::DMIFrameState {
                        visible: drawn_visible_group_names.contains(group_name),
                        enabled,
                    };
                    handle_state(
                        group_id,
                        &HEADER_ARGS,
                        header_frame,
                        |_, _| Ok(()),
                        |_, _| {},
                    );
                    // 未绘制的组头登记为标记不可见的状态记录。
                    // Undrawn headers keep invisible snapshots for state queries.
                    if !drawn_group_names.contains(group_name) {
                        observe::observe(
                            group_id,
                            DMIWidgetSnapshot {
                                basics: DMIBasics::OptionItem {
                                    text: text_effective(Some(group_id), group_name),
                                },
                                flags: DMIFlags {
                                    enabled,
                                    clicked: false,
                                    focused: false,
                                    changed: false,
                                },
                                visible: false,
                            },
                        );
                    }
                    for (option_index, option) in group_options.iter().enumerate() {
                        let child_name = format!(
                            "{group_full}_{}",
                            child_slot(&group_full, &option.to_string())
                        );
                        let child_id = id::allocate_child(
                            button_egui.with(("dmi_group_option", group_index, option_index)),
                            DMIWidgetKind::Select,
                            &child_name,
                            group_id,
                        );
                        let text = option.to_string();
                        child_ids.insert(text.clone(), child_id);
                        let child_enabled = enabled_effective(Some(child_id), enabled);
                        let child_frame = state::DMIFrameState {
                            visible: drawn_visible_texts.contains(&text),
                            enabled: child_enabled,
                        };
                        let (child_click, _) = handle_state(
                            child_id,
                            &OPTION_ARGS,
                            child_frame,
                            |_, _| Ok(()),
                            |_, _| {},
                        );
                        if child_click {
                            trigger_pick = Some(option.clone());
                        }
                        if !drawn_texts.contains(&text) {
                            observe::observe(
                                child_id,
                                DMIWidgetSnapshot {
                                    basics: DMIBasics::OptionItem {
                                        text: text_effective(Some(child_id), &text),
                                    },
                                    flags: DMIFlags {
                                        enabled: child_enabled,
                                        clicked: false,
                                        focused: false,
                                        changed: false,
                                    },
                                    visible: false,
                                },
                            );
                        }
                    }
                }
            }
        }
        // 已绘制的子项用真实 egui 身份再次登记，刷新定位与可见快照。
        // Drawn children re-register with real response ids, updating locating.
        if self.individual_ids || !self.groups.is_empty() {
            let base_name = id::name_of(dmi_id).unwrap_or_default();
            for (group_name, header_shown, header) in &drawn_groups {
                let group_full = format!("{base_name}_{}", child_slot(&base_name, group_name));
                let header_id =
                    id::allocate_child(header.id, DMIWidgetKind::Select, &group_full, dmi_id);
                let mut basics = DMIBasics::OptionItem {
                    text: header_shown.clone(),
                };
                let mut flags = DMIFlags::from_response(header, enabled);
                let mut visible = header.visible();
                state_overrides::merge_into(header_id, &mut basics, &mut flags, &mut visible);
                observe::observe(
                    header_id,
                    DMIWidgetSnapshot {
                        basics,
                        flags,
                        visible,
                    },
                );
            }
            for (group_slot, option_text, shown, _selected, option_response) in &drawn_options {
                let (parent_name, parent_id) = match group_slot {
                    Some(index) => (
                        group_full_names
                            .get(*index)
                            .map(String::as_str)
                            .unwrap_or(base_name.as_str()),
                        group_ids.get(*index).copied().unwrap_or(dmi_id),
                    ),
                    None => (base_name.as_str(), dmi_id),
                };
                let child_name = format!("{parent_name}_{}", child_slot(parent_name, option_text));
                let child_id = id::allocate_child(
                    option_response.id,
                    DMIWidgetKind::Select,
                    &child_name,
                    parent_id,
                );
                let mut basics = DMIBasics::OptionItem {
                    text: shown.clone(),
                };
                let mut flags = DMIFlags::from_response(option_response, enabled);
                let mut visible = option_response.visible();
                state_overrides::merge_into(child_id, &mut basics, &mut flags, &mut visible);
                observe::observe(
                    child_id,
                    DMIWidgetSnapshot {
                        basics,
                        flags,
                        visible,
                    },
                );
            }
        }
        let chosen = inner.inner.flatten().or(trigger_pick);
        let chosen_text = chosen.as_ref().map(|value| value.to_string());
        let changed = chosen.is_some();
        if let Some(value) = chosen {
            *self.current = value;
        }
        let mut basics = DMIBasics::Select {
            current: self.current.to_string(),
            options: self.option_texts(),
        };
        let mut flags = DMIFlags::from_response(&inner.response, enabled);
        flags.clicked |= trigger_click;
        flags.changed |= trigger_changed;
        let mut visible = inner.response.visible();
        state_overrides::merge_into(dmi_id, &mut basics, &mut flags, &mut visible);
        observe::observe(
            dmi_id,
            DMIWidgetSnapshot {
                basics,
                flags,
                visible,
            },
        );
        // 本次点选发生在某个子项上时，返回值携带该子项编号，日志据此显示小数编号。
        // When an option was picked this frame, the update carries its child id.
        let result_id = chosen_text
            .as_deref()
            .and_then(|text| child_ids.get(text).copied())
            .unwrap_or(dmi_id);
        DMIUpdate::new(result_id, clicked, changed || trigger_changed)
    }
}

// ============================================================================
// 滑块 Slider
// ============================================================================

/// 封装滑块：绑定数值与范围，支持标签与悬停提示。
/// Slider wrapper: binds value and range with optional label and tooltip.
pub struct DMISlider<'a, Value: Numeric> {
    /// 绑定数值。 / Bound numeric value.
    value: &'a mut Value,
    /// 取值范围。 / Value range bounds.
    range: RangeInclusive<Value>,
    /// 标签文本。 / Optional label text.
    label: Option<&'a str>,
    /// 是否可交互。 / Whether interactive.
    enabled: bool,
    /// 悬停提示文本。 / Hover tooltip text.
    tooltip: Option<String>,
    /// DMI 注册名称（命名不同则额外分配编号）。
    /// Explicit DMI name; a different name allocates its own id.
    dmi_name: Option<String>,
}

impl<'a, Value: Numeric> DMISlider<'a, Value> {
    /// 构建滑块并绑定数值与范围。 / Build a slider bound to value and range.
    pub fn new(value: &'a mut Value, range: impl Into<RangeInclusive<Value>>) -> Self {
        Self {
            value,
            range: range.into(),
            label: None,
            enabled: true,
            tooltip: None,
            dmi_name: None,
        }
    }

    /// 设置是否可交互。 / Set interactivity.
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// 设置标签文本。 / Set the label text.
    pub fn label(mut self, label: &'a str) -> Self {
        self.label = Some(label);
        self
    }

    /// 设置悬停提示。 / Set hover tooltip text.
    pub fn tooltip(mut self, text: impl Into<String>) -> Self {
        self.tooltip = Some(text.into());
        self
    }

    /// 设置 DMI 注册名称。 / Set the DMI registry name.
    pub fn dmi_name(mut self, name: impl Into<String>) -> Self {
        self.dmi_name = Some(name.into());
        self
    }

    /// 显示滑块。 / Renders the slider.
    #[must_use = "交互组件结果应被检查 / inspect the interactive widget result"]
    pub fn show(self, ui: &mut Ui) -> DMIUpdate {
        let range_start = (*self.range.start()).to_f64();
        let range_end = (*self.range.end()).to_f64();
        let known_id = self.dmi_name.as_deref().and_then(id::id_by_name);
        let enabled = enabled_effective(known_id, self.enabled);
        // 可见性覆盖为 false 时跳过绘制，但仍处理请求并更新记录。
        // Hidden by override: skip drawing, still serve requests.
        if let Some(known) = known_id
            && !visible_effective(Some(known), true)
        {
            handle_state(
                known,
                &SLIDER_ARGS,
                state::DMIFrameState {
                    visible: false,
                    enabled,
                },
                |_, _| Ok(()),
                |name, value| {
                    if name == "value" {
                        *self.value = Numeric::from_f64(value.as_f64().unwrap_or_default());
                    }
                },
            );
            if let Some(mut snapshot) = observe::snapshot_of(known) {
                snapshot.visible = false;
                observe::observe(known, snapshot);
            }
            return DMIUpdate::new(known, false, false);
        }
        let mut slider = egui::Slider::new(self.value, self.range);
        if let Some(label) = self.label {
            // 标签文本同样接受覆盖。 / The label text takes overrides too.
            slider = slider.text(text_effective(known_id, label));
        }
        let response = ui.add_enabled(enabled, slider);
        let response = match &self.tooltip {
            Some(hover_text) => response.on_hover_text(hover_text.clone()),
            None => response,
        };
        let dmi_id = register(response.id, DMIWidgetKind::Slider, &self.dmi_name);
        let (trigger_click, trigger_changed) = handle_state(
            dmi_id,
            &SLIDER_ARGS,
            state::DMIFrameState {
                visible: true,
                enabled,
            },
            |_, _| Ok(()),
            |name, value| {
                if name == "value" {
                    *self.value = Numeric::from_f64(value.as_f64().unwrap_or_default());
                }
            },
        );
        if trigger_click || focus_requested(dmi_id) {
            response.request_focus();
        }
        let mut basics = DMIBasics::Slider {
            label: self.label.map(str::to_owned),
            value: (*self.value).to_f64(),
            minimum: range_start,
            maximum: range_end,
        };
        let mut flags = DMIFlags::from_response(&response, enabled);
        flags.clicked |= trigger_click;
        flags.changed |= trigger_changed;
        let mut visible = response.visible();
        state_overrides::merge_into(dmi_id, &mut basics, &mut flags, &mut visible);
        observe::observe(
            dmi_id,
            DMIWidgetSnapshot {
                basics,
                flags,
                visible,
            },
        );
        let clicked = response.clicked() || trigger_click;
        DMIUpdate::new(dmi_id, clicked, response.changed() || trigger_changed)
    }
}

/// 子项编号表的键与分组计数。 / Keys and per-group counters for child slots.
type ChildSlotMap = HashMap<(String, String), usize>;
type ChildSlotState = (HashMap<String, usize>, ChildSlotMap);

/// 为同一父组件下的子项分配稳定编号。 / Stable numeric slot per parent child.
fn child_slot(group: &str, text: &str) -> usize {
    static STATE: OnceLock<Mutex<ChildSlotState>> = OnceLock::new();
    let mut state = STATE
        .get_or_init(|| Mutex::new((HashMap::new(), HashMap::new())))
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let key = (group.to_owned(), text.to_owned());
    if let Some(slot) = state.1.get(&key) {
        return *slot;
    }
    let next = state.0.entry(group.to_owned()).or_insert(0);
    *next += 1;
    let slot = *next;
    state.1.insert(key, slot);
    slot
}

/// 按组名加选项文本查找成员编号，查不到时返回 None。
/// Resolves a member id from group name and option text.
fn group_member_id(group_name: &str, value: &Value) -> Option<DMIId> {
    let text = value.as_str()?;
    id::id_by_name(&format!("{group_name}_{}", child_slot(group_name, text)))
}

/// 列出单选组的成员文本，供非法 current 的说明与建议使用。
/// Lists radio group member labels for invalid current diagnostics.
fn group_member_texts(group_name: &str) -> Vec<String> {
    let Some(parent) = id::id_by_name(group_name) else {
        return Vec::new();
    };
    let prefix = format!("{group_name}_");
    id::list_id()
        .iter()
        .filter(|record| record.parent == parent)
        .filter_map(|record| {
            observe::snapshot_of(record.id)
                .and_then(|snapshot| match snapshot.basics {
                    DMIBasics::OptionItem { text } => Some(text),
                    _ => None,
                })
                .or_else(|| record.name.strip_prefix(&prefix).map(str::to_owned))
        })
        .collect()
}

/// 聚合单选组父编号快照：候选取自成员登记，选中值取自组绑定。
/// Group parent snapshot: options from members, current from the binding.
fn observe_group_parent(parent_id: DMIId, bound: &str, enabled: bool) {
    let mut options: Vec<String> = Vec::new();
    let mut flags = DMIFlags {
        enabled,
        clicked: false,
        focused: false,
        changed: false,
    };
    let mut visible = false;
    for record in id::list_id()
        .iter()
        .filter(|record| record.parent == parent_id)
    {
        let Some(member) = observe::snapshot_of(record.id) else {
            continue;
        };
        let DMIBasics::OptionItem { text } = &member.basics else {
            continue;
        };
        options.push(text.clone());
        flags.clicked |= member.flags.clicked;
        flags.focused |= member.flags.focused;
        flags.changed |= member.flags.changed;
        visible |= member.visible;
    }
    observe::observe(
        parent_id,
        DMIWidgetSnapshot {
            basics: DMIBasics::Select {
                current: bound.to_owned(),
                options,
            },
            flags,
            visible,
        },
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 验证按钮构建与 DMIUpdate 封装在未交互时为 false。
    /// Verifies button build and DMIUpdate read false when untouched.
    #[test]
    fn button_update_defaults_idle() {
        let _guard = crate::dmi::session_test_lock()
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let mut clicked = true;
        let mut changed = true;
        egui::__run_test_ui(|ui| {
            DesignLanguages::install(ui.ctx());
            let update = DMIButton::primary("确定").tooltip("提交").show(ui);
            clicked = update.clicked;
            changed = update.changed;
        });
        assert!(!clicked && !changed);
    }

    /// 连续多帧绘制不会让注册表增长：匿名标签不登记，命名组件复用。
    /// 300 frames must not grow the registry: free labels skip, names reuse.
    #[test]
    fn frames_do_not_grow_registry() {
        let _guard = crate::dmi::session_test_lock()
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let mut buffer = String::new();
        let mut flag = false;
        let mut number = 0.5f32;
        let options = vec!["甲".to_owned(), "乙".to_owned()];
        let mut chosen = options[0].clone();
        for _frame in 0..300 {
            egui::__run_test_ui(|ui| {
                DesignLanguages::install(ui.ctx());
                let _ = DMIButton::primary("帧测")
                    .dmi_name("case_frame_button")
                    .show(ui);
                // 未命名显示行：复刻旧版注册表/日志面板的排版来源。
                // Unnamed display lines: the old registry/log row pattern.
                DMILabel::mono("(1, \"button\", 0, \"case_frame_button\")").show(ui);
                DMILabel::caption("快照说明").show(ui);
                let _ = DMITextInput::new(&mut buffer)
                    .dmi_name("case_frame_field")
                    .show(ui);
                let _ = DMICheckbox::new(&mut flag, "帧测")
                    .dmi_name("case_frame_check")
                    .show(ui);
                let _ = DMIRadio::new(true, "帧测")
                    .dmi_name("case_frame_radio")
                    .show(ui);
                let _ = DMISelect::new("帧测", &mut chosen, &options)
                    .dmi_name("case_frame_select")
                    .show(ui);
                let _ = DMISlider::new(&mut number, 0.0..=1.0)
                    .dmi_name("case_frame_slider")
                    .show(ui);
            });
        }
        let grown = id::list_id()
            .iter()
            .filter(|record| record.name.starts_with("case_frame_"))
            .count();
        assert_eq!(
            grown, 6,
            "300 帧只应新增本用例的 6 条命名控件（匿名标签不登记）"
        );
    }

    /// 收起的分组下拉也完整登记整棵树：父编号、组头、选项全部登记，
    /// 未绘制的条目在状态记录里标记为不可见。
    /// Closed grouped select registers the whole id tree in advance.
    #[test]
    fn grouped_select_closed_registers_parent_only() {
        let _guard = crate::dmi::session_test_lock()
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        static PRESET: &[(&str, &[&str])] =
            &[("画面", &["明亮", "柔和"]), ("声音", &["清澈", "厚重"])];
        let mut chosen = "明亮";
        for _frame in 0..2 {
            egui::__run_test_ui(|ui| {
                DesignLanguages::install(ui.ctx());
                let _ = DMISelect::grouped("预设", &mut chosen, PRESET)
                    .dmi_name("case_grouped_select")
                    .show(ui);
            });
        }
        let records = id::list_id();
        let group_records: Vec<_> = records
            .iter()
            .filter(|record| record.name.starts_with("case_grouped_select"))
            .collect();
        assert_eq!(
            group_records.len(),
            7,
            "应为 1 个父编号、2 个组头、4 个选项"
        );
        let depths: std::collections::HashSet<u8> =
            group_records.iter().map(|record| record.id.depth).collect();
        assert!(
            depths.contains(&0) && depths.contains(&1) && depths.contains(&2),
            "三层编号齐备"
        );
        let option = group_records
            .iter()
            .find(|record| record.name == "case_grouped_select_2_1")
            .expect("未展开的孙项也应已登记");
        let snapshot = observe::snapshot_of(option.id).expect("预登记子项有状态记录");
        assert!(!snapshot.visible, "未绘制子项应标记为不可见");
        let header = group_records
            .iter()
            .find(|record| record.name == "case_grouped_select_1")
            .expect("组头应已登记");
        let header_snapshot = observe::snapshot_of(header.id).expect("未展开时组头也应有状态记录");
        assert!(!header_snapshot.visible, "未展开时组头应标记为不可见");
    }

    /// 单选组父编号快照聚合成员候选与当前选中项。
    /// Radio-group parent snapshot aggregates its members.
    #[test]
    fn radio_group_parent_aggregates_snapshot() {
        let _guard = crate::dmi::session_test_lock()
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let mut bound = "乙".to_owned();
        for _frame in 0..3 {
            egui::__run_test_ui(|ui| {
                DesignLanguages::install(ui.ctx());
                for option in ["甲", "乙", "丙"] {
                    let _ = DMIRadio::in_group("case_agg_radio", &mut bound, option).show(ui);
                }
            });
        }
        let parent = id::id_by_name("case_agg_radio").expect("父编号应已登记");
        let snapshot = observe::snapshot_of(parent).expect("父编号应有聚合快照");
        assert!(snapshot.visible, "成员可见时父编号也应可见");
        let DMIBasics::Select { current, options } = &snapshot.basics else {
            panic!("父编号快照应为聚合选项形态");
        };
        assert_eq!(current, "乙");
        assert_eq!(
            options,
            &["甲".to_owned(), "乙".to_owned(), "丙".to_owned()],
            "候选列表按成员出现顺序排列"
        );
    }

    /// 复选框的文本覆盖同时出现在绘制层与上报层。
    /// Checkbox text override must reach both canvas and report.
    #[test]
    fn checkbox_text_override_reaches_canvas() {
        let _guard = crate::dmi::session_test_lock()
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let ctx = egui::Context::default();
        DesignLanguages::install(&ctx);
        let mut flag = true;
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let _ = DMICheckbox::new(&mut flag, "开启同步")
                .dmi_name("case_canvas_check")
                .show(ui);
        });
        output.textures_delta.clear();
        let target = id::id_by_name("case_canvas_check").expect("复选框应已登记");
        state_overrides::set_override(target, "widget_text", Value::from("矩阵文本"));
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let _ = DMICheckbox::new(&mut flag, "开启同步")
                .dmi_name("case_canvas_check")
                .show(ui);
        });
        let drawn: Vec<String> = output
            .shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                egui::Shape::Text(text_shape) => Some(text_shape.galley.text().to_owned()),
                _ => None,
            })
            .collect();
        output.textures_delta.clear();
        assert!(
            drawn.iter().any(|text| text == "矩阵文本"),
            "绘制文本应包含覆盖值，实际为 {drawn:?}"
        );
        assert!(
            !drawn.iter().any(|text| text == "开启同步"),
            "旧声明文本不应再被绘制，实际为 {drawn:?}"
        );
        let snapshot = observe::snapshot_of(target).expect("状态记录存在");
        assert_eq!(snapshot.basics.widget_text(), "矩阵文本", "上报与绘制一致");
    }

    /// 无名称的组件不注册（编号为 SYSTEM），不写入任何条目。
    /// Unnamed widgets stay unregistered and never enter the table.
    #[test]
    fn undeclared_widget_stays_unregistered() {
        let _guard = crate::dmi::session_test_lock()
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let mut plain_id = DMIId::SYSTEM;
        egui::__run_test_ui(|ui| {
            DesignLanguages::install(ui.ctx());
            let plain = DMIButton::primary("未声明").show(ui);
            plain_id = plain.id;
        });
        assert!(plain_id.is_system(), "无名称不得注册");
    }

    /// 单选组重复绘制：一个父编号加三个子编号，不重复不增长。
    /// Radio group: one parent, three dotted children, stable across frames.
    #[test]
    fn radio_group_registers_parent_and_children() {
        let _guard = crate::dmi::session_test_lock()
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let mut bound = "甲".to_owned();
        for _frame in 0..3 {
            egui::__run_test_ui(|ui| {
                DesignLanguages::install(ui.ctx());
                for option in ["甲", "乙", "丙"] {
                    let _ = DMIRadio::in_group("case_group_radio", &mut bound, option).show(ui);
                }
            });
        }
        let records = id::list_id();
        let group_records: Vec<_> = records
            .iter()
            .filter(|record| record.name.starts_with("case_group_radio"))
            .collect();
        assert_eq!(group_records.len(), 4, "应为 1 个父号 + 3 个子号");
        let parent = group_records
            .iter()
            .find(|record| record.id.is_root())
            .unwrap();
        assert_eq!(parent.name, "case_group_radio");
        let minors: Vec<u32> = group_records
            .iter()
            .filter(|record| !record.id.is_root())
            .map(|record| record.id.level(0))
            .collect();
        assert_eq!(minors, vec![1, 2, 3], "子号按出现顺序 父号.1/.2/.3");
        for record in group_records.iter().filter(|record| !record.id.is_root()) {
            assert_eq!(record.parent, parent.id, "子编号的 parent 指向父编号");
        }
    }

    /// 命名的标签登记为 label 类型，未命名的标签不登记。
    /// Named labels register as kind label; anonymous ones stay untracked.
    #[test]
    fn named_label_registers_anonymous_does_not() {
        let _guard = crate::dmi::session_test_lock()
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        egui::__run_test_ui(|ui| {
            DesignLanguages::install(ui.ctx());
            let _ = DMILabel::heading("章节")
                .dmi_name("case_named_section_label")
                .show(ui);
            DMILabel::caption("匿名行").show(ui);
        });
        let records = id::list_id();
        let named = records
            .iter()
            .find(|record| record.name == "case_named_section_label");
        assert!(named.is_some(), "命名标签应当登记");
        assert_eq!(named.unwrap().kind, DMIWidgetKind::Label);
        let anonymous = records
            .iter()
            .filter(|record| record.name.starts_with("label-"))
            .count();
        assert_eq!(anonymous, 0, "匿名标签不得登记");
    }

    /// DMIUpdate 可复制、可比较，只包含数据，不会携带 Response。
    /// DMIUpdate is copyable comparable pure data, proven at compile time.
    #[test]
    fn dmi_update_is_pure_data() {
        let _guard = crate::dmi::session_test_lock()
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let mut interacted = false;
        egui::__run_test_ui(|ui| {
            DesignLanguages::install(ui.ctx());
            let update = DMIButton::primary("纯数据")
                .dmi_name("case_pure_data_button")
                .show(ui);
            let copied = update;
            assert_eq!(update, copied);
            interacted = copied.clicked || copied.changed;
        });
        assert!(!interacted);
    }

    /// 验证组件注册名称与编号写入注册表。
    /// Verifies explicit DMI names land in the registry with ids.
    #[test]
    fn named_button_records_dmi_id() {
        let _guard = crate::dmi::session_test_lock()
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        use crate::ui::id::list_id;
        let mut dmi_id = DMIId::SYSTEM;
        egui::__run_test_ui(|ui| {
            DesignLanguages::install(ui.ctx());
            let update = DMIButton::primary("注册")
                .dmi_name("case_register_button")
                .show(ui);
            dmi_id = update.id;
        });
        assert!(!dmi_id.is_system());
        assert!(list_id().iter().any(|record| {
            record.id == dmi_id
                && record.name == "case_register_button"
                && record.kind == DMIWidgetKind::Button
        }));
    }
}
