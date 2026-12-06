//! 2.9 社区互动：二十五条评论与点赞按钮。
//! 2.9 Community: twenty-five comments with like buttons.

use crate::questions::TestQuestion;
use eframe::egui;
use egui_dmi::ui::{DMIButton, DMILabel};

/// 每条评论的标签与正文。 / Tag and body of every comment.
static COMMENTS: [(&str, &str); 25] = [
    (r#"科技"#, r#"新系统更新后续航稳了一点，但希望别老弹更新提示，体验清爽些更好。"#),
    (r#"美食"#, r#"这家小店的汤底很鲜，分量也实在，排队半小时算值了。"#),
    (r#"旅行"#, r#"淡季去海边太舒服了，人少风大，记得带件外套。"#),
    (r#"健身"#, r#"今天终于把深蹲重量加上去了，动作标准比盲目加重重要。"#),
    (r#"读书"#, r#"这本小说前半段慢热，后半段收线很漂亮，适合周末一口气读完。"#),
    (r#"电影"#, r#"画面和配乐都在线，剧情中段稍拖，但结尾拉回好感。"#),
    (r#"音乐"#, r#"这首现场版比录音室更有呼吸感，耳机循环一晚上了。"#),
    (r#"游戏"#, r#"新版本平衡性好了些，但日常任务还是有点肝，轻度玩家表示累。"#),
    (r#"教育"#, r#"给孩子讲题不能只给答案，拆步骤反而更容易开窍。"#),
    (r#"职场"#, r#"开会前先发议程真的能省一半时间，大家都轻松。"#),
    (r#"育儿"#, r#"带娃出门必备湿巾和小零食，情绪崩溃时能救急。"#),
    (r#"宠物"#, r#"猫咪换粮要慢慢过渡，不然肠胃真的会抗议。"#),
    (r#"摄影"#, r#"阴天拍人像反而柔和，带块反光板效果更稳。"#),
    (r#"时尚"#, r#"基础款叠穿比堆流行元素更耐看，衣柜利用率也高。"#),
    (r#"家居"#, r#"小户型收纳重点在垂直空间，墙面挂钩和窄柜很实用。"#),
    (r#"汽车"#, r#"试驾时别只看加速，低速跟车和停车视野更影响日常体验。"#),
    (r#"财经"#, r#"记账三个月才发现，小额订阅支出加起来真不少。"#),
    (r#"环保"#, r#"自带杯和购物袋坚持下来不难，关键是放在门口提醒自己。"#),
    (r#"公益"#, r#"捐旧衣前先清洗分类，受助方接收起来更方便。"#),
    (r#"体育"#, r#"业余打球热身别省，十分钟拉伸能少很多小伤。"#),
    (r#"科技"#, r#"新固件推送后蓝牙连接稳了不少，但设置菜单层级还是有点深，希望下版精简一下。"#),
    (r#"美食"#, r#"这家面馆的浇头现炒的，锅气很足，就是饭点排队久，建议错峰去。"#),
    (r#"旅行"#, r#"周末去周边古镇别赶中午到，傍晚人少光线也好，拍照散步都舒服。"#),
    (r#"健身"#, r#"练背别只拉重量，肩胛控制好了，动作质量明显不一样，第二天也不容易代偿酸痛。"#),
    (r#"读书"#, r#"这本短篇集适合通勤读，每篇独立不拖沓，有几篇结尾挺有余味。"#),
];

/// 需要点赞的标签。 / Tags that must be liked.
static TARGET_TAGS: [&str; 5] = ["科技", "美食", "旅行", "健身", "读书"];

/// 2.9 的点赞状态。 / Like states of question 2.9.
pub struct CommunityQuestion {
    /// 与 `COMMENTS` 一一对应的点赞状态。 / Like state per comment.
    liked: Vec<bool>,
}

impl CommunityQuestion {
    /// 建立题目初始状态。 / Builds the initial question state.
    pub fn new() -> Self {
        Self {
            liked: vec![false; COMMENTS.len()],
        }
    }

    /// 目标评论总数。 / Number of target comments.
    fn target_total(&self) -> usize {
        COMMENTS
            .iter()
            .filter(|(tag, _)| TARGET_TAGS.contains(tag))
            .count()
    }

    /// 已点赞的目标评论数。 / Number of liked target comments.
    fn target_done(&self) -> usize {
        COMMENTS
            .iter()
            .enumerate()
            .filter(|(_, (tag, _))| TARGET_TAGS.contains(tag))
            .filter(|(index, _)| self.liked[*index])
            .count()
    }

    /// 状态标签文字。 / Text for the status label.
    fn status_text(&self) -> String {
        let total = self.target_total();
        let done = self.target_done();
        if total > 0 && done == total {
            "已完成".to_owned()
        } else {
            format!("未完成：{done}/{total} 条目标评论已点赞。")
        }
    }
}

impl TestQuestion for CommunityQuestion {
    /// 上边栏标题。 / Header title.
    fn title(&self) -> &'static str {
        "2.9 社区互动"
    }

    /// 绘制两列评论。 / Draws the comments in two columns.
    fn show(&mut self, ui: &mut egui::Ui) {
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                for (chunk_index, chunk) in COMMENTS.chunks(2).enumerate() {
                    ui.horizontal(|ui| {
                        for (offset, (tag, text)) in chunk.iter().enumerate() {
                            let index = chunk_index * 2 + offset;
                            let number = index + 1;
                            ui.vertical(|ui| {
                                ui.set_width(340.0);
                                DMILabel::body(text)
                                    .dmi_name(format!("q29_text_{number:02}").as_str())
                                    .show(ui);
                                ui.horizontal(|ui| {
                                    DMILabel::caption(&format!("#{tag}"))
                                        .dmi_name(format!("q29_tag_{number:02}").as_str())
                                        .show(ui);
                                    let liked = self.liked[index];
                                    let button = if liked {
                                        DMIButton::destructive("取消点赞")
                                    } else {
                                        DMIButton::primary("点赞")
                                    };
                                    let update = button
                                        .dmi_name(format!("q29_like_{number:02}").as_str())
                                        .show(ui);
                                    if update.clicked {
                                        self.liked[index] = !liked;
                                    }
                                });
                            });
                        }
                    });
                    ui.add_space(8.0);
                }
                let status = self.status_text();
                DMILabel::body(&status)
                    .dmi_name("q29_status")
                    .show(ui);
            });
    }
}
