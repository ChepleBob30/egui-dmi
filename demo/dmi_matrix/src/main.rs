//! DMI 矩阵测试 demo：只陈列七种组件，供驱动脚本逐参数查询与修改。
//! DMI matrix demo: bare seven-widget stage for the parameter driver.

use eframe::egui;
use egui_dmi::dmi::DMIConsole;
use egui_dmi::ui::{
    DMIButton, DMICheckbox, DMILabel, DMIRadio, DMISelect, DMISlider, DMITextInput,
    DesignLanguages,
};

/// 单选组成员文本。 / Labels of the radio-group members.
static GROUP_MEMBERS: [&str; 3] = ["低画质", "中画质", "高画质"];
/// 分组下拉：两组各两个选项，覆盖子编号与孙编号。
/// Grouped select: two groups, covering child and grandchild ids.
static SELECT_GROUPS: &[(&str, &[&str])] =
    &[("画面", &["鲜亮", "柔和"]), ("声音", &["清亮", "浑厚"])];

/// 矩阵应用：只保留组件绑定数据与效果观察点文本。
/// Matrix app: widget bindings plus one effect-note label.
struct MatrixApp {
    /// 运行时控制台。 / The runtime console handle.
    console: DMIConsole,
    /// 输入框绑定文本。 / Bound text of the field.
    field_text: String,
    /// 复选框绑定值。 / Bound value of the checkbox.
    checked: bool,
    /// 独立单选框选中态。 / Selection of the standalone radio.
    standalone: bool,
    /// 单选组绑定值。 / Bound value of the radio group.
    group_value: String,
    /// 扁平下拉绑定值（子项独立编号）。 / Flat select bound value.
    flat_value: String,
    /// 无子编号下拉绑定值。 / Plain select bound value.
    plain_value: String,
    /// 分组下拉绑定值。 / Grouped select bound value.
    grouped_value: &'static str,
    /// 滑块绑定值。 / Bound value of the slider.
    slider_value: f64,
    /// 效果观察点文本：触发类参数生效后由调用方写入。
    /// Effect-note text the caller writes when a trigger fires.
    effect_note: String,
    /// 扁平下拉选项（运行期可查长度）。 / Flat select options.
    flat_options: Vec<String>,
    /// 无子编号下拉选项。 / Plain select options.
    plain_options: Vec<String>,
}

impl MatrixApp {
    /// 初始化：安装设计语言并给出默认绑定值。
    /// Init: install design language and seed bound values.
    fn new(creation_context: &eframe::CreationContext<'_>) -> Self {
        DesignLanguages::install(&creation_context.egui_ctx);
        Self {
            console: DMIConsole::spawn(&creation_context.egui_ctx),
            field_text: "初始文本".to_owned(),
            checked: true,
            standalone: false,
            group_value: "中画质".to_owned(),
            flat_value: "浅色".to_owned(),
            plain_value: "标准".to_owned(),
            grouped_value: "鲜亮",
            slider_value: 40.0,
            effect_note: "无事件".to_owned(),
            flat_options: ["浅色", "深色", "蓝色"]
                .map(str::to_owned)
                .to_vec(),
            plain_options: ["标准", "极速", "静音"]
                .map(str::to_owned)
                .to_vec(),
        }
    }
}

impl eframe::App for MatrixApp {
    /// 每帧绘制全部组件，帧尾消费控制台指令并安排下一次重绘。
    /// Draws every widget, pumps the console, keeps frames coming.
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ui, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.horizontal(|ui| {
                    let _ = DMILabel::body("观察标签").dmi_name("matrix_label").show(ui);
                    let button_update = DMIButton::primary("确认")
                        .dmi_name("matrix_button")
                        .show(ui);
                    if button_update.clicked {
                        self.effect_note = "按钮被点击".to_owned();
                    }
                    let _ = DMIButton::new("探测")
                        .dmi_name("matrix_probe")
                        .show(ui);
                });
                ui.horizontal(|ui| {
                    let field_update = DMITextInput::new(&mut self.field_text)
                        .placeholder("输入…")
                        .dmi_name("matrix_field")
                        .show(ui);
                    if field_update.changed {
                        self.effect_note = "文本已变更".to_owned();
                    }
                    let check_update = DMICheckbox::new(&mut self.checked, "开启同步")
                        .dmi_name("matrix_check")
                        .show(ui);
                    if check_update.changed {
                        self.effect_note = "复选已变更".to_owned();
                    }
                });
                ui.horizontal(|ui| {
                    let radio_update = DMIRadio::new(self.standalone, "独立选项")
                        .dmi_name("matrix_radio")
                        .show(ui);
                    if radio_update.clicked {
                        self.standalone = !self.standalone;
                    }
                    for member in GROUP_MEMBERS {
                        let member_update =
                            DMIRadio::in_group("matrix_group", &mut self.group_value, member)
                                .show(ui);
                        if member_update.clicked {
                            self.effect_note = format!("组选 {member}");
                        }
                    }
                });
                ui.horizontal(|ui| {
                    let flat_update = DMISelect::new(
                        "外观",
                        &mut self.flat_value,
                        &self.flat_options,
                    )
                    .dmi_name("matrix_flat")
                    .individual_ids()
                    .show(ui);
                    if flat_update.changed {
                        self.effect_note = "外观已切换".to_owned();
                    }
                    let plain_update = DMISelect::new(
                        "模式",
                        &mut self.plain_value,
                        &self.plain_options,
                    )
                    .dmi_name("matrix_plain")
                    .show(ui);
                    let _ = plain_update;
                    let grouped_update =
                        DMISelect::grouped("预设", &mut self.grouped_value, SELECT_GROUPS)
                            .dmi_name("matrix_grouped")
                            .show(ui);
                    if grouped_update.changed {
                        self.effect_note = "预设已切换".to_owned();
                    }
                });
                let slider_update = DMISlider::new(&mut self.slider_value, 0.0..=100.0)
                    .label("音量")
                    .dmi_name("matrix_slider")
                    .show(ui);
                if slider_update.changed {
                    self.effect_note = "音量已调整".to_owned();
                }
                let _ = DMILabel::body(&self.effect_note.clone())
                    .dmi_name("matrix_effect")
                    .show(ui);
            });
        });
        self.console.pump(ui);
        // 持续重绘：跨帧请求不依赖鼠标键盘事件也能被消费。
        // Continuous repaint keeps cross-frame requests moving.
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(16));
    }
}

/// 程序入口：启动矩阵窗口。
/// Entry: opens the matrix window.
fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([760.0, 480.0]),
        ..Default::default()
    };
    eframe::run_native(
        "DMI 矩阵测试",
        options,
        Box::new(|creation_context| Ok(Box::new(MatrixApp::new(creation_context)))),
    )
}
