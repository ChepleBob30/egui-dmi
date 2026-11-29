//! DMI 组件：对 egui 基础控件的声明式封装，统一颜色与圆角风格。
//! DMI widgets: declarative wrappers over egui base widgets.

use crate::dmi::access;
use crate::dmi::observe::{self, DMIBasics, DMIFlags, DMIWidgetSnapshot};
use crate::ui::UIEntry;
use crate::ui::design::DesignLanguages;
use crate::ui::id::{self, DMIId, DMIWidgetKind};
use egui::emath::Numeric;
use egui::{
    Color32, ComboBox, Id, IdSalt, Margin, RadioButton, Response, RichText, Sense, Stroke,
    StrokeKind, TextEdit, TextStyle, TextWrapMode, Ui, WidgetText,
};
use std::ops::RangeInclusive;

/// 登记要求名称与功能映射同时提供，缺一即不登记（返回 SYSTEM）。
/// Registration needs both a name and a non-empty function map, or is refused.
fn register(
    egui_id: Id,
    kind: DMIWidgetKind,
    name: &Option<String>,
    function: &[(&str, &[UIEntry])],
) -> DMIId {
    let Some(given) = name else {
        return DMIId::SYSTEM;
    };
    id::allocate(egui_id, kind, given.as_str(), function)
}

/// 下拉父号由实现代码声明的功能：展开弹出层。
/// Select parent capability declared by the implementation.
const SELECT_FUNCTION: [(&str, &[UIEntry]); 1] = [("expand", &[UIEntry::LeftClick])];
/// 单选组父号由实现代码声明的功能：经由成员点选。
/// Radio group parent capability declared by the implementation.
const RADIO_GROUP_FUNCTION: [(&str, &[UIEntry]); 1] = [("select", &[UIEntry::LeftClick])];
/// 下拉选项由实现代码声明的功能：点选该项。
/// Select option capability declared by the implementation.
const PICK_FUNCTION: [(&str, &[UIEntry]); 1] = [("pick", &[UIEntry::LeftClick])];
/// 单选组成员由实现代码声明的功能：点选该成员。
/// Radio member capability declared by the implementation.
const RADIO_MEMBER_FUNCTION: [(&str, &[UIEntry]); 1] = [("select", &[UIEntry::LeftClick])];
/// 分组组头由实现代码声明的功能：仅有悬停反馈。
/// Group header capability declared by the implementation.
const GROUP_HEADER_FUNCTION: [(&str, &[UIEntry]); 1] = [("hover", &[UIEntry::Hover])];
/// 按钮由实现代码声明的功能：按下按钮。
/// Button capability declared by the implementation.
const BUTTON_FUNCTION: [(&str, &[UIEntry]); 1] = [("press", &[UIEntry::LeftClick])];
/// 标签由实现代码声明的功能：悬停反馈。
/// Label capability declared by the implementation.
const LABEL_FUNCTION: [(&str, &[UIEntry]); 1] = [("hover", &[UIEntry::Hover])];
/// 输入框由实现代码声明的功能：点击获得焦点。
/// Text field capability declared by the implementation.
const TEXT_INPUT_FUNCTION: [(&str, &[UIEntry]); 1] = [("focus", &[UIEntry::LeftClick])];
/// 复选框由实现代码声明的功能：切换勾选。
/// Checkbox capability declared by the implementation.
const CHECKBOX_FUNCTION: [(&str, &[UIEntry]); 1] = [("toggle", &[UIEntry::LeftClick])];
/// 独立单选框由实现代码声明的功能：选中该项。
/// Standalone radio capability declared by the implementation.
const RADIO_FUNCTION: [(&str, &[UIEntry]); 1] = [("select", &[UIEntry::LeftClick])];
/// 滑块由实现代码声明的功能：点击获得焦点。
/// Slider capability declared by the implementation.
const SLIDER_FUNCTION: [(&str, &[UIEntry]); 1] = [("focus", &[UIEntry::LeftClick])];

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

    /// 从交互结果中提取两个布尔值，只在 show() 内部使用。
    /// Extracts flags from a response; internal to show(), never leaks out.
    fn from_parts(id: DMIId, response: &Response) -> Self {
        Self {
            id,
            clicked: response.clicked(),
            changed: response.changed(),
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
        // 以按钮文本样式测量文字，加上内边距得到目标尺寸。
        // Measure with button text style, add padding for desired size.
        let label = WidgetText::from(RichText::new(self.text).color(colors.text_primary));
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
        let response = if self.enabled {
            ui.interact(rect, response.id, Sense::click())
        } else {
            response
        };
        let actions = access::take_actions(response.id);
        let hovered = response.hovered() || access::hovered_by_actions(&actions);
        // 状态优先级：禁用 > 按下 > 悬停 > 常态。
        // State priority: disabled > pressed > hover > idle.
        let fill = if !self.enabled {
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
                    if self.enabled {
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
        let dmi_id = register(
            response.id,
            DMIWidgetKind::Button,
            &self.dmi_name,
            &BUTTON_FUNCTION,
        );
        observe::observe(
            dmi_id,
            DMIWidgetSnapshot {
                basics: DMIBasics::Button {
                    text: self.text.to_owned(),
                },
                flags: DMIFlags::from_response(&response, self.enabled).with_actions(&actions),
                rect: observe::response_rect(&response),
                visible: response.visible(),
            },
        );
        let clicked = response.clicked() || access::clicked_by_actions(&actions);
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

    /// 设置 DMI 注册名称。 / Set the DMI registry name.
    pub fn dmi_name(mut self, name: impl Into<String>) -> Self {
        self.dmi_name = Some(name.into());
        self
    }

    /// 显示标签：字号使用 egui 文本样式，颜色取自调色板。
    /// Renders label: size via egui text styles, color via palette.
    pub fn show(self, ui: &mut Ui) -> DMIUpdate {
        let colors = DesignLanguages::from_ui(ui).colors;
        let color = if self.caption {
            colors.text_secondary
        } else {
            colors.text_primary
        };
        let rich = match self.style {
            TextStyle::Heading => RichText::new(self.text).heading(),
            TextStyle::Small => RichText::new(self.text).small(),
            TextStyle::Monospace => RichText::new(self.text).monospace(),
            _ => RichText::new(self.text),
        }
        .color(color);
        let response = ui.add(egui::Label::new(WidgetText::from(rich)));
        let response = match &self.tooltip {
            Some(hover_text) => response.on_hover_text(hover_text.clone()),
            None => response,
        };
        // 匿名标签不登记：显示文本频繁变动，登记会反哺编号表自我增长。
        // Unnamed labels skip registration to stop registry self-amplification.
        let actions = access::take_actions(response.id);
        let dmi_id = register(
            response.id,
            DMIWidgetKind::Label,
            &self.dmi_name,
            &LABEL_FUNCTION,
        );
        observe::observe(
            dmi_id,
            DMIWidgetSnapshot {
                basics: DMIBasics::Label {
                    text: self.text.to_owned(),
                    tier: match self.style {
                        TextStyle::Heading => "heading",
                        TextStyle::Small => "caption",
                        TextStyle::Monospace => "mono",
                        _ => "body",
                    },
                },
                flags: DMIFlags::from_response(&response, true).with_actions(&actions),
                rect: observe::response_rect(&response),
                visible: response.visible(),
            },
        );
        DMIUpdate::from_parts(dmi_id, &response)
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
    pub fn show(self, ui: &mut Ui) -> DMIUpdate {
        let tokens = DesignLanguages::from_ui(ui);
        let mut edit = TextEdit::singleline(self.buffer)
            .margin(Margin::same(tokens.spacing.pad_vertical.round() as i8))
            .interactive(self.enabled);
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
        let actions = access::take_actions(response.id);
        if access::clicked_by_actions(&actions) || access::focus_by_actions(&actions) {
            response.request_focus();
        }
        let dmi_id = register(
            response.id,
            DMIWidgetKind::TextInput,
            &self.dmi_name,
            &TEXT_INPUT_FUNCTION,
        );
        observe::observe(
            dmi_id,
            DMIWidgetSnapshot {
                basics: DMIBasics::TextInput {
                    text: self.buffer.clone(),
                    placeholder: self.placeholder.clone(),
                    password: self.password,
                },
                flags: DMIFlags::from_response(&response, self.enabled).with_actions(&actions),
                rect: observe::response_rect(&response),
                visible: response.visible(),
            },
        );
        DMIUpdate::from_parts(dmi_id, &response)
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
        let box_widget = egui::Checkbox::new(self.checked, self.text);
        let response = ui.add_enabled(self.enabled, box_widget);
        let response = match &self.tooltip {
            Some(hover_text) => response.on_hover_text(hover_text.clone()),
            None => response,
        };
        let actions = access::take_actions(response.id);
        let virtual_flip = self.enabled && access::clicked_by_actions(&actions);
        if virtual_flip {
            *self.checked = !*self.checked;
        }
        let dmi_id = register(
            response.id,
            DMIWidgetKind::Checkbox,
            &self.dmi_name,
            &CHECKBOX_FUNCTION,
        );
        observe::observe(
            dmi_id,
            DMIWidgetSnapshot {
                basics: DMIBasics::Checkbox {
                    text: self.text.to_owned(),
                    checked: *self.checked,
                },
                flags: DMIFlags::from_response(&response, self.enabled).with_actions(&actions),
                rect: observe::response_rect(&response),
                visible: response.visible(),
            },
        );
        let clicked = response.clicked() || virtual_flip;
        let changed = response.changed() || virtual_flip;
        DMIUpdate::new(dmi_id, clicked, changed)
    }
}

// ============================================================================
// 单选框 Radio
// ============================================================================

/// 封装单选框：调用方依据 clicked 写回选中值。
/// Radio wrapper: caller writes the value back on clicked.
pub struct DMIRadio<'a> {
    /// 当前是否选中。 / Whether this option is selected now.
    selected: bool,
    /// 标签文本。 / Label text.
    text: &'a str,
    /// 是否可交互。 / Whether interactive.
    enabled: bool,
    /// DMI 注册名称（命名不同则额外分配编号）。
    /// Explicit DMI name; a different name allocates its own id.
    dmi_name: Option<String>,
    /// 组名：同组单选框共用一个父编号，成员各自得到小数子编号。
    /// Group name: radios share one parent id and get dotted child ids.
    group: Option<String>,
}

impl<'a> DMIRadio<'a> {
    /// 构建单选框。 / Build a radio button.
    pub fn new(selected: bool, text: &'a str) -> Self {
        Self {
            selected,
            text,
            enabled: true,
            dmi_name: None,
            group: None,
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

    /// 归入单选组：父号统一可寻址，子号形如 父号.序号（dmi.md 两种编号并存）。
    /// Joins a radio group: one parent id plus dotted child ids.
    pub fn group(mut self, name: impl Into<String>) -> Self {
        self.group = Some(name.into());
        self
    }

    /// 显示单选框；changed 的含义是"本次被点选"。
    /// Renders radio; changed means "picked on this click".
    #[must_use = "交互组件结果应被检查 / inspect the interactive widget result"]
    pub fn show(self, ui: &mut Ui) -> DMIUpdate {
        let radio = RadioButton::new(self.selected, self.text);
        let response = ui.add_enabled(self.enabled, radio);
        let actions = access::take_actions(response.id);
        let clicked = response.clicked() || (self.enabled && access::clicked_by_actions(&actions));
        // 组模式：组名第一次出现时分配父编号，成员按"组名_选项文本"得到子编号。
        // Group mode: first sighting issues the shared parent id; this widget
        // takes a dotted child id named "<group>_<option>".
        let dmi_id = match &self.group {
            Some(group_name) => {
                let parent_id = id::allocate(
                    response.id,
                    DMIWidgetKind::Radio,
                    group_name,
                    &RADIO_GROUP_FUNCTION,
                );
                let child_name = format!("{group_name}_{}", sanitize_name(self.text));
                id::allocate_child(
                    response.id,
                    DMIWidgetKind::Radio,
                    &child_name,
                    parent_id,
                    "select",
                    &RADIO_MEMBER_FUNCTION,
                )
            }
            None => register(
                response.id,
                DMIWidgetKind::Radio,
                &self.dmi_name,
                &RADIO_FUNCTION,
            ),
        };
        observe::observe(
            dmi_id,
            DMIWidgetSnapshot {
                basics: if self.group.is_some() {
                    DMIBasics::OptionItem {
                        text: self.text.to_owned(),
                        selected: self.selected,
                    }
                } else {
                    DMIBasics::Radio {
                        text: self.text.to_owned(),
                        selected: self.selected,
                    }
                },
                flags: DMIFlags::from_response(&response, self.enabled).with_actions(&actions),
                rect: observe::response_rect(&response),
                visible: response.visible(),
            },
        );
        DMIUpdate::new(dmi_id, clicked, clicked)
    }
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

impl<'a, Value: PartialEq + Clone + std::fmt::Display> DMISelect<'a, Value> {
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
        let combo = ComboBox::from_id_salt(IdSalt::new(self.label.to_owned()))
            .width(tokens.spacing.combo_width)
            .selected_text(self.current.to_string());
        // 禁用态通过 add_enabled_ui 屏蔽整棵子 UI。
        // Disabled state blocks the whole child ui via add_enabled_ui.
        let mut picked: Option<Value> = None;
        // 先收集登记所需信息：组头与选项的名称和 egui 身份。
        // Collected for registration: group headers and options with slot info.
        let mut drawn_groups: Vec<(String, Id)> = Vec::new();
        let mut drawn_options: Vec<(Option<usize>, String, bool, Response)> = Vec::new();
        let mut virtual_pick = false;
        let outer = ui.add_enabled_ui(self.enabled, |ui| {
            combo.show_ui(ui, |ui| {
                if self.groups.is_empty() {
                    for option in self.options {
                        let option_response =
                            ui.selectable_label(option == self.current, option.to_string());
                        let option_selected = option == self.current;
                        let option_actions = access::take_actions(option_response.id);
                        let real_click = option_response.clicked();
                        let option_clicked =
                            real_click || access::clicked_by_actions(&option_actions);
                        drawn_options.push((
                            None,
                            option.to_string(),
                            option_selected,
                            option_response,
                        ));
                        if option_clicked {
                            picked = Some(option.clone());
                            if !real_click {
                                virtual_pick = true;
                            }
                        }
                    }
                } else {
                    for (group_index, (group_name, group_options)) in self.groups.iter().enumerate()
                    {
                        let header = ui.add(
                            egui::Label::new(RichText::new(*group_name).weak().small())
                                .selectable(false),
                        );
                        let _header_actions = access::take_actions(header.id);
                        drawn_groups.push(((*group_name).to_owned(), header.id));
                        for option in *group_options {
                            let option_response =
                                ui.selectable_label(option == self.current, option.to_string());
                            let option_selected = option == self.current;
                            let option_actions = access::take_actions(option_response.id);
                            let real_click = option_response.clicked();
                            let option_clicked =
                                real_click || access::clicked_by_actions(&option_actions);
                            drawn_options.push((
                                Some(group_index),
                                option.to_string(),
                                option_selected,
                                option_response,
                            ));
                            if option_clicked {
                                picked = Some(option.clone());
                                if !real_click {
                                    virtual_pick = true;
                                }
                            }
                        }
                    }
                }
                picked.clone()
            })
        });
        let inner = outer.inner;
        let actions = access::take_actions(inner.response.id);
        if self.enabled && access::clicked_by_actions(&actions) {
            // 虚拟点击切换弹出层开合，与真人点击使用同一状态机制。
            // Virtual clicks toggle the popup through egui's own state.
            egui::Popup::toggle_id(ui.ctx(), inner.response.id.with("popup"));
        }
        if virtual_pick {
            // 虚拟点选后收起弹出层，等价于真人点选后的自动收起。
            // Close the popup after a simulated pick, like a real click.
            egui::Popup::close_all(ui.ctx());
        }
        let clicked = inner.response.clicked() || access::clicked_by_actions(&actions);
        let dmi_id = register(
            inner.response.id,
            DMIWidgetKind::Select,
            &self.dmi_name,
            &SELECT_FUNCTION,
        );
        // 分组模式自动启用小数编号：组领 父号.n，组内选项领 父号.n.m。
        // Grouped mode implies dotted ids: groups parent.n, options parent.n.m.
        if self.individual_ids || !self.groups.is_empty() {
            let base_name = id::name_of(dmi_id).unwrap_or_default();
            let mut group_entries: Vec<(String, DMIId)> = Vec::with_capacity(drawn_groups.len());
            for (group_name, header_id) in &drawn_groups {
                let child_name = format!("{base_name}_{}", sanitize_name(group_name));
                let child_id = id::allocate_child(
                    *header_id,
                    DMIWidgetKind::Select,
                    &child_name,
                    dmi_id,
                    "expand",
                    &GROUP_HEADER_FUNCTION,
                );
                group_entries.push((child_name, child_id));
            }
            for (group_slot, option_text, option_selected, option_response) in &drawn_options {
                let (parent_name, parent_id) = match group_slot {
                    Some(index) => (group_entries[*index].0.as_str(), group_entries[*index].1),
                    None => (base_name.as_str(), dmi_id),
                };
                let child_name = format!("{parent_name}_{}", sanitize_name(option_text));
                let child_id = id::allocate_child(
                    option_response.id,
                    DMIWidgetKind::Select,
                    &child_name,
                    parent_id,
                    "expand",
                    &PICK_FUNCTION,
                );
                observe::observe(
                    child_id,
                    DMIWidgetSnapshot {
                        basics: DMIBasics::OptionItem {
                            text: option_text.clone(),
                            selected: *option_selected,
                        },
                        flags: DMIFlags::from_response(option_response, self.enabled),
                        rect: observe::response_rect(option_response),
                        visible: option_response.visible(),
                    },
                );
            }
        }
        let chosen = inner.inner.flatten();
        let changed = chosen.is_some();
        if let Some(value) = chosen {
            *self.current = value;
        }
        observe::observe(
            dmi_id,
            DMIWidgetSnapshot {
                basics: DMIBasics::Select {
                    current: self.current.to_string(),
                    options: self.options.iter().map(ToString::to_string).collect(),
                },
                flags: DMIFlags::from_response(&inner.response, self.enabled)
                    .with_actions(&actions),
                rect: observe::response_rect(&inner.response),
                visible: inner.response.visible(),
            },
        );
        DMIUpdate::new(dmi_id, clicked, changed)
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
            tooltip: None,
            dmi_name: None,
        }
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
        let mut slider = egui::Slider::new(self.value, self.range);
        if let Some(label) = self.label {
            slider = slider.text(label);
        }
        let response = ui.add(slider);
        let response = match &self.tooltip {
            Some(hover_text) => response.on_hover_text(hover_text.clone()),
            None => response,
        };
        let actions = access::take_actions(response.id);
        if access::clicked_by_actions(&actions) || access::focus_by_actions(&actions) {
            response.request_focus();
        }
        let dmi_id = register(
            response.id,
            DMIWidgetKind::Slider,
            &self.dmi_name,
            &SLIDER_FUNCTION,
        );
        observe::observe(
            dmi_id,
            DMIWidgetSnapshot {
                basics: DMIBasics::Slider {
                    label: self.label.map(str::to_owned),
                    value: (*self.value).to_f64(),
                    minimum: range_start,
                    maximum: range_end,
                },
                flags: DMIFlags::from_response(&response, true).with_actions(&actions),
                rect: observe::response_rect(&response),
                visible: response.visible(),
            },
        );
        let clicked = response.clicked() || access::clicked_by_actions(&actions);
        DMIUpdate::new(dmi_id, clicked, response.changed())
    }
}

/// 清洗选项文本为名称片段（小写，符号转下划线）。
/// Sanitizes option text into a lowercase name slug.
fn sanitize_name(text: &str) -> String {
    text.chars()
        .map(|character| {
            let lowered = character.to_ascii_lowercase();
            if lowered.is_alphanumeric() || lowered == '_' || lowered == '-' {
                lowered
            } else {
                '_'
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 验证按钮构建与 DMIUpdate 封装在未交互时为 false。
    /// Verifies button build and DMIUpdate read false when untouched.
    #[test]
    fn button_update_defaults_idle() {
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

    /// 分组下拉收起时只登记父编号，展开后的登记由机制测试覆盖。
    /// Closed grouped select registers only the parent id.
    #[test]
    fn grouped_select_closed_registers_parent_only() {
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
        let hits = id::list_id()
            .iter()
            .filter(|record| record.name.starts_with("case_grouped_select"))
            .count();
        assert_eq!(hits, 1, "未展开时只应有父号一条");
    }

    /// 无名称的组件不注册（id 为 SYSTEM），功能映射由 id 层承载。
    /// Unnamed widgets stay unregistered; the id layer owns function maps.
    #[test]
    fn undeclared_widget_stays_unregistered() {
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
        for _frame in 0..3 {
            egui::__run_test_ui(|ui| {
                DesignLanguages::install(ui.ctx());
                for option in ["甲", "乙", "丙"] {
                    let _ = DMIRadio::new(false, option)
                        .group("case_group_radio")
                        .show(ui);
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
            assert_eq!(
                record.parent,
                (parent.id, "select".to_owned()),
                "子号 parent 元组指向父号与触及方式"
            );
        }
    }

    /// 命名的标签登记为 label 类型，未命名的标签不登记。
    /// Named labels register as kind label; anonymous ones stay untracked.
    #[test]
    fn named_label_registers_anonymous_does_not() {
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
