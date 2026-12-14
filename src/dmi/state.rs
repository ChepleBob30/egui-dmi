//! State 请求处理：等待表、参数校验、写入分派与超时。
//! State requests: pending table, validation, apply routing, timeouts.

use crate::dmi::call::{
    DMICommand, DMIComplexity, TARGET_ID_INVALID, fail_response, fail_response_dynamic, ok_response,
};
use crate::dmi::observe;
use crate::dmi::widgets;
use crate::ui::id::{self, DMIId, DMIRecord, DMIWidgetKind};
use serde_json::Value;
use std::sync::mpsc::Sender;
use std::sync::{Mutex, OnceLock};

/// 请求等待组件消费的帧数上限。 / Frame budget before a request times out.
const STATE_RETRY_BUDGET: u32 = 60;

/// 参数写入去处：绑定变量、覆盖表、一次性触发。
/// Where a value lands: bound variable, override store, or one-shot trigger.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DMIStateApply {
    /// 直接写组件绑定的数据。 / Writes the widget's bound data.
    Binding,
    /// 写入覆盖表，持续影响上报。 / Stores an override value.
    Override,
    /// 本帧一次性触发，不进入覆盖表。 / One-shot trigger for this frame.
    Trigger,
}

/// 可修改参数的一项定义：名称、期望的 JSON 类型与写入去处。
/// One writable argument: name, expected JSON type, and apply destination.
#[derive(Debug, Clone, Copy)]
pub struct DMIStateArgument {
    /// 参数名。 / Argument name.
    pub name: &'static str,
    /// 期望的 JSON 值类型。 / Expected JSON value type.
    pub value_type: &'static str,
    /// 写入去处。 / Where the value is applied.
    pub apply: DMIStateApply,
}

const fn argument(
    name: &'static str,
    value_type: &'static str,
    apply: DMIStateApply,
) -> DMIStateArgument {
    DMIStateArgument {
        name,
        value_type,
        apply,
    }
}

/// 通用参数：可交互性，写入覆盖表。
/// Enablement argument, stored as an override.
pub const ENABLED_ARG: DMIStateArgument = argument("enabled", "bool", DMIStateApply::Override);
/// 通用参数：可见性，写入覆盖表并跳过绘制。
/// Visibility argument; hides the widget as well.
pub const VISIBLE_ARG: DMIStateArgument = argument("visible", "bool", DMIStateApply::Override);
/// 交互参数：一次点击触发，不进入覆盖表。
/// One-shot click trigger, never stored.
pub const CLICKED_ARG: DMIStateArgument = argument("clicked", "bool", DMIStateApply::Trigger);
/// 交互参数：键盘焦点覆盖。 / Keyboard focus override.
pub const FOCUSED_ARG: DMIStateArgument = argument("focused", "bool", DMIStateApply::Override);
/// 交互参数：一次数据变更触发，不进入覆盖表。
/// One-shot data-change trigger, never stored.
pub const CHANGED_ARG: DMIStateArgument = argument("changed", "bool", DMIStateApply::Trigger);

/// 组件专属参数常量（绑定与覆盖两类文本、四种状态值）。
/// Per-component argument constants for text and state fields.
pub const TEXT_OVERRIDE_ARG: DMIStateArgument =
    argument("widget_text", "string", DMIStateApply::Override);
pub const TEXT_BINDING_ARG: DMIStateArgument =
    argument("widget_text", "string", DMIStateApply::Binding);
pub const CHECKED_ARG: DMIStateArgument = argument("checked", "bool", DMIStateApply::Binding);
pub const SELECTED_ARG: DMIStateArgument = argument("selected", "bool", DMIStateApply::Override);
pub const CURRENT_ARG: DMIStateArgument = argument("current", "string", DMIStateApply::Binding);
pub const VALUE_ARG: DMIStateArgument = argument("value", "number", DMIStateApply::Binding);

/// 校验通过后交给组件的处理材料：参数、结果送回通道与命令档位。
/// Validated payload handed to the widget: values, reply, tier.
type StateRequest = (Vec<(String, Value)>, Sender<String>, DMIComplexity);

/// 一次等待处理的 State 请求。 / One pending state request.
struct StateSession {
    /// 目标编号。 / Target widget id.
    target: DMIId,
    /// 参数列表。 / Argument pairs in request order.
    arguments: Vec<(String, Value)>,
    /// 结果送回通道。 / Reply channel.
    reply: Sender<String>,
    /// 已等待帧数。 / Frames already waited.
    waited_frames: u32,
    /// 命令的详情档位。 / Complexity tier of the command.
    complexity: DMIComplexity,
}

static PENDING: OnceLock<Mutex<Vec<StateSession>>> = OnceLock::new();

fn lock_pending() -> std::sync::MutexGuard<'static, Vec<StateSession>> {
    let table = PENDING.get_or_init(|| Mutex::new(Vec::new()));
    table
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// 参数值检查失败时的具体说明与可以执行的修正建议。
/// Concrete detail and an actionable suggestion for a bad value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DMIValueError {
    /// 具体原因，例如取值不在候选列表中。
    pub detail: String,
    /// 一条可以直接执行的修正建议。
    pub suggestion: String,
}

/// 组件本帧的可见与可用生效值，供修改请求的准入检查使用。
/// Effective visibility and enablement of the widget in this frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DMIFrameState {
    /// 本帧实际参与绘制的可见性。 / Effective visibility this frame.
    pub visible: bool,
    /// 本帧实际生效的可用性。 / Effective enablement this frame.
    pub enabled: bool,
}

/// 组件不能接受修改操作的原因，每一类都对应可读的原因与建议。
/// Why a widget refuses a state change; each cause carries its own advice.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DMIBlockCause {
    /// 组件在等待期内一直没有出现，或者没有可供检查的状态记录。
    NotDrawn,
    /// 组件自身的可见性生效值为 false。
    /// `switchable` 表示这份隐藏是否来自本组件自己的 visible 覆盖值。
    HiddenSelf { switchable: bool },
    /// 组件位于一个已经收起的下拉菜单中。
    ClosedPopup { menu: DMIId },
    /// 组件自身的可用性生效值为 false。
    DisabledSelf,
    /// 某一个上级组件的可见性生效值为 false。
    /// `switchable` 表示这份隐藏是否来自该上级自己的 visible 覆盖值。
    HiddenAncestor { ancestor: DMIId, switchable: bool },
    /// 某一个上级组件的可用性生效值为 false。
    DisabledAncestor { ancestor: DMIId },
}

impl DMIBlockCause {
    /// 生成完整的原因说明，包含目标编号、名称以及具体原因。
    /// Builds the full reason with the target id, name, and concrete cause.
    pub fn reason(&self, target: DMIId) -> String {
        let name = widget_name(target);
        match self {
            Self::NotDrawn => format!(
                "Failed to operate widget {target} \"{name}\": the widget has not been drawn by the application."
            ),
            Self::HiddenSelf { switchable: true } => format!(
                "Failed to operate widget {target} \"{name}\": the widget is hidden because its visible flag is false."
            ),
            Self::HiddenSelf { switchable: false } => format!(
                "Failed to operate widget {target} \"{name}\": the widget is hidden by the application or its layout, not by a DMI visible flag."
            ),
            Self::ClosedPopup { menu } => format!(
                "Failed to operate widget {target} \"{name}\": the widget is inside a closed dropdown menu (menu widget {menu})."
            ),
            Self::DisabledSelf => format!(
                "Failed to operate widget {target} \"{name}\": the widget is disabled because its enabled flag is false."
            ),
            Self::HiddenAncestor {
                ancestor,
                switchable: true,
            } => format!(
                "Failed to reach widget {target}: ancestor widget {ancestor} \"{}\" is hidden by its visible flag.",
                widget_name(*ancestor)
            ),
            Self::HiddenAncestor {
                ancestor,
                switchable: false,
            } => format!(
                "Failed to reach widget {target}: ancestor widget {ancestor} \"{}\" is hidden by the application or its layout.",
                widget_name(*ancestor)
            ),
            Self::DisabledAncestor { ancestor } => format!(
                "Failed to reach widget {target}: ancestor widget {ancestor} \"{}\" is disabled.",
                widget_name(*ancestor)
            ),
        }
    }

    /// 生成一条可以实际执行的修改建议。
    /// Builds one suggestion the caller can actually follow.
    pub fn suggestion(&self, target: DMIId) -> String {
        match self {
            Self::NotDrawn => format!(
                "Open the screen that contains widget {target}, wait one frame, then retry."
            ),
            Self::HiddenSelf { switchable: true } => {
                format!("Use switch_widget_visibility on widget {target} to make it visible.")
            }
            Self::HiddenSelf { switchable: false } => format!(
                "Ask the application to show widget {target}; switch_widget_visibility cannot change layout visibility."
            ),
            Self::ClosedPopup { menu } => {
                let menu_text = format!(
                    "Send a STATE command with \"clicked\": true to widget {menu} to open the menu."
                );
                if has_children(target) {
                    return menu_text;
                }
                let leaf_text = observe::snapshot_of(target)
                    .and_then(|snapshot| match snapshot.basics {
                        observe::DMIBasics::OptionItem { text } => Some(text),
                        _ => None,
                    })
                    .unwrap_or_default();
                if leaf_text.is_empty() {
                    menu_text
                } else {
                    format!(
                        "Send a STATE command with \"clicked\": true to widget {menu} to open the menu, or set widget {menu}'s \"current\" argument to \"{leaf_text}\"."
                    )
                }
            }
            Self::DisabledSelf => format!(
                "Ask the application to enable widget {target}. DMI has no interface to re-enable a disabled widget."
            ),
            Self::HiddenAncestor {
                ancestor,
                switchable: true,
            } => format!("Use switch_widget_visibility on widget {ancestor} to make it visible."),
            Self::HiddenAncestor {
                ancestor,
                switchable: false,
            } => format!(
                "Ask the application to show widget {ancestor}; switch_widget_visibility cannot change layout visibility."
            ),
            Self::DisabledAncestor { ancestor } => format!(
                "Ask the application to enable widget {ancestor}. DMI has no interface to re-enable a disabled widget."
            ),
        }
    }

    /// 直接组装 ACTION_FAILED 应答，字段按详细等级裁剪。
    /// Builds the ACTION_FAILED reply with tiered fields.
    pub fn response(&self, target: DMIId, complexity: DMIComplexity) -> String {
        fail_response_dynamic(
            self.reason(target),
            "ACTION_FAILED",
            self.suggestion(target),
            complexity,
        )
    }
}

/// 读取编号对应的名称；没有名称时返回空字符串。
fn widget_name(target: DMIId) -> String {
    id::name_of(target).unwrap_or_default()
}

/// 读取组件自身的可见配置：先看覆盖值，再看最近一帧状态记录。
fn recorded_visible(target: DMIId) -> Option<bool> {
    widgets::bool_override(target, "visible")
        .or_else(|| observe::snapshot_of(target).map(|snapshot| snapshot.visible))
}

/// 读取组件自身的可用配置：先看覆盖值，再看最近一帧状态记录。
fn recorded_enabled(target: DMIId) -> Option<bool> {
    widgets::bool_override(target, "enabled")
        .or_else(|| observe::snapshot_of(target).map(|snapshot| snapshot.flags.enabled))
}

/// 判断一条下拉记录是不是组头：有上级，并且自己有下级记录。
/// A dropdown header has a non-system parent and child records.
fn is_group_header(record: &DMIRecord, records: &[DMIRecord]) -> bool {
    record.kind == DMIWidgetKind::Select
        && !record.parent.is_system()
        && records.iter().any(|other| other.parent == record.id)
}

/// 找目标最上层的下拉菜单编号；没有下拉菜单上级时返回 None。
fn select_menu_of(record: &DMIRecord, records: &[DMIRecord]) -> Option<DMIId> {
    let mut found = None;
    let mut cursor = record.parent;
    while !cursor.is_system() {
        let Some(parent) = records.iter().find(|other| other.id == cursor) else {
            break;
        };
        if parent.kind == DMIWidgetKind::Select {
            found = Some(parent.id);
        }
        cursor = parent.parent;
    }
    found
}

/// 某个编号是否有下级记录。 / Whether a record has child records.
fn has_children(target: DMIId) -> bool {
    id::list_id().iter().any(|record| record.parent == target)
}

/// 检查目标此刻是否允许 DMI 修改；允许时返回 None。
/// Checks whether the target may be changed now; None means allowed.
pub fn operation_block(target: DMIId, frame: DMIFrameState) -> Option<DMIBlockCause> {
    let records = id::list_id();
    let record = records.iter().find(|record| record.id == target)?;
    // 先检查可见性；组头的可见性跟随菜单，不单独用它的状态记录判断。
    // Check visibility first; group headers follow their menu record.
    let mut cursor = record.parent;
    while !cursor.is_system() {
        let Some(parent) = records.iter().find(|other| other.id == cursor) else {
            break;
        };
        if widgets::bool_override(parent.id, "visible") == Some(false) {
            return Some(DMIBlockCause::HiddenAncestor {
                ancestor: parent.id,
                switchable: true,
            });
        }
        if !is_group_header(parent, &records) && recorded_visible(parent.id) == Some(false) {
            return Some(DMIBlockCause::HiddenAncestor {
                ancestor: parent.id,
                switchable: false,
            });
        }
        cursor = parent.parent;
    }
    // 再检查可用性；组头的可用性同样跟随菜单。
    // Then check enablement; group headers follow their menu record.
    let mut cursor = record.parent;
    while !cursor.is_system() {
        let Some(parent) = records.iter().find(|other| other.id == cursor) else {
            break;
        };
        if !is_group_header(parent, &records) && recorded_enabled(parent.id) == Some(false) {
            return Some(DMIBlockCause::DisabledAncestor {
                ancestor: parent.id,
            });
        }
        cursor = parent.parent;
    }
    // 最后检查目标自身；本帧状态由正在绘制的组件提供。
    // Finally check the target itself using this frame's live state.
    if !frame.visible {
        if widgets::bool_override(target, "visible") == Some(false) {
            return Some(DMIBlockCause::HiddenSelf { switchable: true });
        }
        if let Some(menu) = select_menu_of(record, &records) {
            return Some(DMIBlockCause::ClosedPopup { menu });
        }
        return Some(DMIBlockCause::HiddenSelf { switchable: false });
    }
    if !frame.enabled {
        return Some(DMIBlockCause::DisabledSelf);
    }
    None
}

/// 错误应答文案：参数名不在可修改表内，建议列出该组件接受的参数。
/// ARGUMENT_NOT_FOUND reply that lists the accepted arguments.
pub fn argument_not_found(
    name: &str,
    target: DMIId,
    accepted: &[DMIStateArgument],
    complexity: DMIComplexity,
) -> String {
    let target_name = widget_name(target);
    let accepted_text = accepted
        .iter()
        .map(|argument| argument.name)
        .collect::<Vec<_>>()
        .join(", ");
    fail_response_dynamic(
        format!("Widget {target} \"{target_name}\" does not accept argument \"{name}\"."),
        "ARGUMENT_NOT_FOUND",
        format!("Remove \"{name}\". Widget {target} accepts: {accepted_text}."),
        complexity,
    )
}

/// 错误应答文案：参数值类型或取值不合法，原因与建议来自具体检查结果。
/// ARGUMENT_INVALID reply using the concrete detail and suggestion.
pub fn argument_invalid(
    name: &str,
    target: DMIId,
    error: DMIValueError,
    complexity: DMIComplexity,
) -> String {
    let target_name = widget_name(target);
    fail_response_dynamic(
        format!(
            "Widget {target} \"{target_name}\" rejected argument \"{name}\": {}.",
            error.detail
        ),
        "ARGUMENT_INVALID",
        error.suggestion,
        complexity,
    )
}

/// 启动 State 请求：未登记立即回 TARGET_ID_INVALID；无参数立即回 OK；
/// 否则进入等待表，由目标组件在下一次绘制时消费。
/// Starts a request: unknown ids and empty maps are answered at once.
pub fn start_state(command: &DMICommand, reply: Sender<String>) -> Option<String> {
    let records = id::list_id();
    if !records.iter().any(|record| record.id == command.target_id) {
        let _ = reply.send(fail_response(&TARGET_ID_INVALID, command.complexity));
        return None;
    }
    if command.arguments.is_empty() {
        let _ = reply.send(ok_response(Vec::new()));
        return None;
    }
    let session = StateSession {
        target: command.target_id,
        arguments: command
            .arguments
            .iter()
            .map(|(key, value)| (key.clone(), value.clone()))
            .collect(),
        reply,
        waited_frames: 0,
        complexity: command.complexity,
    };
    lock_pending().push(session);
    None
}

fn type_matches(expected: &str, value: &Value) -> bool {
    match expected {
        "string" => value.is_string(),
        "bool" => value.is_boolean(),
        "number" => value.is_number(),
        _ => false,
    }
}

/// 把期望类型转换成文案里使用的完整单词。
fn type_label(expected: &str) -> &str {
    match expected {
        "bool" => "boolean",
        other => other,
    }
}

/// 读取 JSON 值的类型名称，供类型不符的说明使用。
fn actual_type(value: &Value) -> &'static str {
    match value {
        Value::Null => "null",
        Value::Bool(_) => "boolean",
        Value::Number(_) => "number",
        Value::String(_) => "string",
        Value::Array(_) => "array",
        Value::Object(_) => "object",
    }
}

/// 取走发给该编号的请求，先做可操作性检查，再校验名称与类型。
/// 校验失败时错误应答已送回，返回 None；成功返回参数与发送端。
/// Drains the request, checks operability, then names and types.
pub fn take_validated(
    target: DMIId,
    accepted: &[DMIStateArgument],
    frame: DMIFrameState,
) -> Option<StateRequest> {
    let mut pending = lock_pending();
    let index = pending
        .iter()
        .position(|session| session.target == target)?;
    let session = pending.remove(index);
    if let Some(cause) = operation_block(target, frame) {
        let _ = session
            .reply
            .send(cause.response(target, session.complexity));
        return None;
    }
    for (name, value) in &session.arguments {
        let Some(argument) = accepted
            .iter()
            .find(|argument| argument.name == name.as_str())
        else {
            let _ = session.reply.send(argument_not_found(
                name,
                target,
                accepted,
                session.complexity,
            ));
            return None;
        };
        if !type_matches(argument.value_type, value) {
            let expected = type_label(argument.value_type);
            let error = DMIValueError {
                detail: format!(
                    "expected a JSON {expected}, received a {}",
                    actual_type(value)
                ),
                suggestion: format!("Pass a JSON {expected} value for \"{name}\"."),
            };
            let _ = session
                .reply
                .send(argument_invalid(name, target, error, session.complexity));
            return None;
        }
    }
    Some((session.arguments, session.reply, session.complexity))
}

/// 通用校验后按写入去处分派的结果。 / Routing result after validation.
pub struct AppliedState {
    /// 需要组件自己写入绑定变量的参数。 / Values the widget must bind.
    pub bindings: Vec<(String, Value)>,
    /// clicked 触发标志。 / One-shot click trigger.
    pub clicked: bool,
    /// changed 触发标志。 / One-shot change trigger.
    pub changed: bool,
}

/// 把覆盖类与触发类参数统一处理，绑定类原样交回组件。
/// Routes override and trigger values; hands bindings back.
pub fn apply_common(
    target: DMIId,
    accepted: &[DMIStateArgument],
    values: &[(String, Value)],
) -> AppliedState {
    let mut applied = AppliedState {
        bindings: Vec::new(),
        clicked: false,
        changed: false,
    };
    for (name, value) in values {
        let argument = accepted
            .iter()
            .find(|argument| argument.name == name.as_str());
        match argument.map(|argument| argument.apply) {
            Some(DMIStateApply::Override) => widgets::set_override(target, name, value.clone()),
            Some(DMIStateApply::Trigger) => {
                let flag_value = value.as_bool().unwrap_or(false);
                if name == "clicked" {
                    applied.clicked = flag_value;
                } else {
                    applied.changed = flag_value;
                }
            }
            _ => applied.bindings.push((name.clone(), value.clone())),
        }
    }
    applied
}

/// 成功应答送回。 / Sends the plain OK response.
pub fn reply_ok(reply: Sender<String>) {
    let _ = reply.send(ok_response(Vec::new()));
}

/// 每帧结束时检查超时；超过帧数上限返回“尚未绘制”的 ACTION_FAILED。
/// Times out stale requests once per frame with the NotDrawn cause.
pub fn step_sessions() {
    let mut pending = lock_pending();
    let mut index = 0;
    while index < pending.len() {
        pending[index].waited_frames += 1;
        if pending[index].waited_frames > STATE_RETRY_BUDGET {
            let session = pending.remove(index);
            let _ = session
                .reply
                .send(DMIBlockCause::NotDrawn.response(session.target, session.complexity));
            continue;
        }
        index += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dmi::call::DMIRequestType;
    use egui::Id;

    /// 组装一条 STATE 命令。 / Builds one STATE command.
    fn command_for(target: DMIId, args: &[(&str, Value)], tier: DMIComplexity) -> DMICommand {
        let mut arguments = serde_json::Map::new();
        for (key, value) in args {
            arguments.insert((*key).to_owned(), value.clone());
        }
        DMICommand {
            request_type: DMIRequestType::State,
            interface: "change_widget_status".to_owned(),
            target_id: target,
            complexity: tier,
            arguments,
        }
    }

    /// 登记一个复选框编号供校验测试使用。
    /// Registers a checkbox id for the validation tests.
    fn register_checkbox(salt: &str, name: &str) -> DMIId {
        id::allocate(Id::NULL.with(salt), id::DMIWidgetKind::Checkbox, name)
    }

    /// 测试用的正常可见可用状态。 / Normal visible and enabled frame state.
    fn live_frame() -> DMIFrameState {
        DMIFrameState {
            visible: true,
            enabled: true,
        }
    }

    /// 校验矩阵：未知参数名与类型不符命中专属错误码，低档位仍然可以修改。
    /// Validation matrix: unknown name and wrong type fail; low tiers still write.
    #[test]
    fn validation_matrix() {
        let _guard = crate::dmi::session_test_lock()
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let target = register_checkbox("vm_a", "case_vm_check");
        let (sender, receiver) = std::sync::mpsc::channel();
        start_state(
            &command_for(target, &[("nope", Value::from(1))], DMIComplexity::Complex),
            sender,
        );
        assert!(take_validated(target, &[CHECKED_ARG], live_frame()).is_none());
        let not_found = receiver.recv().unwrap();
        assert!(not_found.contains("ARGUMENT_NOT_FOUND"), "{not_found}");
        assert!(not_found.contains("case_vm_check"), "{not_found}");
        assert!(not_found.contains("accepts: checked"), "{not_found}");

        let (sender, receiver) = std::sync::mpsc::channel();
        start_state(
            &command_for(
                target,
                &[("checked", Value::from("yes"))],
                DMIComplexity::Complex,
            ),
            sender,
        );
        assert!(take_validated(target, &[CHECKED_ARG], live_frame()).is_none());
        let invalid = receiver.recv().unwrap();
        assert!(invalid.contains("ARGUMENT_INVALID"), "{invalid}");
        assert!(invalid.contains("expected a JSON boolean"), "{invalid}");
        assert!(invalid.contains("Pass a JSON boolean value"), "{invalid}");

        let (sender, receiver) = std::sync::mpsc::channel();
        start_state(
            &command_for(
                target,
                &[("checked", Value::from(true))],
                DMIComplexity::Simple,
            ),
            sender,
        );
        assert!(
            take_validated(target, &[CHECKED_ARG], live_frame()).is_some(),
            "simple 档也应允许修改 checked"
        );
        // 校验通过后不会自动送回失败应答，接收端保持为空。
        // A passing validation sends no failure reply.
        assert!(receiver.try_recv().is_err());
    }

    /// 可操作性检查逐类命中：自身隐藏、菜单收起、上级隐藏、上级禁用、自身禁用。
    /// Operability checks report each blocking cause with its own variant.
    #[test]
    fn operation_block_reports_specific_causes() {
        let _guard = crate::dmi::session_test_lock()
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let hidden = id::allocate(
            Id::NULL.with("ob_hidden"),
            DMIWidgetKind::Button,
            "case_ob_hidden",
        );
        widgets::set_override(hidden, "visible", Value::Bool(false));
        assert_eq!(
            operation_block(
                hidden,
                DMIFrameState {
                    visible: false,
                    enabled: true
                }
            ),
            Some(DMIBlockCause::HiddenSelf { switchable: true })
        );

        let layout = id::allocate(
            Id::NULL.with("ob_layout"),
            DMIWidgetKind::Button,
            "case_ob_layout",
        );
        assert_eq!(
            operation_block(
                layout,
                DMIFrameState {
                    visible: false,
                    enabled: true
                }
            ),
            Some(DMIBlockCause::HiddenSelf { switchable: false })
        );

        let disabled = id::allocate(
            Id::NULL.with("ob_disabled"),
            DMIWidgetKind::Button,
            "case_ob_disabled",
        );
        widgets::set_override(disabled, "enabled", Value::Bool(false));
        assert_eq!(
            operation_block(
                disabled,
                DMIFrameState {
                    visible: true,
                    enabled: false
                }
            ),
            Some(DMIBlockCause::DisabledSelf)
        );

        let menu = id::allocate(
            Id::NULL.with("ob_menu"),
            DMIWidgetKind::Select,
            "case_ob_menu",
        );
        let option = id::allocate_child(
            Id::NULL.with("ob_option"),
            DMIWidgetKind::Select,
            "case_ob_option",
            menu,
        );
        assert_eq!(
            operation_block(
                option,
                DMIFrameState {
                    visible: false,
                    enabled: true
                }
            ),
            Some(DMIBlockCause::ClosedPopup { menu })
        );

        let group = id::allocate(
            Id::NULL.with("ob_group"),
            DMIWidgetKind::Radio,
            "case_ob_group",
        );
        let member = id::allocate_child(
            Id::NULL.with("ob_member"),
            DMIWidgetKind::Radio,
            "case_ob_member",
            group,
        );
        widgets::set_override(group, "visible", Value::Bool(false));
        assert_eq!(
            operation_block(
                member,
                DMIFrameState {
                    visible: false,
                    enabled: true
                }
            ),
            Some(DMIBlockCause::HiddenAncestor {
                ancestor: group,
                switchable: true
            })
        );

        let group2 = id::allocate(
            Id::NULL.with("ob_group2"),
            DMIWidgetKind::Radio,
            "case_ob_group2",
        );
        let member2 = id::allocate_child(
            Id::NULL.with("ob_member2"),
            DMIWidgetKind::Radio,
            "case_ob_member2",
            group2,
        );
        widgets::set_override(group2, "enabled", Value::Bool(false));
        assert_eq!(
            operation_block(
                member2,
                DMIFrameState {
                    visible: true,
                    enabled: true
                }
            ),
            Some(DMIBlockCause::DisabledAncestor { ancestor: group2 })
        );
    }

    /// 隐藏组件拒绝修改，切回可见后同一条修改可以成功。
    /// A hidden widget refuses changes until visibility is switched back.
    #[test]
    fn hidden_widget_change_is_refused_then_restored() {
        let _guard = crate::dmi::session_test_lock()
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let ctx = egui::Context::default();
        crate::ui::design::DesignLanguages::install(&ctx);
        let (sender, receiver) = std::sync::mpsc::channel();
        let mut target = None;
        let mut refused = false;
        let mut accepted = false;
        for stage in 0..5 {
            let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
                let _ = crate::ui::DMIButton::primary("门禁测试")
                    .dmi_name("case_gate_button")
                    .show(ui);
                step_sessions();
                if stage == 0 {
                    target = id::id_by_name("case_gate_button");
                    if let Some(known) = target {
                        widgets::set_override(known, "visible", Value::Bool(false));
                    }
                }
                if stage == 1
                    && let Some(known) = target
                {
                    start_state(
                        &command_for(
                            known,
                            &[("widget_text", Value::from("隐藏后修改"))],
                            DMIComplexity::Standard,
                        ),
                        sender.clone(),
                    );
                }
                if stage == 2
                    && let Some(known) = target
                {
                    widgets::set_override(known, "visible", Value::Bool(true));
                }
                if stage == 3
                    && let Some(known) = target
                {
                    start_state(
                        &command_for(
                            known,
                            &[("widget_text", Value::from("恢复后修改"))],
                            DMIComplexity::Standard,
                        ),
                        sender.clone(),
                    );
                }
                if let Ok(text) = receiver.try_recv() {
                    if text.contains("ACTION_FAILED") {
                        refused = true;
                    }
                    if text == "{\"result\":\"OK\"}" {
                        accepted = true;
                    }
                }
            });
            output.textures_delta.clear();
        }
        assert!(refused, "隐藏组件应拒绝修改");
        assert!(accepted, "恢复可见后应允许修改");
        let known = target.expect("按钮应已登记");
        assert_eq!(
            widgets::string_override(known, "widget_text").as_deref(),
            Some("恢复后修改"),
            "最终应只留下恢复后的文本覆盖"
        );
    }

    /// 未登记目标回 TARGET_ID_INVALID；空参数立即回 OK。
    /// Unknown targets and empty arguments are answered immediately.
    #[test]
    fn immediate_replies() {
        let _guard = crate::dmi::session_test_lock()
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let (sender, receiver) = std::sync::mpsc::channel();
        start_state(
            &command_for(
                DMIId::new(999_998),
                &[("checked", Value::from(true))],
                DMIComplexity::Standard,
            ),
            sender,
        );
        assert!(receiver.recv().unwrap().contains("TARGET_ID_INVALID"));

        let target = register_checkbox("im_a", "case_im_check");
        let (sender, receiver) = std::sync::mpsc::channel();
        start_state(&command_for(target, &[], DMIComplexity::Standard), sender);
        assert_eq!(receiver.recv().unwrap(), "{\"result\":\"OK\"}");
    }

    /// 超时：超过帧数上限无人消费，返回 ACTION_FAILED。
    /// Stale requests time out with ACTION_FAILED.
    #[test]
    fn stale_request_times_out() {
        let _guard = crate::dmi::session_test_lock()
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let target = register_checkbox("to_a", "case_to_check");
        let (sender, receiver) = std::sync::mpsc::channel();
        start_state(
            &command_for(
                target,
                &[("checked", Value::from(true))],
                DMIComplexity::Standard,
            ),
            sender,
        );
        for _frame in 0..=61 {
            step_sessions();
        }
        let response = receiver.recv().unwrap();
        assert!(response.contains("ACTION_FAILED"), "{response}");
        assert!(response.contains("has not been drawn"), "{response}");
    }

    /// 多帧集成：STATE 修改复选框绑定值，应答 OK 且状态记录同步。
    /// Multi-frame: STATE writes the bound value, snapshot agrees.
    #[test]
    fn state_updates_checkbox_across_frames() {
        let _guard = crate::dmi::session_test_lock()
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        use crate::dmi::observe;
        let ctx = egui::Context::default();
        crate::ui::design::DesignLanguages::install(&ctx);
        let mut checked = false;
        let (sender, receiver) = std::sync::mpsc::channel();
        let mut started = false;
        let mut response = String::new();
        for _frame in 0..30 {
            let mut done = false;
            let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
                let _ = crate::ui::DMICheckbox::new(&mut checked, "状态测试")
                    .dmi_name("case_state_check")
                    .show(ui);
                step_sessions();
                if !started && let Some(target) = id::id_by_name("case_state_check") {
                    start_state(
                        &command_for(
                            target,
                            &[("checked", Value::from(true))],
                            DMIComplexity::Standard,
                        ),
                        sender.clone(),
                    );
                    started = true;
                }
                if let Ok(text) = receiver.try_recv() {
                    response = text;
                    done = true;
                }
            });
            output.textures_delta.clear();
            if done {
                break;
            }
        }
        assert!(checked, "STATE 应已写入绑定值");
        assert_eq!(response, "{\"result\":\"OK\"}");
        let target = id::id_by_name("case_state_check").unwrap();
        let snapshot = observe::snapshot_of(target).expect("状态记录存在");
        assert!(
            matches!(
                snapshot.basics,
                observe::DMIBasics::Checkbox { checked: true, .. }
            ),
            "{:?}",
            snapshot.basics
        );
    }

    /// 触发语义：STATE 写入 clicked 后调用方逻辑恰好执行一次。
    /// Trigger semantics: the caller click logic runs exactly once.
    #[test]
    fn state_click_trigger_fires_once() {
        let _guard = crate::dmi::session_test_lock()
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let ctx = egui::Context::default();
        crate::ui::design::DesignLanguages::install(&ctx);
        let mut counter = 0u32;
        let (sender, receiver) = std::sync::mpsc::channel();
        let mut started = false;
        let mut response = String::new();
        let mut done = false;
        for _frame in 0..30 {
            let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
                let update = crate::ui::DMIButton::primary("触发测试")
                    .dmi_name("case_trigger_button")
                    .show(ui);
                if update.clicked {
                    counter += 1;
                }
                step_sessions();
                if !started && let Some(target) = id::id_by_name("case_trigger_button") {
                    start_state(
                        &command_for(
                            target,
                            &[("clicked", Value::from(true))],
                            DMIComplexity::Complex,
                        ),
                        sender.clone(),
                    );
                    started = true;
                }
                if let Ok(text) = receiver.try_recv() {
                    response = text;
                    done = true;
                }
            });
            output.textures_delta.clear();
            if done {
                break;
            }
        }
        for _ in 0..3 {
            let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
                let update = crate::ui::DMIButton::primary("触发测试")
                    .dmi_name("case_trigger_button")
                    .show(ui);
                if update.clicked {
                    counter += 1;
                }
            });
            output.textures_delta.clear();
        }
        assert_eq!(counter, 1, "触发只应执行一次");
        assert_eq!(response, "{\"result\":\"OK\"}");
    }

    /// STATE 对复选框的 clicked 触发等价于一次真实点击，只翻转一次。
    /// A checkbox click trigger flips the binding exactly once.
    #[test]
    fn state_clicked_flips_checkbox_once() {
        let _guard = crate::dmi::session_test_lock()
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let ctx = egui::Context::default();
        crate::ui::design::DesignLanguages::install(&ctx);
        let mut checked = false;
        let (sender, receiver) = std::sync::mpsc::channel();
        let mut started = false;
        let mut response = String::new();
        for _frame in 0..30 {
            let mut done = false;
            let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
                let _ = crate::ui::DMICheckbox::new(&mut checked, "点击测试")
                    .dmi_name("case_click_checkbox")
                    .show(ui);
                step_sessions();
                if !started && let Some(target) = id::id_by_name("case_click_checkbox") {
                    start_state(
                        &command_for(
                            target,
                            &[("clicked", Value::from(true))],
                            DMIComplexity::Complex,
                        ),
                        sender.clone(),
                    );
                    started = true;
                }
                if let Ok(text) = receiver.try_recv() {
                    response = text;
                    done = true;
                }
            });
            output.textures_delta.clear();
            if done {
                break;
            }
        }
        assert!(checked, "clicked 触发应翻转绑定值");
        assert_eq!(response, "{\"result\":\"OK\"}");
        for _frame in 0..3 {
            let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
                let _ = crate::ui::DMICheckbox::new(&mut checked, "点击测试")
                    .dmi_name("case_click_checkbox")
                    .show(ui);
            });
            output.textures_delta.clear();
        }
        assert!(checked, "后续帧不应重复翻转");
    }

    /// STATE 修改收起菜单中的子项：返回 ACTION_FAILED，选中值不变。
    /// A closed dropdown option refuses state changes and keeps the value.
    #[test]
    fn state_clicked_closed_option_is_refused() {
        let _guard = crate::dmi::session_test_lock()
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let ctx = egui::Context::default();
        crate::ui::design::DesignLanguages::install(&ctx);
        let options = vec!["甲".to_owned(), "乙".to_owned()];
        let mut current = "甲".to_owned();
        let (sender, receiver) = std::sync::mpsc::channel();
        let mut started = false;
        let mut response = String::new();
        for _frame in 0..30 {
            let mut done = false;
            let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
                let _ = crate::ui::DMISelect::new("sc_sel", &mut current, &options)
                    .dmi_name("case_sc_select")
                    .individual_ids()
                    .show(ui);
                step_sessions();
                if !started && let Some(parent) = id::id_by_name("case_sc_select") {
                    let child = parent.child(2).unwrap();
                    start_state(
                        &command_for(
                            child,
                            &[("clicked", Value::from(true))],
                            DMIComplexity::Complex,
                        ),
                        sender.clone(),
                    );
                    started = true;
                }
                if let Ok(text) = receiver.try_recv() {
                    response = text;
                    done = true;
                }
            });
            output.textures_delta.clear();
            if done {
                break;
            }
        }
        assert!(response.contains("ACTION_FAILED"), "{response}");
        assert!(response.contains("closed dropdown menu"), "{response}");
        assert_eq!(current, "甲", "收起菜单中的子项不得被修改");
    }

    /// 分组下拉的 `current` 同样命中组内选项：直接写绑定，不碰弹出层。
    /// Grouped select: STATE `current` matches grouped options directly.
    #[test]
    fn grouped_select_current_matches_group_options() {
        let _guard = crate::dmi::session_test_lock()
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let ctx = egui::Context::default();
        crate::ui::design::DesignLanguages::install(&ctx);
        static GROUPS: &[(&str, &[&str])] = &[("画面", &["鲜亮", "柔和"]), ("声音", &["清亮"])];
        let mut chosen: &'static str = "鲜亮";
        let (sender, receiver) = std::sync::mpsc::channel();
        let mut started = false;
        let mut response = String::new();
        for _frame in 0..30 {
            let mut done = false;
            let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
                let _ = crate::ui::DMISelect::grouped("sc_grp", &mut chosen, GROUPS)
                    .dmi_name("case_grp_current")
                    .show(ui);
                step_sessions();
                if !started && let Some(parent) = id::id_by_name("case_grp_current") {
                    start_state(
                        &command_for(
                            parent,
                            &[("current", Value::from("清亮"))],
                            DMIComplexity::Standard,
                        ),
                        sender.clone(),
                    );
                    started = true;
                }
                if let Ok(text) = receiver.try_recv() {
                    response = text;
                    done = true;
                }
            });
            output.textures_delta.clear();
            if done {
                break;
            }
        }
        assert_eq!(response, "{\"result\":\"OK\"}");
        assert_eq!(chosen, "清亮", "组内选项应可直接写绑定值");
    }

    /// STATE 给单选组父编号发 current 参数：不必知道成员编号也能切换整组选中项。
    /// STATE `current` on a radio-group parent switches the selection.
    #[test]
    fn radio_group_parent_current_switches_member() {
        let _guard = crate::dmi::session_test_lock()
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let ctx = egui::Context::default();
        crate::ui::design::DesignLanguages::install(&ctx);
        let mut selected = "甲".to_owned();
        let (sender, receiver) = std::sync::mpsc::channel();
        let mut started = false;
        let mut response = String::new();
        for _frame in 0..30 {
            let mut done = false;
            let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
                for option in ["甲", "乙", "丙"] {
                    let update =
                        crate::ui::DMIRadio::in_group("case_parent_radio", &mut selected, option)
                            .show(ui);
                    if update.clicked {
                        selected = option.to_owned();
                    }
                }
                step_sessions();
                if !started && let Some(parent) = id::id_by_name("case_parent_radio") {
                    start_state(
                        &command_for(
                            parent,
                            &[("current", Value::from("丙"))],
                            DMIComplexity::Standard,
                        ),
                        sender.clone(),
                    );
                    started = true;
                }
                if let Ok(text) = receiver.try_recv() {
                    response = text;
                    done = true;
                }
            });
            output.textures_delta.clear();
            if done {
                break;
            }
        }
        assert_eq!(response, "{\"result\":\"OK\"}");
        // 收到成功应答后，点选可能还要一帧才生效，继续绘制确认。
        // The pick may need one more frame after the reply.
        for _frame in 0..3 {
            let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
                for option in ["甲", "乙", "丙"] {
                    let update =
                        crate::ui::DMIRadio::in_group("case_parent_radio", &mut selected, option)
                            .show(ui);
                    if update.clicked {
                        selected = option.to_owned();
                    }
                }
                step_sessions();
            });
            output.textures_delta.clear();
        }
        assert_eq!(selected, "丙", "父编号的 current 应完成整组切换");
    }

    /// 单选组父编号的非法 current 在原因中列出全部成员标签。
    /// An invalid group current lists every member label.
    #[test]
    fn radio_group_invalid_current_lists_members() {
        let _guard = crate::dmi::session_test_lock()
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let ctx = egui::Context::default();
        crate::ui::design::DesignLanguages::install(&ctx);
        let mut selected = "甲".to_owned();
        let (sender, receiver) = std::sync::mpsc::channel();
        let mut started = false;
        let mut response = String::new();
        for _frame in 0..30 {
            let mut done = false;
            let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
                for option in ["甲", "乙", "丙"] {
                    let _ = crate::ui::DMIRadio::in_group(
                        "case_bad_group_radio",
                        &mut selected,
                        option,
                    )
                    .show(ui);
                }
                step_sessions();
                if !started && let Some(parent) = id::id_by_name("case_bad_group_radio") {
                    start_state(
                        &command_for(
                            parent,
                            &[("current", Value::from("不存在"))],
                            DMIComplexity::Complex,
                        ),
                        sender.clone(),
                    );
                    started = true;
                }
                if let Ok(text) = receiver.try_recv() {
                    response = text;
                    done = true;
                }
            });
            output.textures_delta.clear();
            if done {
                break;
            }
        }
        assert!(response.contains("ARGUMENT_INVALID"), "{response}");
        assert!(response.contains("甲"), "{response}");
        assert!(response.contains("乙"), "{response}");
        assert!(response.contains("丙"), "{response}");
        assert_eq!(selected, "甲", "非法 current 不得写入");
    }

    /// 下拉的 current 必须与选项一致，否则 ARGUMENT_INVALID 且不写入。
    /// Select current must match an option or nothing is written.
    #[test]
    fn state_current_must_match_option() {
        let _guard = crate::dmi::session_test_lock()
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let ctx = egui::Context::default();
        crate::ui::design::DesignLanguages::install(&ctx);
        let options = vec!["甲".to_owned(), "乙".to_owned()];
        let mut current = "甲".to_owned();
        let (sender, receiver) = std::sync::mpsc::channel();
        let mut started = false;
        let mut response = String::new();
        for _frame in 0..30 {
            let mut done = false;
            let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
                let _ = crate::ui::DMISelect::new("st_sel", &mut current, &options)
                    .dmi_name("case_state_select")
                    .show(ui);
                step_sessions();
                if !started && let Some(target) = id::id_by_name("case_state_select") {
                    start_state(
                        &command_for(
                            target,
                            &[("current", Value::from("不存在"))],
                            DMIComplexity::Complex,
                        ),
                        sender.clone(),
                    );
                    started = true;
                }
                if let Ok(text) = receiver.try_recv() {
                    response = text;
                    done = true;
                }
            });
            output.textures_delta.clear();
            if done {
                break;
            }
        }
        assert!(response.contains("ARGUMENT_INVALID"), "{response}");
        assert!(response.contains("甲"), "{response}");
        assert!(response.contains("乙"), "{response}");
        assert_eq!(current, "甲", "校验失败时不得写入任何数据");
    }
}
