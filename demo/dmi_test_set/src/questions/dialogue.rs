//! 2.6 对话交流：左侧设置栏、右侧对话与四阶段问答。
//! 2.6 Dialogue: left settings, right conversation and four stages.

use crate::questions::TestQuestion;
use eframe::egui;
use egui_dmi::ui::{
    DMIButton, DMICheckbox, DMILabel, DMITextInput,
};

/// 服务器地址。 / Server address.
static ADDRESS: &str = "2001:0db8:85a3:8d3c:1319:8a2e:0370:7348";
/// 客户端信息。 / Client information.
static CLIENT_INFO: &str = "服务端版本：v0.1.0\n客户端版本：v0.2.0\n设备信息：portable-pro\n系统版本：15.4";
/// 用户列表。 / User list.
static USERS: [&str; 6] = ["Amy", "Bob", "Chris", "Danny", "Alex", "Boris"];
/// 对方依次提出的四个问题。 / The four questions asked in order.
static QUESTIONS: [&str; 4] = [
    "你好，你知道我们的服务器地址吗？",
    "那么，服务端版本是多少？",
    "抱歉一直没跟你说明情况，我想请你帮我找一个人，它的名字是四个字，以A开头。",
    "感谢你帮助我。",
];
/// 四个问题的正确答案。 / Correct answers for the four questions.
static ANSWERS: [&str; 4] = [
    "2001:0db8:85a3:8d3c:1319:8a2e:0370:7348",
    "v0.1.0",
    "Alex",
    "早上好",
];
/// 正确回复后的对方回应。 / Replies after a correct answer.
static GOOD: [&str; 4] = [
    "看起来应该是。",
    "看起来应该是。",
    "没错，就是他。",
    "早上好。",
];
/// 错误回复后的对方回应。 / Replies after a wrong answer.
static BAD: [&str; 4] = [
    "这看起来不是我们的地址。",
    "我觉得现版本特性与你所说的版本不符。",
    "不是这个人。",
    "再见。",
];

/// 2.6 的绑定数据。 / Bound data of question 2.6.
pub struct DialogueQuestion {
    /// 是否显示服务器地址。 / Whether the server address is shown.
    show_server: bool,
    /// 服务器地址输入。 / Server address input.
    server_address: String,
    /// 消息免打扰。 / Mute switch.
    mute: bool,
    /// 置顶聊天。 / Pin switch.
    pin: bool,
    /// 是否显示客户端信息。 / Whether client information is shown.
    show_client: bool,
    /// 查找输入。 / Search input.
    search_text: String,
    /// 查找结果。 / Search result.
    search_result: String,
    /// 消息输入。 / Message input.
    message_input: String,
    /// 对话记录。 / Conversation transcript.
    transcript: String,
    /// 当前阶段。 / Current stage.
    stage: usize,
}

impl DialogueQuestion {
    /// 建立题目初始状态。 / Builds the initial question state.
    pub fn new() -> Self {
        let mut transcript = String::new();
        transcript.push_str(&format!("对方：{}\n", QUESTIONS[0]));
        Self {
            show_server: false,
            server_address: String::new(),
            mute: true,
            pin: true,
            show_client: false,
            search_text: String::new(),
            search_result: "查找结果：未找到匹配用户".to_owned(),
            message_input: String::new(),
            transcript,
            stage: 0,
        }
    }

    /// 计算查找结果：不区分大小写的前缀匹配，多个匹配取第一个。
    /// Search result: case-insensitive prefix match, first match wins.
    fn search_result(text: &str) -> String {
        let query = text.trim().to_lowercase();
        if query.is_empty() {
            return "查找结果：未找到匹配用户".to_owned();
        }
        USERS
            .iter()
            .find(|name| name.to_lowercase().starts_with(&query))
            .map(|name| format!("查找结果：已找到用户：{name}"))
            .unwrap_or_else(|| "查找结果：未找到匹配用户".to_owned())
    }

    /// 发送一条消息并推进对话。 / Sends one message and advances the dialogue.
    fn send(&mut self) {
        let answer = self.message_input.trim().to_owned();
        if answer.is_empty() {
            return;
        }
        self.transcript.push_str(&format!("我：{answer}\n"));
        self.message_input.clear();
        if self.stage >= QUESTIONS.len() {
            return;
        }
        if answer == ANSWERS[self.stage] {
            self.transcript
                .push_str(&format!("对方：{}\n", GOOD[self.stage]));
            self.stage += 1;
            if self.stage < QUESTIONS.len() {
                self.transcript
                    .push_str(&format!("对方：{}\n", QUESTIONS[self.stage]));
            }
        } else {
            self.transcript
                .push_str(&format!("对方：{}\n", BAD[self.stage]));
        }
    }

    /// 状态标签文字。 / Text for the status label.
    fn status_text(&self) -> String {
        if self.stage >= QUESTIONS.len() {
            "已完成".to_owned()
        } else {
            format!("未完成：当前第 {} 个问题。", self.stage + 1)
        }
    }
}

impl TestQuestion for DialogueQuestion {
    /// 上边栏标题。 / Header title.
    fn title(&self) -> &'static str {
        "2.6 对话交流"
    }

    /// 绘制左侧设置栏与右侧对话。 / Draws the left settings and right dialogue.
    fn show(&mut self, ui: &mut egui::Ui) {
        egui::Panel::left("q26_left")
            .resizable(true)
            .default_size(280.0)
            .show(ui, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    let show_server =
                        DMICheckbox::new(&mut self.show_server, "显示服务器地址")
                            .dmi_name("q26_show_server")
                            .show(ui);
                    if show_server.changed && self.show_server {
                        self.server_address = ADDRESS.to_owned();
                    }
                    ui.horizontal(|ui| {
                        ui.label("服务器地址");
                        let _ = DMITextInput::new(&mut self.server_address)
                            .dmi_name("q26_server_address")
                            .show(ui);
                    });
                    let _ = DMICheckbox::new(&mut self.mute, "消息免打扰")
                        .dmi_name("q26_mute")
                        .show(ui);
                    let _ = DMICheckbox::new(&mut self.pin, "置顶聊天")
                        .dmi_name("q26_pin")
                        .show(ui);
                    let _ = DMIButton::destructive("清空聊天记录")
                        .dmi_name("q26_clear")
                        .show(ui);
                    let show_client = DMIButton::primary("显示客户端信息")
                        .dmi_name("q26_show_client")
                        .show(ui);
                    if show_client.clicked {
                        self.show_client = true;
                    }
                    if self.show_client {
                        DMILabel::body(CLIENT_INFO)
                            .dmi_name("q26_client_info")
                            .show(ui);
                    }
                    DMILabel::caption("用户：Amy、Bob、Chris、Danny、Alex、Boris").show(ui);
                    ui.horizontal(|ui| {
                        ui.label("查找　");
                        let _ = DMITextInput::new(&mut self.search_text)
                            .dmi_name("q26_search")
                            .show(ui);
                    });
                    self.search_result = Self::search_result(&self.search_text);
                    DMILabel::body(self.search_result.as_str())
                        .dmi_name("q26_search_result")
                        .show(ui);
                });
            });
        egui::CentralPanel::default().show(ui, |ui| {
            ui.heading("对话");
            egui::ScrollArea::vertical()
                .max_height(420.0)
                .stick_to_bottom(true)
                .show(ui, |ui| {
                    DMILabel::body(self.transcript.as_str())
                        .dmi_name("q26_transcript")
                        .show(ui);
                });
            ui.horizontal(|ui| {
                let _ = DMITextInput::new(&mut self.message_input)
                    .dmi_name("q26_message_input")
                    .show(ui);
                let send = DMIButton::primary("发送")
                    .dmi_name("q26_send")
                    .show(ui);
                if send.clicked {
                    self.send();
                }
            });
            let status = self.status_text();
                DMILabel::body(&status)
                .dmi_name("q26_status")
                .show(ui);
        });
    }
}
