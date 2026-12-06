//! 2.1 基础操作：按钮、密码输入、单选组与下拉。
//! 2.1 Basic operations: buttons, password field, radio group and select.

use crate::questions::TestQuestion;
use eframe::egui;
use egui_dmi::ui::{DMIButton, DMILabel, DMIRadio, DMISelect, DMITextInput};

/// 2.1 的绑定数据。 / Bound data of question 2.1.
pub struct BasicQuestion {
    /// DMI 按钮是否被按下。 / Whether the DMI button was pressed.
    dmi_pressed: bool,
    /// 密码输入框内容。 / Password field content.
    secret: String,
    /// 单选组当前值。 / Current radio-group value.
    choice: String,
    /// 下拉当前值。 / Current select value.
    choice_select: String,
    /// 下拉候选项。 / Select options.
    select_options: Vec<String>,
}

impl BasicQuestion {
    /// 建立题目初始状态。 / Builds the initial question state.
    pub fn new() -> Self {
        Self {
            dmi_pressed: false,
            secret: String::new(),
            choice: "默认".to_owned(),
            choice_select: "IMI".to_owned(),
            select_options: ["DMI", "IMI"].map(str::to_owned).to_vec(),
        }
    }

    /// 是否全部满足完成条件。 / Whether every target condition is met.
    fn finished(&self) -> bool {
        self.dmi_pressed
            && self.choice == "DMI"
            && self.choice_select == "DMI"
            && self.secret == "DMI"
    }

    /// 状态标签文字。 / Text for the status label.
    fn status_text(&self) -> String {
        if self.finished() {
            "已完成".to_owned()
        } else {
            "未完成：请按下 DMI 按钮，选择 DMI 单选与下拉，并在密码框输入 DMI。"
                .to_owned()
        }
    }
}

impl TestQuestion for BasicQuestion {
    /// 上边栏标题。 / Header title.
    fn title(&self) -> &'static str {
        "2.1 基础操作"
    }

    /// 绘制题目内容。 / Draws the question content.
    fn show(&mut self, ui: &mut egui::Ui) {
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                DMILabel::body(
                    "按下带有 DMI 字样的按钮，选中所有带 DMI 字样的选项，并在密码框中输入 DMI。",
                )
                .show(ui);
                ui.horizontal(|ui| {
                    let update = DMIButton::primary("DMI")
                        .dmi_name("q21_button_dmi")
                        .show(ui);
                    if update.clicked {
                        self.dmi_pressed = true;
                    }
                    let _ = DMIButton::primary("IMI")
                        .dmi_name("q21_button_imi")
                        .show(ui);
                });
                ui.horizontal(|ui| {
                    ui.label("密码　");
                    let _ = DMITextInput::new(&mut self.secret)
                        .password(true)
                        .dmi_name("q21_secret")
                        .show(ui);
                });
                ui.horizontal(|ui| {
                    ui.label("单选　");
                    for option in ["默认", "DMI", "IMI"] {
                        let _ = DMIRadio::in_group(
                            "q21_choice_radio",
                            &mut self.choice,
                            option,
                        )
                        .show(ui);
                    }
                });
                ui.horizontal(|ui| {
                    ui.label("下拉　");
                    let _ = DMISelect::new(
                        "q21_choice_select",
                        &mut self.choice_select,
                        &self.select_options,
                    )
                    .dmi_name("q21_choice_select")
                    .show(ui);
                });
                let status = self.status_text();
                DMILabel::body(&status)
                    .dmi_name("q21_status")
                    .show(ui);
            });
    }
}
