//! DMI 组件画廊：用 eframe 展示七组件、设计语言与编号注册表。
//! DMI gallery: eframe demo of the seven widgets and the id registry.

use eframe::egui;
use egui_dmi::dmi::DMIConsole;
use egui_dmi::ui::id;
use egui_dmi::ui::{
    DMIButton, DMICheckbox, DMILabel, DMIRadio, DMISelect, DMISlider, DMITextInput, DesignLanguages,
};

/// 场景预设分组：组名 + 组内选项，供多层编号下拉使用。
/// Static preset groups feeding the multi-level select.
static PRESET_GROUPS: &[(&str, &[&str])] = &[
    ("画面", &["明亮", "柔和"]),
    ("声音", &["清澈", "厚重"]),
    ("网络", &["低延迟", "稳定优先"]),
];

/// 画廊应用：持有各组件绑定的数据与交互日志。
/// Gallery app: bound widget data plus an interaction log.
struct GalleryApp {
    /// 用户名输入绑定。 / Bound username text.
    username: String,
    /// 密码输入绑定。 / Bound password text.
    password: String,
    /// ID输入绑定。 / Bound ID text.
    id: String,
    /// 通知开关绑定。 / Notification checkbox state.
    notifications_on: bool,
    /// 画质单选组当前值。 / Current quality radio value.
    quality_mode: String,
    /// 画质候选项。 / Quality radio options.
    quality_options: Vec<String>,
    /// 外观下拉当前值（驱动主题）。 / Appearance select value driving theme.
    appearance_name: String,
    /// 外观候选项。 / Appearance options.
    appearance_options: Vec<String>,
    /// 运行模式下拉当前值。 / Runtime mode select value.
    operation_name: String,
    /// 运行模式候选项。 / Runtime mode options.
    operation_options: Vec<String>,
    /// 场景预设当前值（分组下拉绑定）。 / Current preset from the grouped select.
    preset_name: &'static str,
    /// 速度滑块绑定。 / Speed slider value.
    speed_value: f32,
    /// 音量滑块绑定。 / Volume slider value.
    volume_value: i32,
    /// 最近一次 call_dmi 调用的应答 JSON。
    /// JSON response of the latest call_dmi invocation.
    probe_output: String,
    /// 测试台：当前所选接口名。 / Bench: selected interface name.
    probe_interface: String,
    /// 测试台：接口候选。 / Bench: interface options.
    probe_interface_options: Vec<String>,
    /// 测试台：当前所选请求类型。 / Bench: selected request kind.
    probe_request_type: String,
    /// 测试台：请求类型候选。 / Bench: request kind options.
    probe_request_type_options: Vec<String>,
    /// 测试台：当前所选复杂度。 / Bench: selected complexity.
    probe_complexity: String,
    /// 测试台：复杂度候选。 / Bench: complexity options.
    probe_complexity_options: Vec<String>,
    /// 注册表行文本缓存，仅版本变化时重建。
    /// Cached registry rows, rebuilt only on revision change.
    registry_cache: Vec<String>,
    /// 缓存对应的注册表版本号。 / Registry revision the cache was built at.
    registry_revision: u64,
    /// 运行时控制台：终端 JSON 行与帧循环的桥。
    /// Runtime console bridging terminal JSON lines and the frame loop.
    console: DMIConsole,
}

impl GalleryApp {
    /// 从创建上下文初始化：装配设计语言并定默认值。
    /// Initializes from context: installs design language, sets defaults.
    fn new(creation_context: &eframe::CreationContext<'_>) -> Self {
        DesignLanguages::install(&creation_context.egui_ctx);
        let console = DMIConsole::spawn(&creation_context.egui_ctx);
        Self {
            console,
            username: String::new(),
            password: String::new(),
            id: String::new(),
            notifications_on: true,
            quality_mode: "中画质".to_owned(),
            quality_options: ["低画质", "中画质", "高画质"].map(str::to_owned).to_vec(),
            appearance_name: "深色".to_owned(),
            appearance_options: ["浅色", "深色"].map(str::to_owned).to_vec(),
            operation_name: "标准".to_owned(),
            operation_options: ["标准", "高性能", "节能"].map(str::to_owned).to_vec(),
            preset_name: "明亮",
            speed_value: 1.0,
            volume_value: 60,
            probe_output: "调用结果在这里展示".to_owned(),
            probe_interface: "greet".to_owned(),
            probe_interface_options: [
                "greet",
                "list_widgets",
                "check_widget_status",
                "switch_widget_visibility",
            ]
            .map(str::to_owned)
            .to_vec(),
            probe_request_type: "OBSERVATION".to_owned(),
            probe_request_type_options: ["OBSERVATION", "STATE"].map(str::to_owned).to_vec(),
            probe_complexity: "standard".to_owned(),
            probe_complexity_options: ["simple", "standard", "complex"]
                .map(str::to_owned)
                .to_vec(),
            registry_cache: Vec::new(),
            registry_revision: 0,
        }
    }

    /// 按钮区：三类样式 + 禁用态 + 悬停提示。
    /// Buttons section: kinds, disabled state, tooltip.
    fn show_buttons_section(&mut self, ui: &mut egui::Ui) {
        DMILabel::heading("按钮")
            .dmi_name("section_buttons_label")
            .show(ui);
        ui.horizontal(|ui| {
            let _ = DMIButton::primary("保存设置")
                .dmi_name("save_button")
                .tooltip("写入当前配置")
                .show(ui);
            let _ = DMIButton::destructive("删除账号")
                .dmi_name("delete_button")
                .enabled(!self.username.is_empty())
                .tooltip("仅用户名非空时可删")
                .show(ui);
            let _ = DMIButton::text("了解更多")
                .dmi_name("learn_button")
                .show(ui);
        });
    }

    /// 输入区：用户名与密码框、复选框。
    /// Fields section: username, password, checkbox.
    fn show_fields_section(&mut self, ui: &mut egui::Ui) {
        DMILabel::heading("文本输入与复选框")
            .dmi_name("section_fields_label")
            .show(ui);
        ui.horizontal(|ui| {
            ui.label("用户名");
            let _ = DMITextInput::new(&mut self.username)
                .dmi_name("username_field")
                .placeholder("输入用户名…")
                .show(ui);
        });
        ui.horizontal(|ui| {
            ui.label("密码　");
            let _ = DMITextInput::new(&mut self.password)
                .dmi_name("password_field")
                .password(true)
                .placeholder("输入密码…")
                .show(ui);
        });
        let _ = DMICheckbox::new(&mut self.notifications_on, "开启通知")
            .dmi_name("notify_checkbox")
            .show(ui);
    }

    /// 选择区：单选组 + 两个下拉（外观下拉开启子项编号）。
    /// Choices section: radio group and two selects (appearance uses child ids).
    fn show_choices_section(&mut self, ui: &mut egui::Ui) {
        DMILabel::heading("单选框与下拉菜单")
            .dmi_name("section_choices_label")
            .show(ui);
        ui.horizontal(|ui| {
            ui.label("画质　");
            for option in self.quality_options.clone() {
                // 组模式：整组共用 quality_radio 父编号，成员领父编号.序号。
                // Group mode: shared parent id plus dotted child ids.
                let _ =
                    DMIRadio::in_group("quality_radio", &mut self.quality_mode, &option).show(ui);
            }
        });
        ui.horizontal(|ui| {
            ui.label("外观　");
            // 子项独立编号：选项会登记 父号.1/父号.2 条目。
            // Dotted child ids: options register parent.1/parent.2 records.
            let appearance_update = DMISelect::new(
                "theme_selector",
                &mut self.appearance_name,
                &self.appearance_options,
            )
            .dmi_name("theme_selector")
            .individual_ids()
            .show(ui);
            if appearance_update.changed {
                // 仅在选中变化时切换主题，避免每帧写入选项。
                // Switch theme only on change, not every frame.
                let chosen_theme = if self.appearance_name == "浅色" {
                    egui::Theme::Light
                } else {
                    egui::Theme::Dark
                };
                ui.ctx().set_theme(chosen_theme);
            }
            ui.label("模式　");
            let _ = DMISelect::new(
                "operation_mode",
                &mut self.operation_name,
                &self.operation_options,
            )
            .dmi_name("operation_mode")
            .show(ui);
        });
        ui.horizontal(|ui| {
            ui.label("预设　");
            // 多层编号示范：组登记 父号.n，组内选项登记 父号.n.m。
            // Multi-level demo: groups take parent.n, options parent.n.m.
            let _ = DMISelect::grouped("preset_selector", &mut self.preset_name, PRESET_GROUPS)
                .dmi_name("preset_selector")
                .show(ui);
        });
    }

    /// 滑块区：浮点与整数各一个。 / Sliders section: one float and one integer.
    fn show_sliders_section(&mut self, ui: &mut egui::Ui) {
        DMILabel::heading("滑块")
            .dmi_name("section_sliders_label")
            .show(ui);
        ui.horizontal(|ui| {
            let _ = DMISlider::new(&mut self.speed_value, 0.0..=2.0)
                .label("速度")
                .dmi_name("speed_slider")
                .show(ui);
        });
        ui.horizontal(|ui| {
            let _ = DMISlider::new(&mut self.volume_value, 0..=100)
                .label("音量")
                .dmi_name("volume_slider")
                .show(ui);
        });
    }

    /// DMI 调用测试台：三个下拉选择接口/类型/复杂度，按钮执行 call_dmi。
    /// Invocation bench: three selects pick interface, kind, tier; button runs it.
    fn show_dmi_probe_section(&mut self, ui: &mut egui::Ui) {
        DMILabel::heading("DMI 调用测试台（call_dmi）")
            .dmi_name("section_probe_label")
            .show(ui);
        DMILabel::mono("change_widget_status接口请在终端内使用").show(ui);
        ui.horizontal(|ui| {
            ui.label("接口　");
            let _ = DMISelect::new(
                "probe_interface",
                &mut self.probe_interface,
                &self.probe_interface_options,
            )
            .dmi_name("probe_interface_select")
            .show(ui);
            ui.label("类型　");
            let _ = DMISelect::new(
                "probe_request_type",
                &mut self.probe_request_type,
                &self.probe_request_type_options,
            )
            .dmi_name("probe_request_type_select")
            .show(ui);
        });
        ui.horizontal(|ui| {
            ui.label("档位　");
            let _ = DMISelect::new(
                "probe_complexity",
                &mut self.probe_complexity,
                &self.probe_complexity_options,
            )
            .dmi_name("probe_complexity_select")
            .show(ui);
        });
        ui.horizontal(|ui| {
            let _ = DMITextInput::new(&mut self.id)
                .dmi_name("dmi_id_field")
                .placeholder(if &*self.probe_interface != "greet" && &*self.probe_interface != "list_widgets" { "输入目标ID…" } else { "此接口只能以0作为ID" })
                .enabled(&*self.probe_interface != "greet")
                .show(ui);
            // 调用按钮：按三项选择组装命令，应答写回输出行与交互日志。
            // Run button assembles the command and records the response.
            let run_update = DMIButton::primary("调用").dmi_name("dmi_probe_run").show(ui);
            if run_update.clicked {
                // 目标编号按名称实时查找；状态修改附带一个演示参数。
                // Targets resolve by name; the state call carries one demo argument.
                let target_id = match self.probe_interface.as_str() {
                    "greet" | "list_widgets" => "0".to_owned(),
                    _ => self.id.clone(),
                };
                let command = format!(
                    "{{\"request_type\":\"{}\",\"interface\":\"{}\",\"target_id\":{},\"complexity\":\"{}\"}}",
                    self.probe_request_type,
                    self.probe_interface,
                    target_id,
                    self.probe_complexity,
                );
                self.probe_output = egui_dmi::dmi::call_dmi(&command);
            }
        });
        DMILabel::mono(&self.probe_output).show(ui);
    }

    /// 右侧栏：实时编号注册表快照。 / Side panel: live id registry snapshot.
    fn show_registry_panel(&mut self, ui: &mut egui::Ui) {
        egui::Panel::right("registry_panel")
            .default_size(360.0)
            .show(ui, |ui| {
                DMILabel::heading("DMI 编号注册表").show(ui);
                // 版本门控：无新条目时零拷贝复用缓存行。
                // Revision gate: reuse cached rows unless the table grew.
                let revision = id::registry_revision();
                if revision != self.registry_revision {
                    self.registry_revision = revision;
                    self.registry_cache = id::list_id().iter().map(ToString::to_string).collect();
                }
                let rows = std::mem::take(&mut self.registry_cache);
                egui::ScrollArea::vertical()
                    .auto_shrink(false)
                    .show(ui, |ui| {
                        for line in &rows {
                            DMILabel::mono(line).show(ui);
                        }
                    });
                self.registry_cache = rows;
            });
    }
}

impl eframe::App for GalleryApp {
    /// 每帧渲染：面板布局 + 组件分区 + 主题同步。
    /// Renders each frame: panels, sections, theme sync.
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::Panel::top("header_panel").show(ui, |ui| {
            DMILabel::heading("egui-dmi 测试用例").show(ui);
        });
        self.show_registry_panel(ui);
        egui::CentralPanel::default().show(ui, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                self.show_buttons_section(ui);
                ui.separator();
                self.show_fields_section(ui);
                ui.separator();
                self.show_choices_section(ui);
                ui.separator();
                self.show_sliders_section(ui);
                ui.separator();
                self.show_dmi_probe_section(ui);
            });
        });
        // 帧尾消费终端指令：本帧到达的命令在本帧执行，注册表与快照已就绪。
        // Frame-end pump: commands land after this frame's registrations.
        self.console.pump(ui);
    }
}

/// 程序入口：创建窗口并启动画廊。
/// Entry point: builds the window and runs the gallery.
fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([960.0, 660.0]),
        ..Default::default()
    };
    eframe::run_native(
        "DMI 组件画廊",
        options,
        Box::new(|creation_context| Ok(Box::new(GalleryApp::new(creation_context)))),
    )
}
