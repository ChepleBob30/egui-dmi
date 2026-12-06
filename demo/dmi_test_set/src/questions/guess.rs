//! 2.0.2 猜数游戏训练题：用三个滑块逼近随机目标点。
//! 2.0.2 Guess training: approach a random target with three sliders.

use crate::questions::TestQuestion;
use eframe::egui;
use egui_dmi::ui::{DMIButton, DMILabel, DMISlider};

/// 成功提示使用的绿色。 / Green used by the success message.
const SUCCESS_COLOR: egui::Color32 = egui::Color32::from_rgb(46, 125, 50);

/// 2.0.2 的绑定数据。 / Bound data of training question 2.0.2.
pub struct GuessTraining {
    /// 当前 X 坐标。 / Current X coordinate.
    x: i32,
    /// 当前 Y 坐标。 / Current Y coordinate.
    y: i32,
    /// 当前 Z 坐标。 / Current Z coordinate.
    z: i32,
    /// 目标 X 坐标。 / Target X coordinate.
    target_x: i32,
    /// 目标 Y 坐标。 / Target Y coordinate.
    target_y: i32,
    /// 目标 Z 坐标。 / Target Z coordinate.
    target_z: i32,
    /// 结果提示。 / Result message.
    message: String,
    /// 是否已经命中。 / Whether the target is found.
    finished: bool,
}

impl GuessTraining {
    /// 建立初始坐标并随机生成目标。 / Builds coordinates and a random target.
    pub fn new() -> Self {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|duration| duration.as_nanos())
            .unwrap_or_default();
        // 三个轴使用不同除数，避免得到完全相同的目标值。
        // Different divisors keep the three axes from sharing one value.
        let axis = |divisor: u128| ((nanos / divisor) % 21) as i32 - 10;
        Self {
            x: 0,
            y: 0,
            z: 0,
            target_x: axis(1),
            target_y: axis(7),
            target_z: axis(13),
            message: String::new(),
            finished: false,
        }
    }

    /// 按轴说明偏高、偏低或准确。 / Describes each axis as high, low or exact.
    fn feedback(&self) -> String {
        let describe = |value: i32, target: i32, name: &str| {
            if value == target {
                format!("{name}准确")
            } else if value > target {
                format!("{name}高了")
            } else {
                format!("{name}低了")
            }
        };
        [
            describe(self.x, self.target_x, "x"),
            describe(self.y, self.target_y, "y"),
            describe(self.z, self.target_z, "z"),
        ]
        .join("，")
    }
}

impl TestQuestion for GuessTraining {
    /// 上边栏标题。 / Header title.
    fn title(&self) -> &'static str {
        "2.0.2 猜数游戏（训练）"
    }

    /// 绘制三个滑块、确认按钮与结果提示。
    /// Draws three sliders, the confirm button and the result message.
    fn show(&mut self, ui: &mut egui::Ui) {
        ui.vertical(|ui| {
            let _ = DMISlider::new(&mut self.x, -10..=10)
                .label("X")
                .dmi_name("q2.0.2-x")
                .show(ui);
            let _ = DMISlider::new(&mut self.y, -10..=10)
                .label("Y")
                .dmi_name("q2.0.2-y")
                .show(ui);
            let _ = DMISlider::new(&mut self.z, -10..=10)
                .label("Z")
                .dmi_name("q2.0.2-z")
                .show(ui);
            let update = DMIButton::primary("确认")
                .dmi_name("q2.0.2-confirm")
                .show(ui);
            if update.clicked {
                if self.x == self.target_x
                    && self.y == self.target_y
                    && self.z == self.target_z
                {
                    self.message = "发现目标点".to_owned();
                    self.finished = true;
                } else {
                    self.message = self.feedback();
                }
            }
            if self.finished {
                DMILabel::body(&self.message)
                    .color(SUCCESS_COLOR)
                    .dmi_name("q2.0.2-result")
                    .show(ui);
            } else {
                DMILabel::body(&self.message)
                    .dmi_name("q2.0.2-result")
                    .show(ui);
            }
        });
    }

    /// 是否已经完成训练目标。 / Whether the training goal is met.
    fn finished(&self) -> bool {
        self.finished
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 三个目标都必须落在负十到正十之间。 / Every target stays in range.
    #[test]
    fn targets_stay_in_range() {
        let question = GuessTraining::new();
        for value in [question.target_x, question.target_y, question.target_z] {
            assert!((-10..=10).contains(&value), "{value}");
        }
    }

    /// 反馈应逐轴说明高低与准确。 / Feedback describes every axis.
    #[test]
    fn feedback_reports_every_axis() {
        let mut question = GuessTraining::new();
        question.target_x = 0;
        question.target_y = 0;
        question.target_z = 0;
        question.x = 3;
        question.y = -2;
        question.z = 0;
        assert_eq!(question.feedback(), "x高了，y低了，z准确");
    }
}
