//! DMI 门禁示例：演示隐藏、禁用、收起菜单与可见性切换。
//! DMI gate demo: hidden, disabled, closed-popup and visibility switch cases.

use eframe::egui;
use egui_dmi::dmi::DMIConsole;
use egui_dmi::ui::{DMIButton, DMILabel, DMISelect, DesignLanguages};

/// 门禁应用：只保留控制台、下拉绑定值与选项。
/// Gate app: the console, the select binding and its options.
struct GateApp {
    /// 运行时控制台。 / The runtime console handle.
    console: DMIConsole,
    /// 下拉菜单绑定值。 / Bound value of the select.
    select_value: String,
    /// 下拉菜单选项。 / Options of the select.
    select_options: Vec<String>,
}

impl GateApp {
    /// 初始化：安装设计语言并给出下拉默认值。
    /// Init: install design language and seed the select value.
    fn new(creation_context: &eframe::CreationContext<'_>) -> Self {
        DesignLanguages::install(&creation_context.egui_ctx);
        Self {
            console: DMIConsole::spawn(&creation_context.egui_ctx),
            select_value: "甲".to_owned(),
            select_options: ["甲", "乙", "丙"].map(str::to_owned).to_vec(),
        }
    }
}

impl eframe::App for GateApp {
    /// 绘制门禁示例的全部组件，并在帧尾处理控制台命令。
    /// Draws every gate widget and pumps the console at frame end.
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ui, |ui| {
            DMILabel::heading("DMI 门禁示例").show(ui);
            DMILabel::caption(
                "在终端输入 JSON 命令；先用 list_widgets 查出编号，再测试隐藏、禁用与菜单。",
            )
            .show(ui);
            ui.separator();

            ui.horizontal(|ui| {
                let _ = DMIButton::primary("普通按钮")
                    .dmi_name("gate_button")
                    .show(ui);
                let _ = DMIButton::primary("用接口切换我")
                    .dmi_name("gate_toggle")
                    .show(ui);
                let _ = DMIButton::new("禁用按钮")
                    .dmi_name("gate_disabled")
                    .enabled(false)
                    .show(ui);
            });

            ui.horizontal(|ui| {
                DMILabel::body("下拉目标").show(ui);
                let update = DMISelect::new(
                    "门禁下拉",
                    &mut self.select_value,
                    &self.select_options,
                )
                .dmi_name("gate_select")
                .individual_ids()
                .show(ui);
                let _ = update;
            });

            // 布局隐藏的按钮：可见性由外层不可见作用域决定。
            // Layout-hidden button: visibility comes from the invisible scope.
            ui.scope_builder(egui::UiBuilder::new().invisible(), |ui| {
                let _ = DMIButton::new("布局隐藏")
                    .dmi_name("gate_scoped")
                    .show(ui);
            });

            ui.separator();
            DMILabel::caption(
                "示例：switch_widget_visibility 切换 gate_toggle；change_widget_status 修改隐藏组件会返回 ACTION_FAILED。",
            )
            .show(ui);
        });
        self.console.pump(ui);
        // 持续重绘：可见性切换与菜单开合立即反映到画面。
        // Continuous repaint shows visibility and popup changes immediately.
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_millis(16));
    }
}

/// 程序入口：启动门禁窗口。
/// Entry: opens the gate window.
fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([720.0, 420.0]),
        ..Default::default()
    };
    eframe::run_native(
        "DMI 门禁示例",
        options,
        Box::new(|creation_context| Ok(Box::new(GateApp::new(creation_context)))),
    )
}
