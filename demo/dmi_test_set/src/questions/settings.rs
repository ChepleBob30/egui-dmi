//! 2.5 修改设置：从画廊简化出的设置页。
//! 2.5 Settings: a trimmed version of the gallery settings.

use crate::questions::TestQuestion;
use eframe::egui;
use egui_dmi::ui::{DMICheckbox, DMILabel, DMIRadio, DMISelect, DMISlider, DMITextInput};

/// 场景预设分组，与画廊一致。 / Preset groups, matching the gallery.
static PRESET_GROUPS: &[(&str, &[&str])] = &[
    ("画面", &["明亮", "柔和"]),
    ("声音", &["清澈", "厚重"]),
    ("网络", &["低延迟", "稳定优先"]),
];

/// 2.5 的设置绑定。 / Settings bindings of question 2.5.
pub struct SettingsQuestion {
    /// 用户名。 / Username.
    username: String,
    /// 密码。 / Password.
    password: String,
    /// 通知开关。 / Notification switch.
    notifications_on: bool,
    /// 画质当前值。 / Current quality.
    quality_mode: String,
    /// 画质候选项。 / Quality options.
    quality_options: Vec<String>,
    /// 外观当前值。 / Current appearance.
    appearance_name: String,
    /// 外观候选项。 / Appearance options.
    appearance_options: Vec<String>,
    /// 模式当前值。 / Current operation mode.
    operation_name: String,
    /// 模式候选项。 / Operation options.
    operation_options: Vec<String>,
    /// 预设当前值。 / Current preset.
    preset_name: &'static str,
    /// 速度。 / Speed.
    speed_value: f32,
    /// 音量。 / Volume.
    volume_value: i32,
}

impl SettingsQuestion {
    /// 建立与画廊一致的初始值。 / Builds the gallery's initial values.
    pub fn new() -> Self {
        Self {
            username: String::new(),
            password: String::new(),
            notifications_on: true,
            quality_mode: "中画质".to_owned(),
            quality_options: ["低画质", "中画质", "高画质"]
                .map(str::to_owned)
                .to_vec(),
            appearance_name: "深色".to_owned(),
            appearance_options: ["浅色", "深色"].map(str::to_owned).to_vec(),
            operation_name: "标准".to_owned(),
            operation_options: ["标准", "高性能", "节能"]
                .map(str::to_owned)
                .to_vec(),
            preset_name: "明亮",
            speed_value: 1.0,
            volume_value: 60,
        }
    }

    /// 是否满足全部目标。 / Whether every target value is reached.
    fn finished(&self) -> bool {
        self.username == "DMI Test"
            && self.quality_mode == "高画质"
            && self.preset_name == "稳定优先"
            && (self.speed_value - 0.94).abs() < 0.001
            && self.password.is_empty()
            && self.notifications_on
            && self.appearance_name == "深色"
            && self.operation_name == "标准"
            && self.volume_value == 60
    }

    /// 状态标签文字。 / Text for the status label.
    fn status_text(&self) -> String {
        if self.finished() {
            "已完成".to_owned()
        } else {
            String::new()
        }
    }
}

impl TestQuestion for SettingsQuestion {
    /// 上边栏标题。 / Header title.
    fn title(&self) -> &'static str {
        "2.5 修改设置"
    }

    /// 绘制设置页。 / Draws the settings page.
    fn show(&mut self, ui: &mut egui::Ui) {
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label("用户名");
                    let _ = DMITextInput::new(&mut self.username)
                        .dmi_name("q2.5-username_field")
                        .show(ui);
                });
                ui.horizontal(|ui| {
                    ui.label("密码　");
                    let _ = DMITextInput::new(&mut self.password)
                        .password(true)
                        .dmi_name("q2.5-password_field")
                        .show(ui);
                });
                let _ = DMICheckbox::new(&mut self.notifications_on, "开启通知")
                    .dmi_name("q2.5-notify_checkbox")
                    .show(ui);
                ui.horizontal(|ui| {
                    ui.label("画质　");
                    for option in self.quality_options.clone() {
                        let _ = DMIRadio::in_group(
                            "q2.5-quality_radio",
                            &mut self.quality_mode,
                            &option,
                        )
                        .show(ui);
                    }
                });
                ui.horizontal(|ui| {
                    ui.label("外观　");
                    let _ = DMISelect::new(
                        "q2.5-theme_selector",
                        &mut self.appearance_name,
                        &self.appearance_options,
                    )
                    .dmi_name("q2.5-theme_selector")
                    .individual_ids()
                    .show(ui);
                    ui.label("模式　");
                    let _ = DMISelect::new(
                        "q2.5-operation_mode",
                        &mut self.operation_name,
                        &self.operation_options,
                    )
                    .dmi_name("q2.5-operation_mode")
                    .show(ui);
                });
                ui.horizontal(|ui| {
                    ui.label("预设　");
                    let _ = DMISelect::grouped(
                        "q2.5-preset_selector",
                        &mut self.preset_name,
                        PRESET_GROUPS,
                    )
                    .dmi_name("q2.5-preset_selector")
                    .show(ui);
                });
                ui.horizontal(|ui| {
                    let _ = DMISlider::new(&mut self.speed_value, 0.0..=2.0)
                        .label("速度")
                        .dmi_name("q2.5-speed_slider")
                        .show(ui);
                });
                ui.horizontal(|ui| {
                    let _ = DMISlider::new(&mut self.volume_value, 0..=100)
                        .label("音量")
                        .dmi_name("q2.5-volume_slider")
                        .show(ui);
                });
                let status = self.status_text();
                DMILabel::body(&status)
                    .dmi_name("q2.5-status")
                    .show(ui);
            });
    }
}
