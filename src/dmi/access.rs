//! Access 会话：沿功能链投递虚拟动作，跨帧模拟人类操作触及目标组件。
//! Access sessions: post virtual actions along the capability chain, per frame.

use crate::dmi::call::{
    DMICommand, DMIComplexity, TARGET_ID_INVALID, fail_response, fail_response_dynamic,
};
use crate::dmi::observe;
use crate::ui::UIEntry;
use crate::ui::id::{self, DMIId};
use egui::{Context, Id};
use std::collections::HashMap;
use std::sync::mpsc::Sender;
use std::sync::{Mutex, OnceLock};

/// 单个会话允许的累计重试帧数（约一秒）。 / Retry budget in frames per session.
const ACCESS_RETRY_BUDGET: u32 = 60;
/// 投递揭示动作后等待生效的帧数。 / Frames to wait after a reveal action.
const ACCESS_SETTLE_FRAMES: u32 = 2;
/// 最终触及后等待生效的帧数，完成时读取的正是点击生效那一帧的快照。
/// Frames after the final touch, so the reply reads the click frame.
const ACCESS_FINAL_SETTLE_FRAMES: u32 = 1;

/// 一次虚拟动作，对应一种 `UIEntry` 触及方式。
/// One virtual action, mirroring one touch method.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DMIAction {
    /// 左键点击。 / Primary click.
    Click,
    /// 右键点击。 / Secondary click.
    RightClick,
    /// 中键点击。 / Middle click.
    MiddleClick,
    /// 双击。 / Double click.
    DoubleClick,
    /// 悬停。 / Hover.
    Hover,
    /// 请求键盘焦点。 / Request keyboard focus.
    Focus,
}

/// 把触及方式翻译成虚拟动作；拖拽与按键本阶段不支持，返回 None。
/// Maps a touch method to an action; drag and key press are unsupported.
fn entry_to_action(entry: UIEntry) -> Option<DMIAction> {
    match entry {
        UIEntry::LeftClick => Some(DMIAction::Click),
        UIEntry::RightClick => Some(DMIAction::RightClick),
        UIEntry::CenterClick => Some(DMIAction::MiddleClick),
        UIEntry::DoubleClick => Some(DMIAction::DoubleClick),
        UIEntry::Hover => Some(DMIAction::Hover),
        UIEntry::Focus => Some(DMIAction::Focus),
        UIEntry::Drag | UIEntry::PressKey(_) => None,
    }
}

/// 动作列表中是否包含点击类动作。 / Whether any click-like action is present.
pub fn clicked_by_actions(actions: &[DMIAction]) -> bool {
    actions.iter().any(|action| {
        matches!(
            action,
            DMIAction::Click | DMIAction::RightClick | DMIAction::MiddleClick | DMIAction::DoubleClick
        )
    })
}

/// 动作列表中是否包含悬停动作。 / Whether a hover action is present.
pub fn hovered_by_actions(actions: &[DMIAction]) -> bool {
    actions.contains(&DMIAction::Hover)
}

/// 动作列表中是否包含焦点请求。 / Whether a focus request is present.
pub fn focus_by_actions(actions: &[DMIAction]) -> bool {
    actions.contains(&DMIAction::Focus)
}

/// 动作队列：egui 身份到待消费动作列表。 / Action queue keyed by egui id.
static ACTION_QUEUE: OnceLock<Mutex<HashMap<Id, Vec<DMIAction>>>> = OnceLock::new();

/// 向某个 egui 身份投递一个虚拟动作（会话调用）。
/// Posts one virtual action to an egui id.
pub fn post_action(egui_id: Id, action: DMIAction) {
    let queue = ACTION_QUEUE.get_or_init(|| Mutex::new(HashMap::new()));
    let mut guard = queue.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    guard.entry(egui_id).or_default().push(action);
}

/// 组件在 `show()` 中取走发给自己的全部动作，读取即消费。
/// Widgets drain their actions inside show(); reading consumes.
pub fn take_actions(egui_id: Id) -> Vec<DMIAction> {
    let queue = ACTION_QUEUE.get_or_init(|| Mutex::new(HashMap::new()));
    let mut guard = queue.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    guard.remove(&egui_id).unwrap_or_default()
}

/// 一个进行中的 Access 会话：路径、进度与回执通道。
/// One running session: id path, progress state, reply channel.
struct AccessSession {
    /// 根到目标的完整编号路径。 / Full id path from root to target.
    path: Vec<DMIId>,
    /// 本步动作剩余等待帧数。 / Frames left before the posted action settles.
    wait_frames: u32,
    /// 累计重试帧数。 / Accumulated retry frames.
    retry_frames: u32,
    /// 目标是否已被最终触及。 / Whether the final touch was posted.
    touched: bool,
    /// 原始命令（用于组装应答）。 / Stored command for response assembly.
    command: DMICommand,
    /// 结果回执通道。 / Reply channel for the final response.
    reply: Sender<String>,
}

/// 会话表。 / The session list.
static SESSIONS: OnceLock<Mutex<Vec<AccessSession>>> = OnceLock::new();

/// 由目标编号构造完整路径：`5.1.2` 得到 `5`、`5.1`、`5.1.2`。
/// Builds the id path: 5.1.2 yields 5, 5.1, 5.1.2.
fn build_path(target: DMIId) -> Vec<DMIId> {
    let mut path = Vec::with_capacity(target.depth as usize + 1);
    path.push(DMIId::new(target.major));
    for depth in 1..=target.depth as usize {
        let mut node = target;
        node.depth = depth as u8;
        for extra in depth..crate::ui::id::DMI_MAX_DEPTH {
            node.minors[extra] = 0;
        }
        path.push(node);
    }
    path
}

/// 功能缺失的应答文案（建议中带具体编号）。 / FUNCTION_NOT_FOUND response text.
fn function_not_found(target: DMIId, complexity: DMIComplexity) -> String {
    fail_response_dynamic(
        "Function not found.".to_owned(),
        "FUNCTION_NOT_FOUND",
        format!("Rewrite the function of widget {}.", target),
        complexity,
    )
}

/// 操作过程失败的应答文案（描述中带具体编号）。 / MANIPULATION_FAILED response text.
fn manipulation_failed(target: DMIId, complexity: DMIComplexity) -> String {
    fail_response_dynamic(
        format!("Failed to manipulate {} widget.", target),
        "MANIPULATION_FAILED",
        "Try again later and check whether 'target id' is filled in accurately.".to_owned(),
        complexity,
    )
}

/// 校验请求并返回错误应答字符串；返回 None 表示可以开始会话。
/// Validates the request; None means the session may start.
fn validate(command: &DMICommand) -> Option<String> {
    let records = id::list_id();
    let path = build_path(command.target_id);
    let root_exists = records.iter().any(|record| record.id == path[0]);
    if !root_exists {
        return Some(fail_response(&TARGET_ID_INVALID, command.complexity));
    }
    // 已登记的链上环节：上级功能名必须能在上级功能映射里解析到。
    // Registered chain nodes must resolve their parent function name.
    for index in 1..path.len() {
        let Some(child) = records.iter().find(|record| record.id == path[index]) else {
            continue;
        };
        let Some(parent) = records.iter().find(|record| record.id == path[index - 1]) else {
            continue;
        };
        let Some((_, entries)) =
            parent.function.iter().find(|(name, _)| *name == child.parent.1)
        else {
            return Some(function_not_found(child.id, command.complexity));
        };
        let _ = entries;
    }
    // 目标已登记时：功能映射不能为空，首个动作必须受支持。
    if let Some(target) = records.iter().find(|record| record.id == command.target_id) {
        if target.function.is_empty() {
            return Some(function_not_found(target.id, command.complexity));
        }
        if entry_to_action(target.function[0].1[0]).is_none() {
            return Some(manipulation_failed(target.id, command.complexity));
        }
    }
    None
}

/// 启动 Access 会话。校验失败时：有回执通道就直接送回错误，
/// 无回执通道（同步调用）则把错误字符串返回给调用者。
/// Starts a session; errors go to the reply channel or back to the caller.
pub fn start_access(command: &DMICommand, reply: Option<Sender<String>>) -> Option<String> {
    if let Some(error) = validate(command) {
        if let Some(sender) = reply {
            let _ = sender.send(error);
            return None;
        }
        return Some(error);
    }
    let Some(sender) = reply else {
        return Some(fail_response(&TARGET_ID_INVALID, command.complexity));
    };
    let session = AccessSession {
        path: build_path(command.target_id),
        wait_frames: 0,
        retry_frames: 0,
        touched: false,
        command: command.clone(),
        reply: sender,
    };
    let sessions = SESSIONS.get_or_init(|| Mutex::new(Vec::new()));
    sessions
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .push(session);
    None
}

/// 节点本帧是否可用：有 egui 身份定位且有状态记录。
/// True when the node has a fresh location and observation.
fn node_present(target: DMIId) -> bool {
    id::locate(target).is_some() && observe::snapshot_of(target).is_some()
}

/// 解析揭示某子节点应在父组件上执行的动作。
/// Resolves which action on the parent reveals the child node.
fn reveal_action(
    records: &[id::DMIRecord],
    parent: DMIId,
    child: DMIId,
    complexity: DMIComplexity,
) -> Result<DMIAction, String> {
    let child_record = records.iter().find(|record| record.id == child);
    let Some(child_record) = child_record else {
        // 子节点尚未登记：默认点击父组件揭示（下拉展开等场景）。
        // Unregistered child: a plain click on the parent reveals it.
        return Ok(DMIAction::Click);
    };
    let parent_record = records.iter().find(|record| record.id == parent);
    let Some(entry_list) = parent_record
        .and_then(|record| record.function.iter().find(|(name, _)| *name == child_record.parent.1))
        .map(|(_, entries)| entries)
    else {
        return Err(function_not_found(child, complexity));
    };
    entry_list
        .first()
        .and_then(|entry| entry_to_action(*entry))
        .ok_or_else(|| manipulation_failed(child, complexity))
}

/// 每帧绘制结束时推进全部会话。
/// Advances every session at frame end, called from console pump.
pub fn step_sessions(ctx: &Context) {
    let sessions = SESSIONS.get_or_init(|| Mutex::new(Vec::new()));
    let mut guard = sessions.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    let mut index = 0;
    while index < guard.len() {
        let outcome = advance_one(&mut guard[index]);
        match outcome {
            StepOutcome::Continue => index += 1,
            StepOutcome::Finish(response) => {
                let session = guard.remove(index);
                let _ = session.reply.send(response);
            }
        }
        ctx.request_repaint();
    }
}

/// 单会话单帧推进的结果。 / Outcome of advancing one session by one frame.
enum StepOutcome {
    /// 继续等待后续帧。 / Keep waiting for more frames.
    Continue,
    /// 会话结束，附带最终应答。 / Session finished with this response.
    Finish(String),
}

/// 推进一个会话：等待、揭示、最终触及、组装应答。
/// Advances one session: settle, reveal, final touch, assemble.
fn advance_one(session: &mut AccessSession) -> StepOutcome {
    let complexity = session.command.complexity;
    if session.wait_frames > 0 {
        session.wait_frames -= 1;
        if session.wait_frames == 0 && session.touched {
            return StepOutcome::Finish(crate::dmi::interface::status_response(&session.command));
        }
        return StepOutcome::Continue;
    }
    let records = id::list_id();
    // 找到第一个尚未出现的节点，需要在其父组件上执行揭示动作。
    // Find the first missing node; reveal it by acting on its parent.
    let mut reveal_index: Option<usize> = None;
    for node_index in 1..session.path.len() {
        if !node_present(session.path[node_index]) {
            reveal_index = Some(node_index);
            break;
        }
    }
    let mut final_step = false;
    let (actor_id, action) = match reveal_index {
        Some(node_index) => {
            let parent = session.path[node_index - 1];
            match reveal_action(&records, parent, session.path[node_index], complexity) {
                Ok(action) => (parent, action),
                Err(error) => return StepOutcome::Finish(error),
            }
        }
        None => {
            // 全链就绪：对目标执行其功能表首个动作（最终触及）。
            // All nodes ready: post the final touch on the target itself.
            let target = *session.path.last().unwrap_or(&session.path[0]);
            if session.touched {
                return StepOutcome::Finish(crate::dmi::interface::status_response(
                    &session.command,
                ));
            }
            let Some(target_record) = records.iter().find(|record| record.id == target) else {
                return StepOutcome::Finish(function_not_found(target, complexity));
            };
            let Some(entry_list) = target_record.function.first() else {
                return StepOutcome::Finish(function_not_found(target, complexity));
            };
            let Some(action) = entry_list.1.first().and_then(|entry| entry_to_action(*entry)) else {
                return StepOutcome::Finish(manipulation_failed(target, complexity));
            };
            session.touched = true;
            final_step = true;
            (target, action)
        }
    };
    // 操作对象必须本帧在场，否则计入重试预算。
    // The actor must be present this frame, otherwise retry.
    let Some(egui_id) = id::locate(actor_id) else {
        session.retry_frames += 1;
        if session.retry_frames > ACCESS_RETRY_BUDGET {
            return StepOutcome::Finish(manipulation_failed(session.path[0], complexity));
        }
        return StepOutcome::Continue;
    };
    if observe::snapshot_of(actor_id).is_none() {
        session.retry_frames += 1;
        if session.retry_frames > ACCESS_RETRY_BUDGET {
            return StepOutcome::Finish(manipulation_failed(actor_id, complexity));
        }
        return StepOutcome::Continue;
    }
    post_action(egui_id, action);
    session.wait_frames = if final_step {
        ACCESS_FINAL_SETTLE_FRAMES
    } else {
        ACCESS_SETTLE_FRAMES
    };
    StepOutcome::Continue
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dmi::call::DMIRequestType;

    /// 动作队列投递后取走即清空，未投递返回空列表。
    /// Posted actions drain on take; unknown ids return empty lists.
    #[test]
    fn action_queue_roundtrip() {
        let probe_id = Id::NULL.with("queue_probe");
        assert!(take_actions(probe_id).is_empty());
        post_action(probe_id, DMIAction::Click);
        post_action(probe_id, DMIAction::Hover);
        let actions = take_actions(probe_id);
        assert_eq!(actions, vec![DMIAction::Click, DMIAction::Hover]);
        assert!(take_actions(probe_id).is_empty());
        assert!(clicked_by_actions(&[DMIAction::DoubleClick]));
        assert!(!clicked_by_actions(&[DMIAction::Hover]));
    }

    /// 路径构造：5.1.2 展开为 5、5.1、5.1.2 三段。
    /// Path building splits 5.1.2 into 5, 5.1, 5.1.2.
    #[test]
    fn build_path_splits_id_segments() {
        let target = DMIId::new(5).child(1).unwrap().child(2).unwrap();
        let path = build_path(target);
        assert_eq!(path.len(), 3);
        assert_eq!(path[0], DMIId::new(5));
        assert_eq!(path[1], DMIId::new(5).child(1).unwrap());
        assert_eq!(path[2], target);
    }

    /// 完整会话：虚拟展开下拉、点选第二项、送回与 OBSERVATION 同格式应答。
    /// Full session: opens the select, picks the second option, answers.
    #[test]
    fn access_session_reveals_and_picks_option() {
        use crate::dmi::call;
        let ctx = Context::default();
        crate::ui::design::DesignLanguages::install(&ctx);
        let mut current = "甲".to_owned();
        let options = vec!["甲".to_owned(), "乙".to_owned()];
        let (sender, receiver) = std::sync::mpsc::channel();
        let mut started = false;
        let mut final_response = String::new();
        for _frame in 0..40 {
            let mut finished = false;
            let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
                let _ = crate::ui::DMISelect::new("acc_flow", &mut current, &options)
                    .dmi_name("case_acc_flow")
                    .individual_ids()
                    .show(ui);
                step_sessions(ui.ctx());
                if !started {
                    let records = id::list_id();
                    if let Some(record) = records
                        .iter()
                        .find(|record| record.name == "case_acc_flow")
                    {
                        let command_text = format!(
                            "{{\"request_type\":\"ACCESS\",\"interface\":\"check_widget_status\",\"target_id\":\"{}.2\",\"complexity\":\"standard\"}}",
                            record.id.major
                        );
                        call::execute(&command_text, sender.clone());
                        started = true;
                    }
                }
                if let Ok(response) = receiver.try_recv() {
                    final_response = response;
                    finished = true;
                }
            });
            // 测试直接驱动 run_ui，需按提示清空纹理增量后再丢弃输出。
            // Direct run_ui driving requires clearing texture deltas.
            output.textures_delta.clear();
            if finished {
                break;
            }
        }
        assert!(started, "会话应已启动");
        assert_eq!(current, "乙", "虚拟点选应写回绑定值");
        assert!(
            final_response.contains("\"result\":\"OK\""),
            "{final_response}"
        );
        assert!(
            final_response.contains("\"widget_name\":\"case_acc_flow_乙\""),
            "{final_response}"
        );
    }

    /// 校验拒绝：根编号不存在、目标功能表为空、功能含不支持的触及方式。
    /// Validation rejects unknown roots, empty maps, unsupported methods.
    #[test]
    fn validate_rejects_bad_requests() {
        let command = DMICommand {
            request_type: DMIRequestType::Access,
            interface: "check_widget_status".to_owned(),
            target_id: DMIId::new(424_242),
            complexity: DMIComplexity::Standard,
        };
        let error = start_access(&command, None).expect("不存在的根编号应报错");
        assert!(error.contains("TARGET_ID_INVALID"), "{error}");

        let named = id::allocate(
            Id::NULL.with("acc_empty"),
            id::DMIWidgetKind::Button,
            "case_acc_empty_function",
            &[],
        );
        let command = DMICommand {
            request_type: DMIRequestType::Access,
            interface: "check_widget_status".to_owned(),
            target_id: named,
            complexity: DMIComplexity::Standard,
        };
        let error = start_access(&command, None).expect("空功能表应报错");
        assert!(error.contains("FUNCTION_NOT_FOUND"), "{error}");

        let unsupported = id::allocate(
            Id::NULL.with("acc_press"),
            id::DMIWidgetKind::Button,
            "case_acc_press",
            &[("type", &[UIEntry::PressKey(egui::Key::Space)])],
        );
        let command = DMICommand {
            request_type: DMIRequestType::Access,
            interface: "check_widget_status".to_owned(),
            target_id: unsupported,
            complexity: DMIComplexity::Standard,
        };
        let error = start_access(&command, None).expect("不支持的触及方式应报错");
        assert!(error.contains("MANIPULATION_FAILED"), "{error}");
    }
}
