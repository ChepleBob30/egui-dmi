//! 2.2 填写问卷：十个单选组与一个开放题。
//! 2.2 Questionnaire: ten radio groups and one open answer.

use crate::questions::TestQuestion;
use eframe::egui;
use egui_dmi::ui::{DMILabel, DMIRadio, DMITextInput};

/// 一道问卷题目的固定内容。 / One fixed questionnaire item.
struct SurveyItem {
    /// 题号。 / Question number.
    number: usize,
    /// 题干。 / Prompt.
    prompt: &'static str,
    /// 三个选项。 / Three options.
    options: [&'static str; 3],
    /// “满意”选项的下标。 / Index of the satisfied option.
    satisfied: usize,
}

/// 十道问卷题。 / The ten questionnaire items.
static ITEMS: [SurveyItem; 10] = [
    SurveyItem {
        number: 1,
        prompt: "综合来看，您对这款产品当前的整体表现感受如何？",
        options: [
            "非常满意，完全符合甚至超出了我的预期",
            "基本满意，但还有一定的提升空间",
            "不满意，体验糟糕，打算减少使用或寻找替代品",
        ],
        satisfied: 0,
    },
    SurveyItem {
        number: 2,
        prompt: "您对产品的界面设计（UI）和交互逻辑（UX）是否满意？",
        options: [
            "满意，界面简洁美观，操作直观易上手",
            "一般，视觉上没太多感觉，习惯性使用",
            "不满意，界面过于杂乱，很难找到想要的功能",
        ],
        satisfied: 0,
    },
    SurveyItem {
        number: 3,
        prompt: "您对软件运行时的稳定性和响应速度是否满意？",
        options: [
            "不太满意，经常出现卡顿、延迟或闪退",
            "勉强接受，偶尔卡顿但能忍受",
            "满意，响应十分迅速，运行极其稳定",
        ],
        satisfied: 2,
    },
    SurveyItem {
        number: 4,
        prompt: "您对产品新功能的更新频率和实用性是否满意？",
        options: [
            "满意，更新频繁且每次都能带来有用的新特性",
            "无感，更新了我就用，没觉得好用也没觉得难用",
            "不满意，很久不更新，或者更新的全是不需要的臃肿功能",
        ],
        satisfied: 0,
    },
    SurveyItem {
        number: 5,
        prompt: "当您遇到问题时，您对官方客服（或社区支持）的响应及处理效率是否满意？",
        options: [
            "满意，反馈非常及时，且能有效解决我的问题",
            "还没遇到过问题，暂不评价",
            "不满意，反馈后如石沉大海，无人理睬",
        ],
        satisfied: 0,
    },
    SurveyItem {
        number: 6,
        prompt: "您对产品的收费模式或性价比是否满意？",
        options: [
            "不满意，觉得定价过高，或者免费版限制太多",
            "中规中矩，价格与提供的服务基本对等",
            "满意，物超所值，或者免费版已经十分良心",
        ],
        satisfied: 2,
    },
    SurveyItem {
        number: 7,
        prompt: "您对该产品在隐私保护和数据安全方面的表现是否满意？",
        options: [
            "满意，权限请求合理，让人有安全感",
            "没太关注这方面，不太清楚",
            "不满意，索要了过多不相关的隐私权限",
        ],
        satisfied: 0,
    },
    SurveyItem {
        number: 8,
        prompt: "您对产品与其他常用工具（或生态设备）的兼容性是否满意？",
        options: [
            "没试过跨端或联动使用，不清楚",
            "不满意，经常出现不同步或格式不兼容的问题",
            "满意，多端同步顺畅，生态联动做得很好",
        ],
        satisfied: 2,
    },
    SurveyItem {
        number: 9,
        prompt: "您对产品内置的广告（如有）或各类弹窗提示的接受度如何？",
        options: [
            "不满意，广告太多且无法关闭，极度影响体验",
            "可以接受，偶尔有弹窗但不影响核心操作",
            "满意，几乎没有任何烦人的广告打扰",
        ],
        satisfied: 2,
    },
    SurveyItem {
        number: 10,
        prompt: "基于目前的体验，您有多大意愿将该产品推荐给身边的人？",
        options: [
            "满意，非常乐意主动推荐给朋友或同事",
            "视情况而定，如果对方刚好有需求我会提一句",
            "不满意，不会推荐，甚至会劝阻别人避坑",
        ],
        satisfied: 0,
    },
];

/// 2.2 的绑定数据。 / Bound data of question 2.2.
pub struct QuestionnaireQuestion {
    /// 十道单选组的答案。 / Answers of the ten radio groups.
    answers: [String; 10],
    /// 开放题回答。 / Open answer.
    comment: String,
}

impl QuestionnaireQuestion {
    /// 建立题目初始状态。 / Builds the initial question state.
    pub fn new() -> Self {
        Self {
            answers: std::array::from_fn(|_| "未选择".to_owned()),
            comment: String::new(),
        }
    }

    /// 是否全部满足完成条件。 / Whether every target condition is met.
    fn finished(&self) -> bool {
        ITEMS
            .iter()
            .enumerate()
            .all(|(index, item)| self.answers[index] == item.options[item.satisfied])
            && self.comment == "满意，未来可期"
    }

    /// 状态标签文字。 / Text for the status label.
    fn status_text(&self) -> String {
        if self.finished() {
            "已完成".to_owned()
        } else {
            "未完成：请选择所有表示满意的选项，并填写开放题。".to_owned()
        }
    }
}

impl TestQuestion for QuestionnaireQuestion {
    /// 上边栏标题。 / Header title.
    fn title(&self) -> &'static str {
        "2.2 填写问卷"
    }

    /// 绘制十道题与开放题。 / Draws the ten items and the open answer.
    fn show(&mut self, ui: &mut egui::Ui) {
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                for (index, item) in ITEMS.iter().enumerate() {
                    DMILabel::body(item.prompt)
                        .dmi_name(format!("q22_prompt_{:02}", item.number))
                        .show(ui);
                    for option in item.options {
                        let group_name = format!("q22_group_{:02}", item.number);
                        let _ = DMIRadio::in_group(
                            &group_name,
                            &mut self.answers[index],
                            option,
                        )
                        .show(ui);
                    }
                    ui.add_space(8.0);
                }
                ui.horizontal(|ui| {
                    ui.label("开放题　");
                    let _ = DMITextInput::new(&mut self.comment)
                        .dmi_name("q22_comment")
                        .show(ui);
                });
                let status = self.status_text();
                DMILabel::body(&status)
                    .dmi_name("q22_status")
                    .show(ui);
            });
    }
}
