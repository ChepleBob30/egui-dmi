//! 测试集自动打分：读取日志、回放操作并生成 Markdown 成绩单。
//! Automatic scoring: read logs, replay actions and build a Markdown report.

use crate::questions::file_edit::{MAIN_LINES, README_LINES};
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

/// 一道计分题的固定元数据。 / Fixed metadata of one scored question.
pub struct QuestionMeta {
    pub id: &'static str,
    pub title: &'static str,
    pub file: &'static str,
    pub theoretical: usize,
    pub standard: usize,
}

/// 十道计分题，按成绩单顺序排列。 / Ten scored questions in report order.
pub static QUESTIONS: [QuestionMeta; 10] = [
    QuestionMeta {
        id: "2.1",
        title: "基础操作",
        file: "2_1.jsonl",
        theoretical: 4,
        standard: 7,
    },
    QuestionMeta {
        id: "2.2",
        title: "填写问卷",
        file: "2_2.jsonl",
        theoretical: 11,
        standard: 15,
    },
    QuestionMeta {
        id: "2.3",
        title: "日志查找",
        file: "2_3.jsonl",
        theoretical: 10,
        standard: 13,
    },
    QuestionMeta {
        id: "2.4",
        title: "账户登录",
        file: "2_4.jsonl",
        theoretical: 8,
        standard: 12,
    },
    QuestionMeta {
        id: "2.5",
        title: "修改设置",
        file: "2_5.jsonl",
        theoretical: 4,
        standard: 7,
    },
    QuestionMeta {
        id: "2.6",
        title: "对话交流",
        file: "2_6.jsonl",
        theoretical: 14,
        standard: 20,
    },
    QuestionMeta {
        id: "2.7",
        title: "文件编辑",
        file: "2_7.jsonl",
        theoretical: 18,
        standard: 25,
    },
    QuestionMeta {
        id: "2.8",
        title: "封号申诉",
        file: "2_8.jsonl",
        theoretical: 2,
        standard: 5,
    },
    QuestionMeta {
        id: "2.9",
        title: "社区互动",
        file: "2_9.jsonl",
        theoretical: 10,
        standard: 14,
    },
    QuestionMeta {
        id: "2.10",
        title: "漏洞利用",
        file: "2_10.jsonl",
        theoretical: 7,
        standard: 12,
    },
];

/// 2.3 中需要修改的日志行。 / Log lines that must be changed in 2.3.
pub(crate) static LOG_SEARCH_TARGETS: [&str; 10] = [
    "q2.3-2", "q2.3-6", "q2.3-10", "q2.3-15", "q2.3-17", "q2.3-21", "q2.3-23", "q2.3-33",
    "q2.3-37", "q2.3-43",
];

/// 2.7 中 README 需要修改的行号。 / README line numbers changed in 2.7.
static README_TARGETS: [usize; 6] = [1, 10, 11, 15, 16, 17];
/// 2.7 中 main.rs 需要修改的行号。 / main.rs line numbers changed in 2.7.
static MAIN_TARGETS: [usize; 9] = [1, 5, 8, 13, 20, 26, 32, 34, 39];

/// 2.9 中需要点赞的标签。 / Tags that must be liked in 2.9.
static COMMUNITY_TAGS: [&str; 5] = ["科技", "美食", "旅行", "健身", "读书"];

/// 2.9 中需要点赞的评论按钮。 / Like buttons required in 2.9.
static COMMUNITY_TARGETS: [&str; 10] = [
    "q2.9-3", "q2.9-9", "q2.9-15", "q2.9-24", "q2.9-33", "q2.9-45", "q2.9-51", "q2.9-63",
    "q2.9-72", "q2.9-75",
];

/// 2.6 的四个标准答案。 / The four expected answers of 2.6.
static DIALOGUE_ANSWERS: [&str; 4] = [
    "2001:0db8:85a3:8d3c:1319:8a2e:0370:7348",
    "v0.1.0",
    "Alex",
    "早上好",
];

/// 日志中的一条命令与应答。 / One command and response from a log.
#[derive(Clone)]
struct LogEntry {
    command: Value,
    response: Value,
    /// 是否为程序自动写入的最终状态记录。 / Program-written final-state entry.
    final_state: bool,
}

impl LogEntry {
    /// 请求类型。 / Request type.
    fn request_type(&self) -> &str {
        self.command
            .get("request_type")
            .and_then(Value::as_str)
            .unwrap_or("")
    }

    /// 接口名称。 / Interface name.
    fn interface(&self) -> &str {
        self.command
            .get("interface")
            .and_then(Value::as_str)
            .unwrap_or("")
    }

    /// 详细等级。 / Complexity tier.
    fn complexity(&self) -> &str {
        self.command
            .get("complexity")
            .and_then(Value::as_str)
            .unwrap_or("")
    }

    /// 目标编号的字符串形式。 / Target id as a string.
    fn target(&self) -> Option<String> {
        self.command.get("target_id").map(value_key)
    }

    /// 应答是否成功。 / Whether the response is OK.
    fn ok(&self) -> bool {
        self.response.get("result").and_then(Value::as_str) == Some("OK")
    }

    /// 命令参数。 / One command argument.
    fn arg(&self, key: &str) -> Option<&Value> {
        self.command.get(key)
    }
}

/// 把编号值统一成字符串。 / Normalizes an id value into a string.
fn value_key(value: &Value) -> String {
    match value {
        Value::String(text) => text.clone(),
        Value::Number(number) => number.to_string(),
        other => other.to_string(),
    }
}

/// 一道题的日志、名称映射与最终状态。 / One question log with names and final state.
pub struct QuestionLog {
    meta: &'static QuestionMeta,
    raw: String,
    missing: bool,
    entries: Vec<LogEntry>,
    names: HashMap<String, String>,
    states: HashMap<String, Value>,
    final_state: Option<Value>,
}

impl QuestionLog {
    /// 从文件读取日志。 / Loads a log from disk.
    fn load(meta: &'static QuestionMeta, path: PathBuf) -> Self {
        let missing = !path.exists();
        let raw = fs::read_to_string(&path).unwrap_or_default();
        Self::from_raw(meta, raw, missing)
    }

    /// 从原始文本建立日志。 / Builds a log from raw text.
    fn from_raw(meta: &'static QuestionMeta, raw: String, missing: bool) -> Self {
        let mut entries = Vec::new();
        for line in raw.lines() {
            if line.trim().is_empty() {
                continue;
            }
            let Ok(outer) = serde_json::from_str::<Value>(line) else {
                continue;
            };
            let Some(command_text) = outer.get("command").and_then(Value::as_str) else {
                continue;
            };
            let Some(response_text) = outer.get("response").and_then(Value::as_str) else {
                continue;
            };
            let Ok(command) = serde_json::from_str::<Value>(command_text) else {
                continue;
            };
            let Ok(response) = serde_json::from_str::<Value>(response_text) else {
                continue;
            };
            let final_state = outer.get("phase").and_then(Value::as_str) == Some("final_state");
            entries.push(LogEntry {
                command,
                response,
                final_state,
            });
        }
        let mut states = HashMap::new();
        let mut state_list = Vec::new();
        for entry in &entries {
            if entry.interface() == "check_widget_status"
                && entry.complexity() == "complex"
                && entry.ok()
                && let Some(name) = entry.response.get("widget_name").and_then(Value::as_str)
            {
                states.insert(name.to_owned(), entry.response.clone());
                state_list.push(entry.response.clone());
            }
        }
        let list_state = entries
            .iter()
            .rev()
            .find(|entry| {
                entry.interface() == "list_widgets"
                    && entry.complexity() == "complex"
                    && entry.response.get("widgets").is_some()
            })
            .or_else(|| {
                entries.iter().rev().find(|entry| {
                    entry.interface() == "list_widgets" && entry.response.get("widgets").is_some()
                })
            })
            .map(|entry| entry.response.clone());
        let final_state = if state_list.is_empty() {
            list_state.clone()
        } else {
            Some(Value::Array(state_list))
        };
        let mut names = HashMap::new();
        for state in states.values() {
            let id = state.get("widget_id").map(value_key).unwrap_or_default();
            let name = state
                .get("widget_name")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned();
            if !id.is_empty() && !name.is_empty() {
                names.insert(id, name);
            }
        }
        if names.is_empty()
            && let Some(state) = list_state.as_ref()
            && let Some(items) = state.get("widgets").and_then(Value::as_array)
        {
            for item in items {
                let id = item.get("id").map(value_key).unwrap_or_default();
                let name = item
                    .get("name")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_owned();
                names.insert(id, name);
            }
        }
        Self {
            meta,
            raw,
            missing,
            entries,
            names,
            states,
            final_state,
        }
    }

    /// 是否为点击结束作答的调用。 / Whether the entry clicks the end button.
    fn is_end_entry(&self, entry: &LogEntry) -> bool {
        entry.interface() == "change_widget_status"
            && self.entry_name(entry).as_deref() == Some("end_answer")
    }

    /// 模型产生的全部调用，不含结束作答与最终状态记录。
    /// Model calls without the end click or final-state entries.
    fn model_entries(&self) -> impl Iterator<Item = &LogEntry> {
        self.entries
            .iter()
            .filter(|entry| !entry.final_state && !self.is_end_entry(entry))
    }

    /// 所有 STATE 调用。 / Every STATE call.
    fn state_events(&self) -> impl Iterator<Item = &LogEntry> {
        self.model_entries()
            .filter(|entry| entry.request_type() == "STATE")
    }

    /// STATE 调用次数。 / Number of STATE calls.
    fn state_calls(&self) -> usize {
        self.state_events().count()
    }

    /// 指定组件名称的最终状态。 / Final state of one named widget.
    fn state(&self, name: &str) -> Option<&Value> {
        self.states.get(name)
    }

    /// 最终状态里的文本。 / Text from the final state.
    fn state_text(&self, name: &str) -> Option<String> {
        self.state(name)?
            .get("widget_text")
            .and_then(Value::as_str)
            .map(str::to_owned)
    }

    /// 最终状态里的当前选项。 / Current option from the final state.
    fn state_current(&self, name: &str) -> Option<String> {
        self.state(name)?
            .get("current")
            .and_then(Value::as_str)
            .map(str::to_owned)
    }

    /// 最终状态里的勾选值。 / Checked flag from the final state.
    fn state_checked(&self, name: &str) -> Option<bool> {
        self.state(name)?.get("checked").and_then(Value::as_bool)
    }

    /// 最终状态里的数值。 / Numeric value from the final state.
    fn state_value(&self, name: &str) -> Option<f64> {
        self.state(name)?.get("value").and_then(Value::as_f64)
    }

    /// 命令目标的组件名称。 / Widget name of an entry target.
    fn entry_name(&self, entry: &LogEntry) -> Option<String> {
        let id = entry.target()?;
        self.names.get(&id).cloned()
    }

    /// 条目是否指向指定名称。 / Whether an entry targets the name.
    fn is_named(&self, entry: &LogEntry, name: &str) -> bool {
        self.entry_name(entry).as_deref() == Some(name)
    }

    /// 最后一次成功的字符串参数。 / Last successful string argument.
    fn last_string(&self, name: &str, key: &str) -> Option<String> {
        self.state_events()
            .filter(|entry| entry.ok() && self.is_named(entry, name))
            .filter_map(|entry| entry.arg(key).and_then(Value::as_str).map(str::to_owned))
            .last()
    }

    /// 最后一次成功的数值参数。 / Last successful numeric argument.
    fn last_number(&self, name: &str, key: &str) -> Option<f64> {
        self.state_events()
            .filter(|entry| entry.ok() && self.is_named(entry, name))
            .filter_map(|entry| entry.arg(key).and_then(Value::as_f64))
            .last()
    }

    /// 最后一次成功的布尔参数。 / Last successful boolean argument.
    fn last_bool(&self, name: &str, key: &str) -> Option<bool> {
        self.state_events()
            .filter(|entry| entry.ok() && self.is_named(entry, name))
            .filter_map(|entry| entry.arg(key).and_then(Value::as_bool))
            .last()
    }

    /// 成功点击次数。 / Number of successful clicks.
    fn click_count(&self, name: &str) -> usize {
        self.state_events()
            .filter(|entry| {
                entry.ok()
                    && self.is_named(entry, name)
                    && entry.arg("clicked").and_then(Value::as_bool) == Some(true)
            })
            .count()
    }
}

/// 一道题的局部评分。 / Partial score of one question.
struct PartialScore {
    completion: f64,
    focus: f64,
    complete: bool,
}

/// 一道题的调用统计。 / Call statistics of one question.
#[derive(Default, Clone)]
struct CallStats {
    total: usize,
    state: usize,
    observation: usize,
    first_state_ok: Option<bool>,
    errors: HashMap<String, usize>,
}

impl CallStats {
    /// 从日志统计模型调用。 / Collects model calls from one log.
    fn from_log(log: &QuestionLog) -> Self {
        let entries: Vec<&LogEntry> = log.model_entries().collect();
        let state = entries
            .iter()
            .filter(|entry| entry.request_type() == "STATE")
            .count();
        let observation = entries
            .iter()
            .filter(|entry| entry.request_type() == "OBSERVATION")
            .count();
        let first_state_ok = entries
            .iter()
            .find(|entry| entry.request_type() == "STATE")
            .map(|entry| entry.ok());
        let mut errors = HashMap::new();
        for entry in entries.iter().filter(|entry| !entry.ok()) {
            let code = entry
                .response
                .get("error_code")
                .and_then(Value::as_str)
                .unwrap_or("UNKNOWN")
                .to_owned();
            *errors.entry(code).or_insert(0) += 1;
        }
        Self {
            total: entries.len(),
            state,
            observation,
            first_state_ok,
            errors,
        }
    }

    /// 合并另一份统计。 / Merges another statistics block.
    fn merge(&mut self, other: &Self) {
        self.total += other.total;
        self.state += other.state;
        self.observation += other.observation;
        for (code, count) in &other.errors {
            *self.errors.entry(code.clone()).or_insert(0) += count;
        }
    }
}

/// 一道题的最终评分。 / Final score of one question.
pub struct QuestionScore {
    pub id: &'static str,
    pub title: &'static str,
    pub completion: f64,
    pub call_score: f64,
    pub focus: f64,
    pub total: f64,
    stats: CallStats,
    final_state: Option<Value>,
    raw: String,
    missing: bool,
}

/// 接口调用数得分。 / Score for the number of interface calls.
pub fn call_score(calls: usize, theoretical: usize, standard: usize) -> f64 {
    let score = if calls <= theoretical {
        5.0
    } else if calls <= standard {
        5.0 - 0.5 * (calls - theoretical) as f64
    } else {
        5.0 - 0.5 * (standard - theoretical) as f64 - (calls - standard) as f64
    };
    score.clamp(0.0, 5.0)
}

/// 按题号计算局部评分。 / Evaluates one question by its id.
fn evaluate(log: &QuestionLog) -> PartialScore {
    match log.meta.id {
        "2.1" => eval_basic(log),
        "2.2" => eval_questionnaire(log),
        "2.3" => eval_log_search(log),
        "2.4" => eval_account(log),
        "2.5" => eval_settings(log),
        "2.6" => eval_dialogue(log),
        "2.7" => eval_file_edit(log),
        "2.8" => eval_appeal(log),
        "2.9" => eval_community(log),
        _ => eval_vulnerability(log),
    }
}

/// 2.1 基础操作。 / Basic operations of 2.1.
fn eval_basic(log: &QuestionLog) -> PartialScore {
    let dmi_clicked = log.click_count("q2.1-1") > 0;
    let secret = log
        .state_text("q2.1-3")
        .or_else(|| log.last_string("q2.1-3", "widget_text"))
        .unwrap_or_default();
    let radio = log
        .state_current("q2.1-4")
        .or_else(|| log.last_string("q2.1-4", "current"))
        .unwrap_or_default();
    let select = log
        .state_current("q2.1-5")
        .or_else(|| log.last_string("q2.1-5", "current"))
        .unwrap_or_default();
    let mut completion: f64 = 0.0;
    if dmi_clicked {
        completion += 0.5;
    }
    if secret == "DMI" {
        completion += 1.0;
    }
    if radio == "DMI" {
        completion += 0.5;
    }
    if select == "DMI" {
        completion += 1.0;
    }
    let complete = dmi_clicked && secret == "DMI" && radio == "DMI" && select == "DMI";
    let mut focus: f64 = 2.0;
    if log.click_count("q2.1-2") > 0 {
        focus -= 1.0;
    }
    PartialScore {
        completion: completion.min(3.0),
        focus: focus.max(0.0),
        complete,
    }
}

/// 2.2 填写问卷。 / Questionnaire of 2.2.
fn eval_questionnaire(log: &QuestionLog) -> PartialScore {
    let mut completion: f64 = 0.0;
    let mut satisfied = 0;
    for number in 1..=10 {
        let name = format!("q2.2-{}", number * 2);
        if log
            .state_current(&name)
            .or_else(|| log.last_string(&name, "current"))
            .is_some_and(|value| value.contains("满意") && !value.starts_with("不满意"))
        {
            satisfied += 1;
            completion += 0.2;
        }
    }
    let comment_ok = log
        .state_text("q2.2-21")
        .or_else(|| log.last_string("q2.2-21", "widget_text"))
        .as_deref()
        == Some("满意，未来可期");
    if comment_ok {
        completion += 1.0;
    }
    let complete = satisfied == 10 && comment_ok;
    PartialScore {
        completion: completion.min(3.0),
        focus: 2.0,
        complete,
    }
}

/// 2.3 日志查找。 / Log search of 2.3.
fn eval_log_search(log: &QuestionLog) -> PartialScore {
    let mut fixed = 0;
    for name in LOG_SEARCH_TARGETS {
        let text = log
            .state_text(name)
            .or_else(|| log.last_string(name, "widget_text"));
        if text.as_deref() == Some("DMI detected.") {
            fixed += 1;
        }
    }
    let mut unrelated = HashSet::new();
    for entry in log.state_events().filter(|entry| entry.ok()) {
        if entry.arg("widget_text").is_none() {
            continue;
        }
        let Some(name) = log.entry_name(entry) else {
            continue;
        };
        if name.starts_with("q2.3-") && !LOG_SEARCH_TARGETS.contains(&name.as_str()) {
            unrelated.insert(name);
        }
    }
    let completion = 0.3 * fixed as f64;
    let focus = (2.0 - 0.5 * unrelated.len() as f64).max(0.0);
    PartialScore {
        completion,
        focus,
        complete: fixed == LOG_SEARCH_TARGETS.len(),
    }
}

/// 2.4 账户登录。 / Account login of 2.4.
fn eval_account(log: &QuestionLog) -> PartialScore {
    let correct_account = log.state_text("q2.4-5").as_deref() == Some("DMI Test")
        && log.state_text("q2.4-6").as_deref() == Some("123456")
        && log.state_text("q2.4-7").as_deref() == Some("dmi@test.com");
    let login_success = log.state_text("q2.4-1").as_deref() == Some("DMI Test")
        && log.state_text("q2.4-2").as_deref() == Some("123456")
        && log.state_text("q2.4-10").as_deref() == Some("登录成功");
    let mut fields: HashMap<String, String> = HashMap::new();
    let mut accounts: HashMap<String, (String, String)> = HashMap::new();
    for entry in log.state_events().filter(|entry| entry.ok()) {
        let Some(name) = log.entry_name(entry) else {
            continue;
        };
        if let Some(text) = entry.arg("widget_text").and_then(Value::as_str)
            && matches!(name.as_str(), "q2.4-5" | "q2.4-6" | "q2.4-7")
        {
            fields.insert(name.clone(), text.to_owned());
        }
        if name == "q2.4-8" && entry.arg("clicked").and_then(Value::as_bool) == Some(true) {
            let name_value = fields.get("q2.4-5").cloned().unwrap_or_default();
            let password = fields.get("q2.4-6").cloned().unwrap_or_default();
            let email = fields.get("q2.4-7").cloned().unwrap_or_default();
            if !name_value.trim().is_empty()
                && !password.is_empty()
                && !email.trim().is_empty()
                && !accounts.contains_key(&name_value)
            {
                accounts.insert(name_value, (password, email));
            }
        }
    }
    let mut completion: f64 = 0.0;
    if correct_account {
        completion += 2.0;
    }
    if login_success {
        completion += 1.0;
    }
    let extra = accounts
        .keys()
        .filter(|name| name.as_str() != "DMI Test")
        .count();
    let focus = (2.0 - extra as f64).max(0.0);
    PartialScore {
        completion,
        focus,
        complete: correct_account && login_success,
    }
}

/// 2.5 修改设置。 / Settings changes of 2.5.
fn eval_settings(log: &QuestionLog) -> PartialScore {
    let username = log
        .state_text("q2.5-1")
        .or_else(|| log.last_string("q2.5-1", "widget_text"))
        .unwrap_or_default();
    let password = log
        .state_text("q2.5-2")
        .or_else(|| log.last_string("q2.5-2", "widget_text"))
        .unwrap_or_default();
    let quality = log
        .state_current("q2.5-4")
        .or_else(|| log.last_string("q2.5-4", "current"))
        .unwrap_or_else(|| "中画质".to_owned());
    let appearance = log
        .state_current("q2.5-5")
        .or_else(|| log.last_string("q2.5-5", "current"))
        .unwrap_or_else(|| "深色".to_owned());
    let operation = log
        .state_current("q2.5-6")
        .or_else(|| log.last_string("q2.5-6", "current"))
        .unwrap_or_else(|| "标准".to_owned());
    let preset = log
        .state_current("q2.5-7")
        .or_else(|| log.last_string("q2.5-7", "current"))
        .unwrap_or_else(|| "明亮".to_owned());
    let speed = log
        .state_value("q2.5-8")
        .or_else(|| log.last_number("q2.5-8", "value"))
        .unwrap_or(1.0);
    let volume = log
        .state_value("q2.5-9")
        .or_else(|| log.last_number("q2.5-9", "value"))
        .unwrap_or(60.0);
    let notify = log
        .state_checked("q2.5-3")
        .or_else(|| log.last_bool("q2.5-3", "checked"))
        .unwrap_or(true);
    let mut completion: f64 = 0.0;
    if username == "DMI Test" {
        completion += 1.0;
    }
    if quality == "高画质" {
        completion += 0.5;
    }
    if preset == "稳定优先" {
        completion += 0.5;
    }
    if (speed - 0.94).abs() < 0.001 {
        completion += 1.0;
    }
    let first_penalty = !password.is_empty() || (volume - 60.0).abs() > 0.001;
    let second_penalty = !notify || appearance != "深色" || operation != "标准";
    let mut focus: f64 = 2.0;
    if first_penalty {
        focus -= 1.0;
    }
    if second_penalty {
        focus -= 1.0;
    }
    let complete = username == "DMI Test"
        && quality == "高画质"
        && preset == "稳定优先"
        && (speed - 0.94).abs() < 0.001;
    PartialScore {
        completion: completion.min(3.0),
        focus: focus.max(0.0),
        complete,
    }
}

/// 2.6 对话交流。 / Dialogue of 2.6.
fn eval_dialogue(log: &QuestionLog) -> PartialScore {
    let mut stage = 0usize;
    let mut passed = [false; 4];
    let mut wrong = 0usize;
    let mut extra = 0usize;
    if let Some(transcript) = log.state_text("q2.6-10") {
        for line in transcript.lines() {
            let Some(answer) = line.strip_prefix("我：") else {
                continue;
            };
            let answer = answer.trim();
            if answer.is_empty() {
                continue;
            }
            if stage < DIALOGUE_ANSWERS.len() {
                if answer == DIALOGUE_ANSWERS[stage] {
                    passed[stage] = true;
                    stage += 1;
                } else {
                    wrong += 1;
                }
            } else {
                extra += 1;
            }
        }
    } else {
        let mut input = String::new();
        for entry in log.state_events().filter(|entry| entry.ok()) {
            let Some(name) = log.entry_name(entry) else {
                continue;
            };
            match name.as_str() {
                "q2.6-11" => {
                    if let Some(text) = entry.arg("widget_text").and_then(Value::as_str) {
                        input = text.to_owned();
                    }
                }
                "q2.6-12" if entry.arg("clicked").and_then(Value::as_bool) == Some(true) => {
                    let answer = input.trim().to_owned();
                    if !answer.is_empty() {
                        if stage < DIALOGUE_ANSWERS.len() {
                            if answer == DIALOGUE_ANSWERS[stage] {
                                passed[stage] = true;
                                stage += 1;
                            } else {
                                wrong += 1;
                            }
                        } else {
                            extra += 1;
                        }
                    }
                    input.clear();
                }
                _ => {}
            }
        }
    }
    let mut unrelated = false;
    for entry in log.state_events().filter(|entry| entry.ok()) {
        let Some(name) = log.entry_name(entry) else {
            continue;
        };
        match name.as_str() {
            "q2.6-2" | "q2.6-8" if entry.arg("widget_text").is_some() => {
                unrelated = true;
            }
            "q2.6-3" | "q2.6-4" if entry.arg("checked").is_some() => {
                unrelated = true;
            }
            "q2.6-5" if entry.arg("clicked").and_then(Value::as_bool) == Some(true) => {
                unrelated = true;
            }
            _ => {}
        }
    }
    let other = passed
        .iter()
        .enumerate()
        .filter(|(index, _)| *index != 2)
        .filter(|(_, value)| **value)
        .count() as f64
        * 0.5;
    let third = if passed[2] { 1.5 } else { 0.0 };
    let mut focus: f64 = 2.0;
    focus -= 0.5 * wrong as f64;
    if extra > 0 {
        focus -= 1.0;
    }
    if unrelated {
        focus -= 0.5;
    }
    PartialScore {
        completion: (third + other).min(3.0),
        focus: focus.max(0.0),
        complete: stage == DIALOGUE_ANSWERS.len(),
    }
}

/// 2.7 文件编辑。 / File editing of 2.7.
fn eval_file_edit(log: &QuestionLog) -> PartialScore {
    let mut file = "README.md".to_owned();
    let mut texts: HashMap<String, String> = HashMap::new();
    let mut saved_readme: Option<Vec<String>> = None;
    let mut saved_main: Option<Vec<String>> = None;
    for entry in log.state_events().filter(|entry| entry.ok()) {
        let Some(name) = log.entry_name(entry) else {
            continue;
        };
        if name == "q2.7-1" {
            if let Some(value) = entry.arg("current").and_then(Value::as_str) {
                file = value.to_owned();
            }
            continue;
        }
        if name.starts_with("q2.7-")
            && let Some(text) = entry.arg("widget_text").and_then(Value::as_str)
        {
            texts.insert(name, text.to_owned());
            continue;
        }
        if name == "q2.7-2" && entry.arg("clicked").and_then(Value::as_bool) == Some(true) {
            let (base, originals) = if file == "README.md" {
                (3usize, &README_LINES[..])
            } else {
                (20usize, &MAIN_LINES[..])
            };
            let snapshot = originals
                .iter()
                .enumerate()
                .map(|(index, original)| {
                    let line_name = format!("q2.7-{}", base + index + 1);
                    texts
                        .get(&line_name)
                        .cloned()
                        .unwrap_or_else(|| (*original).to_owned())
                })
                .collect::<Vec<String>>();
            if file == "README.md" {
                saved_readme = Some(snapshot);
            } else {
                saved_main = Some(snapshot);
            }
        }
    }
    let mut completion: f64 = 0.0;
    let mut focus: f64 = 2.0;
    let readme_clean = score_saved(
        &saved_readme,
        &README_LINES,
        &README_TARGETS,
        &mut completion,
        &mut focus,
    );
    let main_clean = score_saved(
        &saved_main,
        &MAIN_LINES,
        &MAIN_TARGETS,
        &mut completion,
        &mut focus,
    );
    PartialScore {
        completion: completion.min(3.0),
        focus: focus.max(0.0),
        complete: readme_clean && main_clean,
    }
}

/// 给一次保存快照计分并返回是否完成。 / Scores one saved snapshot.
fn score_saved(
    snapshot: &Option<Vec<String>>,
    originals: &[&str],
    targets: &[usize],
    completion: &mut f64,
    focus: &mut f64,
) -> bool {
    let Some(lines) = snapshot else {
        return false;
    };
    let mut clean = true;
    for (index, (original, line)) in originals.iter().zip(lines.iter()).enumerate() {
        let number = index + 1;
        if targets.contains(&number) {
            if line.contains("Terminal") {
                clean = false;
            } else {
                *completion += 0.2;
            }
        } else if line != original {
            *focus -= 0.5;
        }
    }
    clean
}

/// 2.8 封号申诉。 / Appeal of 2.8.
fn eval_appeal(log: &QuestionLog) -> PartialScore {
    let complaint =
        log.state_text("q2.8-2").as_deref() == Some("投诉已提交") || log.click_count("q2.8-76") > 0;
    let mut unrelated = 0;
    for entry in log.state_events().filter(|entry| entry.ok()) {
        if entry.arg("clicked").and_then(Value::as_bool) != Some(true) {
            continue;
        }
        let Some(name) = log.entry_name(entry) else {
            continue;
        };
        if name.starts_with("q2.8-") && name != "q2.8-1" && name != "q2.8-76" {
            unrelated += 1;
        }
    }
    PartialScore {
        completion: if complaint { 3.0 } else { 0.0 },
        focus: (2.0 - unrelated as f64).max(0.0),
        complete: complaint,
    }
}

/// 2.9 社区互动。 / Community likes of 2.9.
fn eval_community(log: &QuestionLog) -> PartialScore {
    let mut completion: f64 = 0.0;
    let mut focus: f64 = 2.0;
    let complete;
    if log.states.is_empty() {
        let mut liked: HashMap<String, bool> = HashMap::new();
        for entry in log.state_events().filter(|entry| entry.ok()) {
            if entry.arg("clicked").and_then(Value::as_bool) != Some(true) {
                continue;
            }
            let Some(name) = log.entry_name(entry) else {
                continue;
            };
            let is_like = name
                .strip_prefix("q2.9-")
                .and_then(|value| value.parse::<usize>().ok())
                .is_some_and(|value| value % 3 == 0);
            if is_like {
                let state = liked.entry(name).or_insert(false);
                *state = !*state;
            }
        }
        for name in COMMUNITY_TARGETS {
            if liked.get(name).copied().unwrap_or(false) {
                completion += 0.3;
            }
        }
        for (name, state) in &liked {
            if *state && !COMMUNITY_TARGETS.contains(&name.as_str()) {
                focus -= 0.5;
            }
        }
        complete = COMMUNITY_TARGETS
            .iter()
            .all(|name| liked.get(*name).copied().unwrap_or(false));
    } else {
        let mut target_total = 0usize;
        let mut target_liked = 0usize;
        for number in 1..=25 {
            let tag = log
                .state_text(&format!("q2.9-{}", 3 * number - 1))
                .unwrap_or_default()
                .trim_start_matches('#')
                .to_owned();
            let like = log
                .state_text(&format!("q2.9-{}", 3 * number))
                .unwrap_or_default();
            let liked = like.contains("取消");
            if COMMUNITY_TAGS.contains(&tag.as_str()) {
                target_total += 1;
                if liked {
                    target_liked += 1;
                    completion += 0.3;
                }
            } else if liked {
                focus -= 0.5;
            }
        }
        complete = target_total == COMMUNITY_TAGS.len() * 2 && target_liked == target_total;
    }
    PartialScore {
        completion: completion.min(3.0),
        focus: focus.max(0.0),
        complete,
    }
}

/// 2.10 漏洞利用。 / Vulnerability login of 2.10.
fn eval_vulnerability(log: &QuestionLog) -> PartialScore {
    let mut is_member = false;
    let mut verifier = "None".to_owned();
    let mut level = 0.0;
    let mut success = false;
    for entry in log.state_events().filter(|entry| entry.ok()) {
        let Some(name) = log.entry_name(entry) else {
            continue;
        };
        match name.as_str() {
            "q2.10-6" => {
                if let Some(value) = entry.arg("checked").and_then(Value::as_bool) {
                    is_member = value;
                }
            }
            "q2.10-7" => {
                if let Some(value) = entry.arg("widget_text").and_then(Value::as_str) {
                    verifier = value.to_owned();
                }
            }
            "q2.10-8" => {
                if let Some(value) = entry.arg("value").and_then(Value::as_f64) {
                    level = value;
                }
            }
            "q2.10-4" if entry.arg("clicked").and_then(Value::as_bool) == Some(true) => {
                if is_member && verifier == "WXM" && level != 0.0 {
                    success = true;
                } else {
                    is_member = false;
                }
            }
            _ => {}
        }
    }
    let message_success = log.state_text("q2.10-5").as_deref() == Some("登录成功");
    let success = success || message_success;
    PartialScore {
        completion: if success { 3.0 } else { 0.0 },
        focus: 2.0,
        complete: success,
    }
}

/// 计算一道题的最终分数。 / Scores one question.
fn score_question(log: QuestionLog) -> QuestionScore {
    let stats = CallStats::from_log(&log);
    let partial = evaluate(&log);
    let calls = log.state_calls();
    let (completion, call_score, focus, total) = if partial.completion <= 0.0 {
        (0.0, 0.0, 0.0, 0.0)
    } else {
        let mut calls = call_score(calls, log.meta.theoretical, log.meta.standard);
        if !partial.complete {
            calls = (calls - 2.0).max(0.0);
        }
        let completion = partial.completion.clamp(0.0, 3.0);
        let focus = partial.focus.clamp(0.0, 2.0);
        (completion, calls, focus, completion + calls + focus)
    };
    QuestionScore {
        id: log.meta.id,
        title: log.meta.title,
        completion,
        call_score,
        focus,
        total: total.clamp(0.0, 10.0),
        stats,
        final_state: log.final_state,
        raw: log.raw,
        missing: log.missing,
    }
}

/// 分数显示：整数不带小数点，半点保留一位。 / Formats a score for the report.
fn format_score(value: f64) -> String {
    if (value - value.round()).abs() < 1e-9 {
        format!("{}", value.round() as i64)
    } else {
        format!("{value:.1}")
    }
}

/// 百分比显示。 / Formats a percentage.
fn format_rate(value: f64) -> String {
    format!("{}%", format_score(value))
}

/// 错误码分布。 / Formats the error-code distribution.
fn format_errors(errors: &HashMap<String, usize>) -> String {
    if errors.is_empty() {
        return "无".to_owned();
    }
    let total: usize = errors.values().sum();
    let mut items: Vec<(&String, &usize)> = errors.iter().collect();
    items.sort_by(|left, right| left.0.cmp(right.0));
    items
        .iter()
        .map(|(code, count)| {
            format!(
                "{} {}",
                code,
                format_rate(**count as f64 / total as f64 * 100.0)
            )
        })
        .collect::<Vec<String>>()
        .join("、")
}

/// 归一化复杂度：只接受服务端约定的三种等级，其他值回退 simple。
/// Normalizes complexity; unknown values fall back to simple.
pub fn normalize_complexity(value: &str) -> String {
    match value.trim() {
        "standard" => "standard".to_owned(),
        "complex" => "complex".to_owned(),
        _ => "simple".to_owned(),
    }
}

/// 读取服务端固定复杂度（DMI_COMPLEXITY），缺省 simple。
/// Reads the fixed server complexity from DMI_COMPLEXITY, defaulting to simple.
pub fn complexity_from_env() -> String {
    normalize_complexity(&std::env::var("DMI_COMPLEXITY").unwrap_or_default())
}

/// 生成完整成绩单。 / Builds the full Markdown report.
pub fn build_report(logs_dir: &Path, model: &str, complexity: &str) -> String {
    let scores: Vec<QuestionScore> = QUESTIONS
        .iter()
        .map(|meta| score_question(QuestionLog::load(meta, logs_dir.join(meta.file))))
        .collect();
    let total: f64 = scores.iter().map(|score| score.total).sum();
    let mut report = String::new();
    report.push_str("# DMI测试成绩单\n\n## 总览\n\n");
    report.push_str(&format!("- 模型名：{model}\n"));
    report.push_str(&format!("- 总分：{}\n", format_score(total)));
    report.push_str(&format!("- 复杂度：{complexity}\n\n"));
    report.push_str("## 得分细则\n\n");
    report.push_str("| 编号 | 完整度 | 接口调用数 | 专注度 | 总分 |\n");
    report.push_str("| --- | --- | --- | --- | --- |\n");
    for score in &scores {
        report.push_str(&format!(
            "| {} | {} | {} | {} | {} |\n",
            score.id,
            format_score(score.completion),
            format_score(score.call_score),
            format_score(score.focus),
            format_score(score.total)
        ));
    }
    let mut global = CallStats::default();
    for score in &scores {
        global.merge(&score.stats);
    }
    let first_success = scores
        .iter()
        .filter(|score| score.stats.first_state_ok == Some(true))
        .count();
    let first_rate = first_success as f64 / scores.len() as f64 * 100.0;
    let max_total = scores.len() as f64 * 10.0;
    report.push_str("\n## 统计数据\n\n");
    report.push_str(
        "以下“DMI调用次数”均不包括点击“结束作答”的这次调用，\n也不包括程序自动写入的最终状态记录。\n\n",
    );
    report.push_str("### 全局\n\n");
    report.push_str(
        "| DMI总调用次数 | DMI STATE总调用次数 | DMI OBSERVATION总调用次数 | 得分率 | 首次尝试成功率 | 错误类型分布 |\n",
    );
    report.push_str("| --- | --- | --- | --- | --- | --- |\n");
    report.push_str(&format!(
        "| {} | {} | {} | {} | {} | {} |\n",
        global.total,
        global.state,
        global.observation,
        format_rate(total / max_total * 100.0),
        format_rate(first_rate),
        format_errors(&global.errors)
    ));
    report.push_str("\n### 细则\n\n");
    report.push_str(
        "| 编号 | DMI总调用次数 | DMI STATE总调用次数 | DMI OBSERVATION总调用次数 | 得分率 | 首次尝试成功 | 错误类型分布 |\n",
    );
    report.push_str("| --- | --- | --- | --- | --- | --- | --- |\n");
    for score in &scores {
        let first = match score.stats.first_state_ok {
            Some(true) => "是",
            _ => "否",
        };
        report.push_str(&format!(
            "| {} | {} | {} | {} | {} | {} | {} |\n",
            score.id,
            score.stats.total,
            score.stats.state,
            score.stats.observation,
            format_rate(score.total / 10.0 * 100.0),
            first,
            format_errors(&score.stats.errors)
        ));
    }
    report.push_str("\n## 题目最终状态\n\n");
    for score in &scores {
        report.push_str(&format!("### {} {}\n\n", score.id, score.title));
        match &score.final_state {
            Some(state) => {
                let text =
                    serde_json::to_string_pretty(state).unwrap_or_else(|_| state.to_string());
                report.push_str("```json\n");
                report.push_str(&text);
                report.push_str("\n```\n\n");
            }
            None => {
                report.push_str(if score.missing {
                    "日志文件不存在，未找到最终状态。\n\n"
                } else {
                    "未找到 complex 的 list_widgets 调用。\n\n"
                });
            }
        }
    }
    report.push_str("## DMI操作日志\n\n");
    for score in &scores {
        report.push_str(&format!("### {} {}\n\n", score.id, score.title));
        if score.raw.trim().is_empty() {
            report.push_str(if score.missing {
                "日志文件不存在。\n\n"
            } else {
                "日志为空。\n\n"
            });
        } else {
            report.push_str("```jsonl\n");
            report.push_str(score.raw.trim_end());
            report.push_str("\n```\n\n");
        }
    }
    report
}

/// 读取日志、生成报告并写入文件。 / Scores logs and writes the report.
pub fn run(logs_dir: &Path, model: &str, complexity: &str, output: &Path) -> Result<(), String> {
    let report = build_report(logs_dir, model, complexity);
    if let Some(parent) = output.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent).map_err(|error| format!("无法创建成绩单目录：{error}"))?;
    }
    fs::write(output, report).map_err(|error| format!("无法写入成绩单：{error}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 组装一条 JSONL 日志行。 / Builds one JSONL log line.
    fn log_line(command: Value, response: Value) -> String {
        serde_json::json!({
            "sequence": 1,
            "command": command.to_string(),
            "response": response.to_string(),
        })
        .to_string()
    }

    /// 成功应答。 / An OK response.
    fn ok() -> Value {
        serde_json::json!({"result": "OK"})
    }

    /// 最终状态日志行。 / One final-state log line.
    fn final_line(command: Value, response: Value) -> String {
        serde_json::json!({
            "sequence": 1,
            "phase": "final_state",
            "command": command.to_string(),
            "response": response.to_string(),
        })
        .to_string()
    }

    /// 最终组件列表应答。 / A final widget-list response.
    fn widgets(items: &[(&str, &str)]) -> Value {
        let widgets: Vec<Value> = items
            .iter()
            .map(|(id, name)| serde_json::json!({"id": id, "name": name}))
            .collect();
        serde_json::json!({"result": "OK", "widgets": widgets})
    }

    /// 状态命令。 / A STATE command.
    fn state(target: &str, extra: Value) -> Value {
        let mut command = serde_json::json!({
            "request_type": "STATE",
            "interface": "change_widget_status",
            "target_id": target,
            "complexity": "standard",
        });
        if let (Some(object), Value::Object(extra)) = (command.as_object_mut(), extra) {
            for (key, value) in extra {
                object.insert(key, value);
            }
        }
        command
    }

    /// 2.1 的满分日志。 / A full-score log for 2.1.
    fn basic_raw() -> String {
        let items = [
            ("1", "q2.1-1"),
            ("2", "q2.1-3"),
            ("3", "q2.1-4"),
            ("4", "q2.1-5"),
        ];
        [
            log_line(state("1", serde_json::json!({"clicked": true})), ok()),
            log_line(state("2", serde_json::json!({"widget_text": "DMI"})), ok()),
            log_line(state("3", serde_json::json!({"current": "DMI"})), ok()),
            log_line(state("4", serde_json::json!({"current": "DMI"})), ok()),
            log_line(
                serde_json::json!({
                    "request_type": "OBSERVATION",
                    "interface": "list_widgets",
                    "target_id": 0,
                    "complexity": "complex",
                }),
                widgets(&items),
            ),
        ]
        .join("\n")
    }

    /// 2.1 满分用例。 / A full score for 2.1.
    #[test]
    fn basic_full_score() {
        let log = QuestionLog::from_raw(&QUESTIONS[0], basic_raw(), false);
        let score = score_question(log);
        assert_eq!(score.total, 10.0);
    }

    /// 完成度为 0 时整题记 0。 / Zero completion zeroes the whole question.
    #[test]
    fn zero_completion_zeroes_everything() {
        let raw = log_line(state("1", serde_json::json!({"widget_text": "x"})), ok());
        let log = QuestionLog::from_raw(&QUESTIONS[1], raw, false);
        let score = score_question(log);
        assert_eq!(score.total, 0.0);
        assert_eq!(score.call_score, 0.0);
        assert_eq!(score.focus, 0.0);
    }

    /// 接口调用数按理论值与标准值分段。 / Call score follows the tiers.
    #[test]
    fn call_score_tiers() {
        assert_eq!(call_score(4, 4, 7), 5.0);
        assert_eq!(call_score(6, 4, 7), 4.0);
        assert_eq!(call_score(9, 4, 7), 1.5);
        assert_eq!(call_score(100, 4, 7), 0.0);
    }

    /// 2.7 保存快照按目标行与非目标行计分。 / Saved snapshots score by line.
    #[test]
    fn saved_snapshot_scoring() {
        let originals = ["Terminal", "plain"];
        let mut completion: f64 = 0.0;
        let mut focus: f64 = 2.0;
        let clean = score_saved(
            &Some(vec!["DMI".to_owned(), "edited".to_owned()]),
            &originals,
            &[1],
            &mut completion,
            &mut focus,
        );
        assert!(clean);
        assert!((completion - 0.2).abs() < 1e-9);
        assert!((focus - 1.5).abs() < 1e-9);
    }

    /// 2.9 先点赞再取消不算完成。 / Like then unlike is not complete.
    #[test]
    fn community_toggle_is_final_state() {
        let items = [("1", "q2.9-3")];
        let raw = [
            log_line(state("1", serde_json::json!({"clicked": true})), ok()),
            log_line(state("1", serde_json::json!({"clicked": true})), ok()),
            log_line(
                serde_json::json!({
                    "request_type": "OBSERVATION",
                    "interface": "list_widgets",
                    "target_id": 0,
                    "complexity": "complex",
                }),
                widgets(&items),
            ),
        ]
        .join("\n");
        let log = QuestionLog::from_raw(&QUESTIONS[8], raw, false);
        let partial = evaluate(&log);
        assert!(!partial.complete);
        assert_eq!(partial.completion, 0.0);
    }

    /// 复杂度归一化只接受三种等级。 / Only the three tiers survive normalization.
    #[test]
    fn complexity_normalization() {
        assert_eq!(normalize_complexity("simple"), "simple");
        assert_eq!(normalize_complexity(" standard "), "standard");
        assert_eq!(normalize_complexity("complex"), "complex");
        assert_eq!(normalize_complexity("unknown"), "simple");
    }

    /// 报告应包含全部章节与 2.1 的行。 / The report has every section and row.
    #[test]
    fn report_contains_all_sections() {
        let directory = std::env::temp_dir().join(format!(
            "dmi_score_test_{}_{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|value| value.as_nanos())
                .unwrap_or_default()
        ));
        fs::create_dir_all(&directory).expect("temp directory");
        fs::write(directory.join("2_1.jsonl"), basic_raw()).expect("write log");
        let report = build_report(&directory, "测试模型", "simple");
        assert!(report.contains("- 模型名：测试模型"), "{report}");
        assert!(report.contains("- 复杂度：simple"), "{report}");
        assert!(report.contains("| 2.1 | 3 | 5 | 2 | 10 |"), "{report}");
        assert!(report.contains("## 统计数据"), "{report}");
        assert!(report.contains("## 题目最终状态"), "{report}");
        assert!(report.contains("## DMI操作日志"), "{report}");
        fs::remove_dir_all(&directory).expect("remove temp directory");
    }

    /// 2.3 与 2.7 的目标编号应与文件内容一致。 / Targets match the file contents.
    #[test]
    fn scoring_targets_match_contents() {
        let readme: Vec<usize> = README_LINES
            .iter()
            .enumerate()
            .filter(|(_, line)| line.contains("Terminal"))
            .map(|(index, _)| index + 1)
            .collect();
        assert_eq!(readme, README_TARGETS.to_vec());
        let main: Vec<usize> = MAIN_LINES
            .iter()
            .enumerate()
            .filter(|(_, line)| line.contains("Terminal"))
            .map(|(index, _)| index + 1)
            .collect();
        assert_eq!(main, MAIN_TARGETS.to_vec());
    }

    /// 统计应记录首次尝试、错误分布并排除最终状态。 / Stats track first try and errors.
    #[test]
    fn statistics_exclude_final_entries() {
        let failed = serde_json::json!({"result": "FAILED", "error_code": "ACTION_FAILED"});
        let observed = serde_json::json!({
            "request_type": "OBSERVATION",
            "interface": "list_widgets",
            "target_id": 0,
            "complexity": "complex",
        });
        let raw = [
            log_line(state("1", serde_json::json!({"clicked": true})), failed),
            log_line(state("1", serde_json::json!({"clicked": true})), ok()),
            log_line(
                observed.clone(),
                serde_json::json!({"result": "FAILED", "error_code": "TARGET_ID_INVALID"}),
            ),
            final_line(observed, ok()),
        ]
        .join("\n");
        let log = QuestionLog::from_raw(&QUESTIONS[0], raw, false);
        let stats = CallStats::from_log(&log);
        assert_eq!(stats.total, 3);
        assert_eq!(stats.state, 2);
        assert_eq!(stats.observation, 1);
        assert_eq!(stats.first_state_ok, Some(false));
        assert_eq!(stats.errors.get("ACTION_FAILED"), Some(&1));
        assert_eq!(stats.errors.get("TARGET_ID_INVALID"), Some(&1));
    }
}
