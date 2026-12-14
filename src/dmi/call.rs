//! 命令的统一接收与转发：解析命令、构造应答、按接口名调用实现。
//! Unified command intake: contract types, parsing, tiered responses, calling.

use crate::dmi::interface;
use crate::dmi::state;
use crate::ui::id::DMIId;
use serde_json::{Map, Value};
use std::sync::mpsc::Sender;

// ============================================================================
// 请求契约 Command contract
// ============================================================================

/// 请求类型：直接设置状态与只读观察两类。
/// The two request kinds: direct state changes and read-only observation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DMIRequestType {
    /// 直接设置组件目标状态。 / Set widget state directly.
    State,
    /// 只读获取组件状态，不改动界面。 / Read state without touching the UI.
    Observation,
}

impl DMIRequestType {
    /// 按大写名称解析请求类型，未知返回 None。
    /// Parse the uppercase request kind; None when unknown.
    fn parse(text: &str) -> Option<Self> {
        match text {
            "STATE" => Some(Self::State),
            "OBSERVATION" => Some(Self::Observation),
            _ => None,
        }
    }
}

/// 返回内容的详细等级，从简单到完整，等级可以比较高低。
/// Detail tiers of responses, ordered from low to high.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum DMIComplexity {
    /// 最简应答。 / Minimal response.
    Simple,
    /// 标准应答：失败附带原因与错误码。 / Standard: failures carry reason and code.
    Standard,
    /// 完整应答：附带全部字段与修复建议。 / Full: every field plus suggestion.
    Complex,
}

impl DMIComplexity {
    /// 按小写名称解析详细等级，未知值返回 None。
    /// Parse the lowercase tier name; None when unknown.
    fn parse(text: &str) -> Option<Self> {
        match text {
            "simple" => Some(Self::Simple),
            "standard" => Some(Self::Standard),
            "complex" => Some(Self::Complex),
            _ => None,
        }
    }
}

/// 一条解析完成的调用命令：四个信封字段加上任意数量的附加参数。
/// A parsed command: the four envelope fields plus any extra arguments.
#[derive(Debug, Clone, PartialEq)]
pub struct DMICommand {
    /// 请求类型。 / Request kind.
    pub request_type: DMIRequestType,
    /// 接口名称。 / Interface name to route to.
    pub interface: String,
    /// 目标组件编号（系统接口为 0 号）。 / Target widget id (zero for system).
    pub target_id: DMIId,
    /// 返回内容的详细等级。 / Requested detail tier.
    pub complexity: DMIComplexity,
    /// 信封字段以外的全部键值对，由各接口自行解释；重名时信封字段优先。
    /// Every non-envelope field; envelope keys win on name collision.
    pub arguments: serde_json::Map<String, serde_json::Value>,
}

// ============================================================================
// 失败描述 Failure records
// ============================================================================

/// 失败描述：错误码 + 完整句失败原因 + 修复建议。
/// Failure record: code, full-sentence reason, and suggestion.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DMIFailure {
    /// 稳定错误码（如 INTERFACE_NOT_FOUND）。 / Stable machine-readable code.
    pub code: &'static str,
    /// 人类可读完整句失败原因。 / Human-readable failure sentence.
    pub reason: &'static str,
    /// complex 档附带的修复建议。 / Suggestion appended at complex tier.
    pub suggestion: &'static str,
}

/// 命令 JSON 非法（含字段缺失与类型不符）。 / Invalid command JSON or fields.
pub const COMMAND_JSON_INVALID: DMIFailure = DMIFailure {
    code: "COMMAND_JSON_INVALID",
    reason: "Command JSON invalid.",
    suggestion: "Send a full JSON object with request_type, interface, target_id, complexity.",
};
/// request_type 不是两类大写值之一。 / Unknown request type value.
pub const REQUEST_TYPE_INVALID: DMIFailure = DMIFailure {
    code: "REQUEST_TYPE_INVALID",
    reason: "Request type unknown.",
    suggestion: "Use STATE or OBSERVATION in uppercase.",
};
/// complexity 字段存在但值非法。 / Complexity field present but invalid.
pub const COMPLEXITY_INVALID: DMIFailure = DMIFailure {
    code: "COMPLEXITY_INVALID",
    reason: "Complexity value invalid.",
    suggestion: "Use simple, standard or complex in lowercase.",
};
/// target_id 无法解析为编号。 / Target id cannot be parsed as an id.
pub const TARGET_ID_INVALID: DMIFailure = DMIFailure {
    code: "TARGET_ID_INVALID",
    reason: "Target id invalid.",
    suggestion: "Use an integer or dotted id such as 0 or 1.2.",
};
/// 接口名没有对应实现。 / No interface matches the requested name.
pub const INTERFACE_NOT_FOUND: DMIFailure = DMIFailure {
    code: "INTERFACE_NOT_FOUND",
    reason: "Interface not found.",
    suggestion: "Use greet, list_widgets, check_widget_status, change_widget_status or switch_widget_visibility.",
};
/// 接口不支持该请求类型。 / Interface does not support this request kind.
pub const REQUEST_TYPE_UNSUPPORTED: DMIFailure = DMIFailure {
    code: "REQUEST_TYPE_UNSUPPORTED",
    reason: "Interface mode unsupported.",
    suggestion: "Call this interface with its supported request type.",
};
/// 系统级接口只接受 0 号目标。 / System interfaces accept only target id zero.
pub const TARGET_ID_MISMATCH: DMIFailure = DMIFailure {
    code: "TARGET_ID_MISMATCH",
    reason: "Target id not accepted.",
    suggestion: "System interfaces take target id 0.",
};
/// 需要跨帧完成的 State 请求只能通过运行时控制台通道使用。
/// A state change that spans frames only runs through the runtime console.
pub const RUNTIME_CHANNEL_REQUIRED: DMIFailure = DMIFailure {
    code: "RUNTIME_CHANNEL_REQUIRED",
    reason: "This request type requires the runtime console channel.",
    suggestion: "Send this command through the runtime console.",
};

// ============================================================================
// 解析 Parsing
// ============================================================================

/// 解析 target_id：数字只表达一级小数（1.25 即单级 25），
/// 两级及以上必须使用点分字符串（"1.2.5"），层数超上限拒绝。
/// Numbers carry one dotted level; deeper paths must be dotted strings.
pub fn parse_target_id(value: &Value) -> Option<DMIId> {
    match value {
        Value::Number(number) => parse_dotted_path(&number.to_string()),
        Value::String(text) => parse_dotted_path(text),
        _ => None,
    }
}

/// 按小数点拆分路径逐级追加，负数与非法段直接拒绝。
/// Split on dots and append each level; reject negatives and bad parts.
fn parse_dotted_path(text: &str) -> Option<DMIId> {
    let mut parts = text.split('.');
    let major = parts.next()?.parse::<u32>().ok()?;
    let mut parsed_id = DMIId::new(major);
    for part in parts {
        let level = part.parse::<u32>().ok()?;
        parsed_id = parsed_id.child(level)?;
    }
    Some(parsed_id)
}

/// JSON 字符串 → 命令；按错误优先级返回首个失败描述。
/// Parse the command JSON; report the first failure by priority.
fn parse_command(raw: &str) -> Result<DMICommand, DMIFailure> {
    let Ok(Value::Object(fields)) = serde_json::from_str::<Value>(raw) else {
        return Err(COMMAND_JSON_INVALID);
    };
    let Some(request_text) = fields.get("request_type").and_then(Value::as_str) else {
        return Err(COMMAND_JSON_INVALID);
    };
    let Some(request_type) = DMIRequestType::parse(request_text) else {
        return Err(REQUEST_TYPE_INVALID);
    };
    let Some(interface_name) = fields.get("interface").and_then(Value::as_str) else {
        return Err(COMMAND_JSON_INVALID);
    };
    let Some(target_value) = fields.get("target_id") else {
        return Err(COMMAND_JSON_INVALID);
    };
    let Some(target_id) = parse_target_id(target_value) else {
        return Err(TARGET_ID_INVALID);
    };
    let Some(complexity_text) = fields.get("complexity").and_then(Value::as_str) else {
        return Err(COMMAND_JSON_INVALID);
    };
    let Some(complexity) = DMIComplexity::parse(complexity_text) else {
        return Err(COMPLEXITY_INVALID);
    };
    let arguments: serde_json::Map<String, serde_json::Value> = fields
        .iter()
        .filter(|(key, _)| {
            !matches!(
                key.as_str(),
                "request_type" | "interface" | "target_id" | "complexity"
            )
        })
        .map(|(key, value)| (key.clone(), value.clone()))
        .collect();
    Ok(DMICommand {
        request_type,
        interface: interface_name.to_owned(),
        target_id,
        complexity,
        arguments,
    })
}

// ============================================================================
// 应答构造 Response builders（集中两函数，禁止散落拼串）
// ============================================================================

/// 失败应答（动态文案版）：描述与建议可携带具体编号等运行时信息。
/// Failure response with dynamic reason and suggestion strings.
pub fn fail_response_dynamic(
    reason: String,
    code: &str,
    suggestion: String,
    complexity: DMIComplexity,
) -> String {
    let mut object = Map::new();
    object.insert("result".to_owned(), Value::String("FAILED".to_owned()));
    // 错误码从 simple 档开始输出，保证最简应答也能判断失败类型。
    // The error code appears from the simple tier so failures stay identifiable.
    object.insert("error_code".to_owned(), Value::String(code.to_owned()));
    if complexity >= DMIComplexity::Standard {
        object.insert("reason".to_owned(), Value::String(reason));
    }
    if complexity >= DMIComplexity::Complex {
        object.insert("suggestion".to_owned(), Value::String(suggestion));
    }
    Value::Object(object).to_string()
}

/// 成功应答：result 恒在首位，其余键值按传入顺序写入。
/// Success response: result first, then pairs in the given order.
pub fn ok_response(pairs: Vec<(String, Value)>) -> String {
    let mut object = Map::new();
    object.insert("result".to_owned(), Value::String("OK".to_owned()));
    for (key, value) in pairs {
        object.insert(key, value);
    }
    Value::Object(object).to_string()
}

/// 失败应答分层：simple 输出 result 与 error_code；standard 追加 reason；
/// complex 再追加 suggestion。
/// Tiered failures: simple carries result and error_code, standard adds the
/// reason, and complex adds the suggestion.
pub fn fail_response(failure: &DMIFailure, complexity: DMIComplexity) -> String {
    let mut object = Map::new();
    object.insert("result".to_owned(), Value::String("FAILED".to_owned()));
    object.insert(
        "error_code".to_owned(),
        Value::String(failure.code.to_owned()),
    );
    if complexity >= DMIComplexity::Standard {
        object.insert(
            "reason".to_owned(),
            Value::String(failure.reason.to_owned()),
        );
    }
    if complexity >= DMIComplexity::Complex {
        object.insert(
            "suggestion".to_owned(),
            Value::String(failure.suggestion.to_owned()),
        );
    }
    Value::Object(object).to_string()
}

// ============================================================================
// 命令的统一接收与转发 Unified entry
// ============================================================================

/// DMI 统一调用入口：接收完整 JSON 字符串，返回应答 JSON 字符串。
/// The single DMI entry point: full JSON command in, JSON response out.
/// 命令解析失败时无从得知请求等级，统一按 standard 等级返回。
/// Unparsable commands fall back to the standard tier for readability.
pub fn call_dmi(command: &str) -> String {
    let parsed = match parse_command(command) {
        Ok(parsed) => parsed,
        Err(failure) => return fail_response(&failure, DMIComplexity::Standard),
    };
    respond(&parsed)
}

/// 按接口名与请求类型生成本帧内可完成的应答。
/// Builds any response that completes inside the current frame.
fn respond(parsed: &DMICommand) -> String {
    match parsed.interface.as_str() {
        "greet" => interface::greet(parsed),
        "list_widgets" => interface::list_widgets(parsed),
        "check_widget_status" => interface::check_widget_status(parsed),
        "switch_widget_visibility" => interface::switch_widget_visibility(parsed),
        "change_widget_status" => {
            // STATE 需要组件在绘制时消费请求，同步入口无法等待。
            // STATE waits for the widget to consume; sync entry cannot wait.
            if parsed.request_type == DMIRequestType::State {
                fail_response(&RUNTIME_CHANNEL_REQUIRED, parsed.complexity)
            } else {
                fail_response(&REQUEST_TYPE_UNSUPPORTED, parsed.complexity)
            }
        }
        _ => fail_response(&INTERFACE_NOT_FOUND, parsed.complexity),
    }
}

/// 命令是否必须等界面下一帧处理。 / Whether a command must wait for a frame.
/// 只有 change_widget_status 的 STATE 请求需要跨帧。
pub fn requires_frame(command: &str) -> bool {
    match parse_command(command) {
        Ok(parsed) => {
            parsed.interface == "change_widget_status"
                && parsed.request_type == DMIRequestType::State
        }
        Err(_) => false,
    }
}

/// 带回执通道的执行入口：控制台线程用它投递命令。
/// Channel-aware entry used by the console reader thread.
/// 只有 change_widget_status 需要跨帧等待，其余命令当帧应答并立即送回。
/// Only change_widget_status waits across frames; everything else replies now.
pub fn execute(command: &str, reply: Sender<String>) {
    let parsed = match parse_command(command) {
        Ok(parsed) => parsed,
        Err(failure) => {
            let _ = reply.send(fail_response(&failure, DMIComplexity::Standard));
            return;
        }
    };
    let cross_frame =
        parsed.interface == "change_widget_status" && parsed.request_type == DMIRequestType::State;
    if cross_frame {
        // State 请求交给等待表，校验失败会直接送回错误应答。
        // State requests go to the pending table and answer errors on the channel.
        state::start_state(&parsed, reply);
        return;
    }
    let _ = reply.send(respond(&parsed));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 组装一条 greet 命令文本。 / Build one greet command string.
    fn greet_command(request_type: &str, target_id: &str, complexity: &str) -> String {
        format!(
            "{{\"request_type\":\"{request_type}\",\"interface\":\"greet\",\"target_id\":{target_id},\"complexity\":\"{complexity}\"}}"
        )
    }

    /// greet 三个等级的成功应答逐字段与计划示例一致。
    /// The three success tiers match the planned examples exactly.
    #[test]
    fn greet_tiers_match_planned_examples() {
        assert_eq!(
            call_dmi(&greet_command("OBSERVATION", "0", "simple")),
            "{\"result\":\"OK\",\"greet_text\":\"hello.\"}"
        );
        assert_eq!(
            call_dmi(&greet_command("OBSERVATION", "0", "standard")),
            "{\"result\":\"OK\",\"greet_text\":\"hello, egui.\",\"project_name\":\"egui-dmi\"}"
        );
        assert_eq!(
            call_dmi(&greet_command("OBSERVATION", "0", "complex")),
            "{\"result\":\"OK\",\"greet_text\":\"hello, egui-dmi.\",\"project_name\":\"egui-dmi\",\"dependencies\":\"egui 0.37.0\"}"
        );
    }

    /// 失败分层：simple 带错误码，standard 加原因，complex 再加建议。
    /// Failure tiers add the error code, then the reason, then the suggestion.
    #[test]
    fn failure_tiers_are_truncated_by_complexity() {
        // 只有能解析的命令才逐级增加字段；解析失败统一按 standard。
        // Simple truncation applies to parsed commands only.
        let unknown_simple = "{\"request_type\":\"OBSERVATION\",\"interface\":\"unknown_one\",\"target_id\":0,\"complexity\":\"simple\"}";
        assert_eq!(
            call_dmi(unknown_simple),
            "{\"result\":\"FAILED\",\"error_code\":\"INTERFACE_NOT_FOUND\"}"
        );
        let standard = "{\"request_type\":\"OBSERVATION\",\"interface\":\"unknown_one\",\"target_id\":0,\"complexity\":\"standard\"}";
        assert_eq!(
            call_dmi(standard),
            "{\"result\":\"FAILED\",\"error_code\":\"INTERFACE_NOT_FOUND\",\"reason\":\"Interface not found.\"}"
        );
        let complex = "{\"request_type\":\"OBSERVATION\",\"interface\":\"unknown_one\",\"target_id\":0,\"complexity\":\"complex\"}";
        assert_eq!(
            call_dmi(complex),
            "{\"result\":\"FAILED\",\"error_code\":\"INTERFACE_NOT_FOUND\",\"reason\":\"Interface not found.\",\"suggestion\":\"Use greet, list_widgets, check_widget_status, change_widget_status or switch_widget_visibility.\"}"
        );
    }

    /// 同步入口 call_dmi 拒绝需要跨帧的 change_widget_status。
    /// The synchronous entry refuses the frame-spanning state change.
    #[test]
    fn hardcoded_state_change_is_refused() {
        let response = call_dmi(
            "{\"request_type\":\"STATE\",\"interface\":\"change_widget_status\",\"target_id\":1,\"complexity\":\"standard\"}",
        );
        assert!(response.contains("RUNTIME_CHANNEL_REQUIRED"), "{response}");
    }

    /// 非法输入返回各自的错误码，解析失败统一按 standard 返回。
    /// Invalid inputs return dedicated codes, defaulting to the standard tier.
    #[test]
    fn invalid_inputs_map_to_dedicated_codes() {
        let broken = call_dmi("{not json");
        assert!(
            broken.contains("COMMAND_JSON_INVALID"),
            "解析失败兜底 standard"
        );
        assert!(broken.contains("\"reason\""));
        let lowercase_type = call_dmi(&greet_command("observation", "0", "simple"));
        assert!(lowercase_type.contains("REQUEST_TYPE_INVALID"));
        let bad_tier = call_dmi(&greet_command("OBSERVATION", "0", "ultra"));
        assert!(bad_tier.contains("COMPLEXITY_INVALID"));
        let wrong_target = call_dmi(&greet_command("OBSERVATION", "1.2", "complex"));
        assert!(wrong_target.contains("TARGET_ID_MISMATCH"));
        let removed_access = call_dmi(&greet_command("ACCESS", "0", "complex"));
        assert!(
            removed_access.contains("REQUEST_TYPE_INVALID"),
            "{removed_access}"
        );
        let state_greet = call_dmi(&greet_command("STATE", "0", "complex"));
        assert!(
            state_greet.contains("REQUEST_TYPE_UNSUPPORTED"),
            "{state_greet}"
        );
    }

    /// target_id 形态约定：数字单级小数、字符串多级路径、超限拒绝。
    /// Number form allows one dotted level, strings carry deeper paths.
    #[test]
    fn target_id_forms_parse_by_convention() {
        assert_eq!(parse_target_id(&Value::from(0)), Some(DMIId::SYSTEM));
        assert_eq!(
            parse_target_id(&serde_json::from_str::<Value>("1.2").unwrap()),
            Some(DMIId::new(1).child(2).unwrap())
        );
        assert_eq!(
            parse_target_id(&serde_json::from_str::<Value>("1.25").unwrap()),
            Some(DMIId::new(1).child(25).unwrap()),
            "数字 1.25 视为单级 25"
        );
        assert_eq!(
            parse_target_id(&Value::String("1.2.5".to_owned())),
            Some(DMIId::new(1).child(2).unwrap().child(5).unwrap())
        );
        assert_eq!(
            parse_target_id(&Value::String("1.2.3.4.5".to_owned())),
            Some(
                DMIId::new(1)
                    .child(2)
                    .unwrap()
                    .child(3)
                    .unwrap()
                    .child(4)
                    .unwrap()
                    .child(5)
                    .unwrap()
            ),
            "主号加四段小数恰为深度上限"
        );
        assert_eq!(
            parse_target_id(&Value::String("1.2.3.4.5.6".to_owned())),
            None
        );
        assert_eq!(
            parse_target_id(&serde_json::from_str::<Value>("-1").unwrap()),
            None
        );
        assert_eq!(parse_target_id(&Value::String("abc".to_owned())), None);
    }

    /// 只有 change_widget_status 的 STATE 请求需要界面帧。
    /// Only change_widget_status STATE requests wait for a frame.
    #[test]
    fn frame_requirement_matches_interface() {
        assert!(requires_frame(
            "{\"request_type\":\"STATE\",\"interface\":\"change_widget_status\",\"target_id\":1,\"complexity\":\"simple\"}"
        ));
        assert!(!requires_frame(
            "{\"request_type\":\"OBSERVATION\",\"interface\":\"list_widgets\",\"target_id\":0,\"complexity\":\"simple\"}"
        ));
        assert!(!requires_frame(
            "{\"request_type\":\"OBSERVATION\",\"interface\":\"change_widget_status\",\"target_id\":1,\"complexity\":\"simple\"}"
        ));
    }
}
