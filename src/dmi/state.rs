//! State 请求处理：等待表、参数校验、写入分派与超时。
//! State requests: pending table, validation, apply routing, timeouts.

use crate::dmi::call::{
    DMICommand, DMIComplexity, TARGET_ID_INVALID, fail_response, fail_response_dynamic,
    ok_response,
};
use crate::dmi::widgets;
use crate::ui::id::{self, DMIId};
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

/// 可修改参数的一项定义。 / One writable argument definition.
#[derive(Debug, Clone, Copy)]
pub struct DMIStateArgument {
    /// 参数名。 / Argument name.
    pub name: &'static str,
    /// 期望的 JSON 值类型。 / Expected JSON value type.
    pub value_type: &'static str,
    /// 允许修改的最低档位。 / Lowest complexity that allows the write.
    pub minimum_complexity: DMIComplexity,
    /// 写入去处。 / Where the value is applied.
    pub apply: DMIStateApply,
}

const fn argument(
    name: &'static str,
    value_type: &'static str,
    minimum_complexity: DMIComplexity,
    apply: DMIStateApply,
) -> DMIStateArgument {
    DMIStateArgument { name, value_type, minimum_complexity, apply }
}

/// 通用参数：可交互性，standard 档起写入覆盖表。
/// Enablement argument, standard tier, stored as override.
pub const ENABLED_ARG: DMIStateArgument =
    argument("enabled", "bool", DMIComplexity::Standard, DMIStateApply::Override);
/// 通用参数：可见性，complex 档写入覆盖表并跳过绘制。
/// Visibility argument, complex tier; hides the widget as well.
pub const VISIBLE_ARG: DMIStateArgument =
    argument("visible", "bool", DMIComplexity::Complex, DMIStateApply::Override);
/// 交互参数：一次点击触发，仅 complex 档，不进覆盖表。
/// One-shot click trigger, complex tier only, never stored.
pub const CLICKED_ARG: DMIStateArgument =
    argument("clicked", "bool", DMIComplexity::Complex, DMIStateApply::Trigger);
/// 交互参数：键盘焦点覆盖，仅 complex 档。
/// Keyboard focus override, complex tier only.
pub const FOCUSED_ARG: DMIStateArgument =
    argument("focused", "bool", DMIComplexity::Complex, DMIStateApply::Override);
/// 交互参数：一次数据变更触发，仅 complex 档。
/// One-shot data-change trigger, complex tier only, never stored.
pub const CHANGED_ARG: DMIStateArgument =
    argument("changed", "bool", DMIComplexity::Complex, DMIStateApply::Trigger);

/// 组件专属参数常量（绑定与覆盖两类文本、四种状态值）。
/// Per-component argument constants for text and state fields.
pub const TEXT_OVERRIDE_ARG: DMIStateArgument =
    argument("widget_text", "string", DMIComplexity::Simple, DMIStateApply::Override);
pub const TEXT_BINDING_ARG: DMIStateArgument =
    argument("widget_text", "string", DMIComplexity::Simple, DMIStateApply::Binding);
pub const CHECKED_ARG: DMIStateArgument =
    argument("checked", "bool", DMIComplexity::Standard, DMIStateApply::Binding);
pub const SELECTED_ARG: DMIStateArgument =
    argument("selected", "bool", DMIComplexity::Standard, DMIStateApply::Override);
pub const CURRENT_ARG: DMIStateArgument =
    argument("current", "string", DMIComplexity::Standard, DMIStateApply::Binding);
pub const VALUE_ARG: DMIStateArgument =
    argument("value", "number", DMIComplexity::Standard, DMIStateApply::Binding);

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
    table.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// 错误应答文案：参数名不在可修改表内。 / ARGUMENT_NOT_FOUND response text.
pub fn argument_not_found(name: &str, target: DMIId, complexity: DMIComplexity) -> String {
    fail_response_dynamic(
        format!("Argument {} not found in widget {}.", name, target),
        "ARGUMENT_NOT_FOUND",
        "Remove this argument and try again.".to_owned(),
        complexity,
    )
}

/// 错误应答文案：参数值类型或取值不合法。 / ARGUMENT_INVALID response text.
pub fn argument_invalid(name: &str, complexity: DMIComplexity) -> String {
    fail_response_dynamic(
        format!("Argument {} invalid.", name),
        "ARGUMENT_INVALID",
        "Check whether this argument matches the widget argument type.".to_owned(),
        complexity,
    )
}

/// 错误应答文案：档位不足以修改该参数。 / STATE_DENIED response text.
pub fn state_denied(name: &str, complexity: DMIComplexity) -> String {
    fail_response_dynamic(
        format!("Argument {} cannot be modified at this complexity.", name),
        "STATE_DENIED",
        "Remove this argument or increase the complexity level.".to_owned(),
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

/// 取走发给该编号的请求并按组件的完整受理表校验（名称、档位、类型）。
/// 校验失败时错误应答已送回，返回 None；成功返回参数与发送端。
/// Drains and validates the request against the widget's full table.
pub fn take_validated(
    target: DMIId,
    accepted: &[DMIStateArgument],
) -> Option<StateRequest> {
    let mut pending = lock_pending();
    let index = pending.iter().position(|session| session.target == target)?;
    let session = pending.remove(index);
    for (name, value) in &session.arguments {
        let Some(argument) = accepted
            .iter()
            .find(|argument| argument.name == name.as_str())
        else {
            let _ = session.reply.send(argument_not_found(name, target, session.complexity));
            return None;
        };
        if argument.minimum_complexity > session.complexity {
            let _ = session.reply.send(state_denied(name, session.complexity));
            return None;
        }
        if !type_matches(argument.value_type, value) {
            let _ = session.reply.send(argument_invalid(name, session.complexity));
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
    let mut applied = AppliedState { bindings: Vec::new(), clicked: false, changed: false };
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

/// 每帧结束时检查超时；超过帧数上限返回 ACTION_FAILED。
/// Times out stale requests once per frame.
pub fn step_sessions() {
    let mut pending = lock_pending();
    let mut index = 0;
    while index < pending.len() {
        pending[index].waited_frames += 1;
        if pending[index].waited_frames > STATE_RETRY_BUDGET {
            let session = pending.remove(index);
            let _ = session.reply.send(fail_response_dynamic(
                format!("Failed to manipulate {} widget.", session.target),
                "ACTION_FAILED",
                "Try again later and check whether 'target id' is filled in accurately."
                    .to_owned(),
                session.complexity,
            ));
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
    fn command_for(
        target: DMIId,
        args: &[(&str, Value)],
        tier: DMIComplexity,
    ) -> DMICommand {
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

    /// 校验矩阵：未知参数名、类型不符、档位不足分别命中专属错误码。
    /// Validation matrix: unknown name, wrong type, insufficient tier.
    #[test]
    fn validation_matrix() {
        let _guard = crate::dmi::session_test_lock()
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let target = register_checkbox("vm_a", "case_vm_check");
        let (sender, receiver) = std::sync::mpsc::channel();
        start_state(
            &command_for(target, &[("nope", Value::from(1))], DMIComplexity::Standard),
            sender,
        );
        assert!(take_validated(target, &[CHECKED_ARG]).is_none());
        assert!(receiver.recv().unwrap().contains("ARGUMENT_NOT_FOUND"));

        let (sender, receiver) = std::sync::mpsc::channel();
        start_state(
            &command_for(target, &[("checked", Value::from("yes"))], DMIComplexity::Standard),
            sender,
        );
        assert!(take_validated(target, &[CHECKED_ARG]).is_none());
        assert!(receiver.recv().unwrap().contains("ARGUMENT_INVALID"));

        let (sender, receiver) = std::sync::mpsc::channel();
        start_state(
            &command_for(target, &[("checked", Value::from(true))], DMIComplexity::Simple),
            sender,
        );
        assert!(take_validated(target, &[CHECKED_ARG]).is_none());
        // simple 档的失败应答带 result 与 error_code，不输出原因与建议。
        // Simple-tier failures carry result and error_code only.
        assert_eq!(
            receiver.recv().unwrap(),
            "{\"result\":\"FAILED\",\"error_code\":\"STATE_DENIED\"}"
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
            &command_for(target, &[("checked", Value::from(true))], DMIComplexity::Standard),
            sender,
        );
        for _frame in 0..=61 {
            step_sessions();
        }
        assert!(receiver.recv().unwrap().contains("ACTION_FAILED"));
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
                if !started
                    && let Some(target) = id::id_by_name("case_state_check")
                    {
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
            matches!(snapshot.basics, observe::DMIBasics::Checkbox { checked: true, .. }),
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
                if !started
                    && let Some(target) = id::id_by_name("case_trigger_button")
                    {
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
                if !started
                    && let Some(target) = id::id_by_name("case_click_checkbox")
                {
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

    /// STATE 触发关闭状态下拉子项的 clicked：直接点选写回，返回值携带子项编号。
    /// STATE clicked picks a closed option; the update carries the child id.
    #[test]
    fn state_clicked_picks_closed_option() {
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
        let mut picked_id = String::new();
        for _frame in 0..30 {
            let mut done = false;
            let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
                let update = crate::ui::DMISelect::new("sc_sel", &mut current, &options)
                    .dmi_name("case_sc_select")
                    .individual_ids()
                    .show(ui);
                if update.changed {
                    picked_id = update.id.to_string();
                }
                step_sessions();
                if !started
                    && let Some(parent) = id::id_by_name("case_sc_select")
                {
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
        assert_eq!(response, "{\"result\":\"OK\"}");
        assert_eq!(current, "乙", "关闭状态下也应完成点选");
        assert!(picked_id.ends_with(".2"), "返回值应携带子项编号：{picked_id}");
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
                if !started
                    && let Some(parent) = id::id_by_name("case_grp_current")
                {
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
                if !started
                    && let Some(parent) = id::id_by_name("case_parent_radio")
                {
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
                if !started
                    && let Some(target) = id::id_by_name("case_state_select")
                    {
                        start_state(
                            &command_for(
                                target,
                                &[("current", Value::from("不存在"))],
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
        assert!(response.contains("ARGUMENT_INVALID"), "{response}");
        assert_eq!(current, "甲", "校验失败时不得写入任何数据");
    }
}
