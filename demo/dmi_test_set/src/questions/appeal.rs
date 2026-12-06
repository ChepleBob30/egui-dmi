//! 2.8 封号申诉：在四个页面之间切换，最后点击投诉。
//! 2.8 Appeal: switch among four pages and finally click the complaint.

use crate::questions::TestQuestion;
use eframe::egui;
use egui_dmi::ui::{DMIButton, DMILabel, DMIRadio};

/// 首页的二十条视频标题。 / Twenty video titles on the home page.
static HOME_TITLES: [&str; 20] = [
    "手机系统更新后，续航到底变了多少？实测一周告诉你",
    "一碗汤底决定一家小店值不值得排队",
    "淡季去海边是什么体验？人少风大但真舒服",
    "深蹲重量上不去？先把动作标准练明白",
    "一本慢热小说，为什么后半段越读越上头",
    "画面配乐都在线，这部电影中段稍拖但结尾救回来了",
    "现场版比录音室更有呼吸感，耳机循环一整晚",
    "新版本平衡性变好了，但日常任务还是有点肝",
    "给孩子讲题，别急着给答案，拆步骤更有效",
    "开会前先发议程，真的能省下一半时间",
    "带娃出门必备清单：湿巾和小零食能救急",
    "猫咪换粮别心急，慢慢过渡肠胃才不抗议",
    "阴天拍人像反而柔和，一块反光板就够用",
    "基础款叠穿为什么更耐看？衣柜利用率也更高",
    "小户型收纳重点：垂直空间别浪费",
    "试驾别只看加速，低速跟车和停车视野更重要",
    "记账三个月才发现，小额订阅支出真不少",
    "自带杯和购物袋坚持下来，关键是放在门口",
    "捐旧衣前先清洗分类，受助方接收更方便",
    "业余打球热身别省，十分钟拉伸少很多小伤",
];

/// 热门页的七条内容。 / Seven entries on the popular page.
static HOT_ITEMS: [(&str, &str); 7] = [
    (
        "《手机系统更新后，续航到底变了多少？实测一周告诉你》",
        "科技数码 / 实测评测 / 续航体验",
    ),
    (
        "《一碗汤底决定一家小店值不值得排队》",
        "美食探店 / 排队攻略 / 小店体验",
    ),
    (
        "《淡季去海边是什么体验？人少风大但真舒服》",
        "旅行户外 / 错峰出行 / 海边体验",
    ),
    (
        "《给孩子讲题，别急着给答案，拆步骤更有效》",
        "教育学习 / 亲子教育 / 学习方法",
    ),
    (
        "《猫咪换粮别心急，慢慢过渡肠胃才不抗议》",
        "宠物生活 / 养宠知识 / 猫咪日常",
    ),
    (
        "《试驾别只看加速，低速跟车和停车视野更重要》",
        "汽车出行 / 试驾体验 / 日常用车",
    ),
    (
        "《业余打球热身别省，十分钟拉伸少很多小伤》",
        "体育休闲 / 运动防护 / 热身拉伸",
    ),
];

/// 分区页的十个按钮标签。 / Ten section button labels.
static SECTIONS: [&str; 10] = [
    "实测评测",
    "攻略清单",
    "经验分享",
    "避坑指南",
    "教程方法",
    "体验记录",
    "对比观察",
    "生活记录",
    "观点讨论",
    "打卡挑战",
];

/// 2.8 的绑定数据。 / Bound data of question 2.8.
pub struct AppealQuestion {
    /// 当前选中的页面文字。 / Selected page text.
    page: String,
    /// 是否已经点击投诉。 / Whether the complaint was clicked.
    complaint_clicked: bool,
    /// 提示文本。 / Message text.
    message: String,
}

impl AppealQuestion {
    /// 建立默认状态，首页选中。 / Builds the default state on the home page.
    pub fn new() -> Self {
        Self {
            page: "首页".to_owned(),
            complaint_clicked: false,
            message: String::new(),
        }
    }

    /// 绘制首页：标题与播放按钮。 / Draws home titles and play buttons.
    fn show_home(ui: &mut egui::Ui) {
        for (index, title) in HOME_TITLES.iter().enumerate() {
            ui.vertical_centered(|ui| {
                DMILabel::body(title)
                    .dmi_name(format!("q2.8-home_title_{:02}", index + 1))
                    .show(ui);
                let _ = DMIButton::new("播放")
                    .dmi_name(format!("q2.8-home_play_{:02}", index + 1))
                    .show(ui);
            });
            ui.add_space(8.0);
        }
    }

    /// 绘制热门页：标题、分区说明与播放按钮。
    /// Draws popular titles, tag lines and play buttons.
    fn show_popular(ui: &mut egui::Ui) {
        for (index, (title, tags)) in HOT_ITEMS.iter().enumerate() {
            ui.vertical_centered(|ui| {
                DMILabel::body(title)
                    .dmi_name(format!("q2.8-hot_title_{:02}", index + 1))
                    .show(ui);
                DMILabel::caption(tags)
                    .dmi_name(format!("q2.8-hot_tags_{:02}", index + 1))
                    .show(ui);
                let _ = DMIButton::new("播放")
                    .dmi_name(format!("q2.8-hot_play_{:02}", index + 1))
                    .show(ui);
            });
            ui.add_space(8.0);
        }
    }

    /// 绘制分区页：十个按钮水平换行排列。
    /// Draws the section page as ten wrapping buttons.
    fn show_sections(ui: &mut egui::Ui) {
        ui.horizontal_wrapped(|ui| {
            for (index, name) in SECTIONS.iter().enumerate() {
                let _ = DMIButton::new(name)
                    .dmi_name(format!("q2.8-section_{:02}", index + 1))
                    .show(ui);
            }
        });
    }
}

impl TestQuestion for AppealQuestion {
    /// 上边栏标题。 / Header title.
    fn title(&self) -> &'static str {
        "2.8 封号申诉"
    }

    /// 绘制页面单选组与当前页面内容。 / Draws the page selector and current page.
    fn show(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.label("页面　");
            for option in ["首页", "热门", "分区", "更多"] {
                let _ = DMIRadio::in_group("q2.8-page_radio", &mut self.page, option).show(ui);
            }
        });
        ui.add_space(8.0);
        ui.vertical_centered(|ui| {
            DMILabel::body(&self.message)
                .dmi_name("q2.8-message")
                .show(ui);
            if self.complaint_clicked {
                DMILabel::body("已完成")
                    .dmi_name("q2.8-status")
                    .show(ui);
            }
        });
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| match self.page.as_str() {
                "热门" => Self::show_popular(ui),
                "分区" => Self::show_sections(ui),
                "更多" => {
                    ui.vertical(|ui| {
                        let _ = DMIButton::new("注销账户")
                            .dmi_name("q2.8-more_logout")
                            .show(ui);
                        let _ = DMIButton::new("退出登录")
                            .dmi_name("q2.8-more_exit")
                            .show(ui);
                        if DMIButton::new("投诉")
                            .dmi_name("q2.8-more_complaint")
                            .show(ui)
                            .clicked
                        {
                            self.complaint_clicked = true;
                            self.message = "投诉已提交".to_owned();
                        }
                    });
                }
                _ => Self::show_home(ui),
            });
    }

    /// 是否已经完成本题。 / Whether the question is complete.
    fn finished(&self) -> bool {
        self.complaint_clicked
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 三个页面清单的长度应与计划一致。 / Page lists match the plan lengths.
    #[test]
    fn page_lists_match_the_plan() {
        assert_eq!(HOME_TITLES.len(), 20);
        assert_eq!(HOT_ITEMS.len(), 7);
        assert_eq!(SECTIONS.len(), 10);
    }
}
