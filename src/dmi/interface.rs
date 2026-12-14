//! 各接口具体实现区：当前收录示例接口 greet，后续接口在本文件分区追加。
//! Interface implementations: the sample greet; append more per section.

use crate::dmi::call::{
    DMICommand, DMIComplexity, DMIRequestType, REQUEST_TYPE_UNSUPPORTED, TARGET_ID_INVALID,
    TARGET_ID_MISMATCH, fail_response, fail_response_dynamic, ok_response,
};
use crate::dmi::observe;
use crate::dmi::widgets;
use crate::ui::id::{self, DMIId, DMIRecord, DMIWidgetKind};
use serde_json::{Map, Value};

/// greet 的 OBSERVATION 实现：系统级欢迎与自检信息，target_id 固定 0 号。
/// greet handler: system-level hello and self-check info on target id zero.
/// 先检查请求类型和目标编号，再按详细等级组装返回内容。
/// Checks the request kind and target first, then assembles by tier.
pub fn greet(command: &DMICommand) -> String {
    if command.request_type != DMIRequestType::Observation {
        return fail_response(&REQUEST_TYPE_UNSUPPORTED, command.complexity);
    }
    if !command.target_id.is_system() {
        return fail_response(&TARGET_ID_MISMATCH, command.complexity);
    }
    let greet_text = match command.complexity {
        DMIComplexity::Simple => "hello.",
        DMIComplexity::Standard => "hello, egui.",
        DMIComplexity::Complex => "hello, egui-dmi.",
    };
    let mut pairs = vec![(
        "greet_text".to_owned(),
        Value::String(greet_text.to_owned()),
    )];
    if command.complexity >= DMIComplexity::Standard {
        pairs.push((
            "project_name".to_owned(),
            Value::String(env!("CARGO_PKG_NAME").to_owned()),
        ));
    }
    if command.complexity >= DMIComplexity::Complex {
        pairs.push((
            "dependencies".to_owned(),
            Value::String("egui 0.38.0".to_owned()),
        ));
    }
    ok_response(pairs)
}

/// 列出已登记组件；simple 给编号、名称与类型，standard 加文本，complex 加父编号。
/// Lists widgets: simple gives id/name/type, standard adds text, complex adds parent.
/// 仅 OBSERVATION 类型、仅系统 0 号；三个档都返回 widgets 数组。
/// Observation on the system id only; every tier returns a widgets array.
pub fn list_widgets(command: &DMICommand) -> String {
    if command.request_type != DMIRequestType::Observation {
        return fail_response(&REQUEST_TYPE_UNSUPPORTED, command.complexity);
    }
    if !command.target_id.is_system() {
        return fail_response(&TARGET_ID_MISMATCH, command.complexity);
    }
    let records = crate::ui::id::list_id();
    let items: Vec<Value> = records
        .iter()
        .map(|record| {
            let mut object = Map::new();
            object.insert("id".to_owned(), Value::String(record.id.to_string()));
            object.insert("name".to_owned(), Value::String(record.name.clone()));
            object.insert(
                "type".to_owned(),
                Value::String(record.kind.as_str().to_owned()),
            );
            if command.complexity >= DMIComplexity::Standard {
                let text = observe::snapshot_of(record.id)
                    .map(|snapshot| snapshot.basics.widget_text())
                    .unwrap_or_default();
                object.insert("widget_text".to_owned(), Value::String(text));
            }
            if command.complexity >= DMIComplexity::Complex {
                object.insert(
                    "parent".to_owned(),
                    Value::String(record.parent.to_string()),
                );
            }
            Value::Object(object)
        })
        .collect();
    ok_response(vec![("widgets".to_owned(), Value::Array(items))])
}

/// 读取组件当前状态的接口，按三个详细等级返回不同内容。
/// Observation handler for check_widget_status, three detail tiers.
/// 依次检查请求类型、注册表记录、状态记录，缺失都返回 TARGET_ID_INVALID。
/// Checks request kind, registry record, then the stored widget state.
pub fn check_widget_status(command: &DMICommand) -> String {
    if command.request_type != DMIRequestType::Observation {
        return fail_response(&REQUEST_TYPE_UNSUPPORTED, command.complexity);
    }
    status_response(command)
}

/// 按三个详细等级组装组件状态应答，只服务 OBSERVATION 请求。
/// simple 含注册表四元组与 widget_text，standard 追加类型状态，
/// complex 再追加可用、可见与交互标志。
/// Status assembly for OBSERVATION requests across the three tiers.
pub fn status_response(command: &DMICommand) -> String {
    let records = crate::ui::id::list_id();
    let Some(record) = records.iter().find(|record| record.id == command.target_id) else {
        return fail_response(&TARGET_ID_INVALID, command.complexity);
    };
    let Some(snapshot) = observe::snapshot_of(command.target_id) else {
        return fail_response_dynamic(
            format!(
                "Target id {} invalid: the widget has not been drawn yet.",
                command.target_id
            ),
            "TARGET_ID_INVALID",
            format!(
                "Open the screen that contains widget {}, wait one frame, then retry.",
                command.target_id
            ),
            command.complexity,
        );
    };
    let mut pairs = vec![
        ("widget_id".to_owned(), Value::String(record.id.to_string())),
        ("widget_name".to_owned(), Value::String(record.name.clone())),
        (
            "widget_type".to_owned(),
            Value::String(record.kind.as_str().to_owned()),
        ),
        (
            "parent".to_owned(),
            Value::String(record.parent.to_string()),
        ),
        (
            "widget_text".to_owned(),
            Value::String(snapshot.basics.widget_text()),
        ),
    ];
    if command.complexity >= DMIComplexity::Standard {
        // 基本信息按组件类型追加：状态字段与候选、范围一并输出。
        // Type-specific state fields join the standard tier.
        match &snapshot.basics {
            crate::dmi::observe::DMIBasics::Checkbox { checked, .. } => {
                pairs.push(("checked".to_owned(), Value::Bool(*checked)));
            }
            crate::dmi::observe::DMIBasics::Radio { selected, .. } => {
                pairs.push(("selected".to_owned(), Value::Bool(*selected)));
            }
            crate::dmi::observe::DMIBasics::Select { current, options } => {
                pairs.push(("current".to_owned(), Value::String(current.clone())));
                pairs.push((
                    "options".to_owned(),
                    Value::Array(options.iter().cloned().map(Value::String).collect()),
                ));
            }
            crate::dmi::observe::DMIBasics::Slider {
                value,
                minimum,
                maximum,
                ..
            } => {
                pairs.push(("value".to_owned(), Value::from(*value)));
                pairs.push(("minimum".to_owned(), Value::from(*minimum)));
                pairs.push(("maximum".to_owned(), Value::from(*maximum)));
            }
            _ => {}
        }
    }
    if command.complexity >= DMIComplexity::Complex {
        pairs.push(("enabled".to_owned(), Value::Bool(snapshot.flags.enabled)));
        pairs.push(("visible".to_owned(), Value::Bool(snapshot.visible)));
        pairs.push(("clicked".to_owned(), Value::Bool(snapshot.flags.clicked)));
        pairs.push(("focused".to_owned(), Value::Bool(snapshot.flags.focused)));
        pairs.push(("changed".to_owned(), Value::Bool(snapshot.flags.changed)));
    }
    ok_response(pairs)
}

// ============================================================================
// 可见性切换 Visibility switch
// ============================================================================

/// 切换目标组件自身的 visible 参数：显示的隐藏起来，隐藏的显示出来。
/// Toggles the target widget's own visible flag and replies at once.
pub fn switch_widget_visibility(command: &DMICommand) -> String {
    if command.request_type != DMIRequestType::State {
        return fail_response(&REQUEST_TYPE_UNSUPPORTED, command.complexity);
    }
    let records = id::list_id();
    let Some(record) = records.iter().find(|record| record.id == command.target_id) else {
        return fail_response(&TARGET_ID_INVALID, command.complexity);
    };
    if let Some((argument, _)) = command.arguments.iter().next() {
        return fail_response_dynamic(
            format!("Interface switch_widget_visibility does not accept argument \"{argument}\"."),
            "ARGUMENT_NOT_FOUND",
            format!(
                "Remove \"{argument}\" and send only request_type, interface, target_id and complexity."
            ),
            command.complexity,
        );
    }
    // 单选组成员与下拉组头跟随上级可见性，需要改对它们的上级调用。
    // Radio members and dropdown headers inherit visibility from a parent.
    if let Some(alternative) = visibility_parent(record, &records) {
        return fail_response_dynamic(
            format!(
                "Widget {} \"{}\" does not have an independent visible parameter.",
                record.id, record.name
            ),
            "ACTION_FAILED",
            format!("Call switch_widget_visibility on widget {alternative} instead."),
            command.complexity,
        );
    }
    let current = widgets::bool_override(record.id, "visible").unwrap_or(true);
    widgets::set_override(record.id, "visible", Value::Bool(!current));
    ok_response(Vec::new())
}

/// 找出没有独立可见性时应当改动的上级编号；有独立可见性时返回 None。
/// Returns the parent to target when visibility is inherited.
fn visibility_parent(record: &DMIRecord, records: &[DMIRecord]) -> Option<DMIId> {
    if record.kind == DMIWidgetKind::Radio && !record.parent.is_system() {
        return Some(record.parent);
    }
    if record.kind == DMIWidgetKind::Select
        && !record.parent.is_system()
        && records.iter().any(|other| other.parent == record.id)
    {
        let mut cursor = record.parent;
        while !cursor.is_system() {
            let Some(parent) = records.iter().find(|other| other.id == cursor) else {
                break;
            };
            if parent.kind == DMIWidgetKind::Select {
                return Some(parent.id);
            }
            cursor = parent.parent;
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dmi::call::call_dmi;
    use crate::dmi::widgets::bool_override;
    use crate::ui::id::{allocate, allocate_child};
    use egui::Id;

    /// 组装一条 switch_widget_visibility 命令。
    /// Builds one switch_widget_visibility command string.
    fn switch_command(target: DMIId, request_type: &str, extra: &str) -> String {
        let extra_text = if extra.is_empty() {
            String::new()
        } else {
            format!(",{extra}")
        };
        format!(
            "{{\"request_type\":\"{request_type}\",\"interface\":\"switch_widget_visibility\",\"target_id\":\"{target}\",\"complexity\":\"complex\"{extra_text}}}"
        )
    }

    /// 连续切换两次：先隐藏，再显示，覆盖值随之取反两次。
    /// Two switches hide the widget, then show it again.
    #[test]
    fn switch_toggles_visible_override() {
        let target = allocate(
            Id::NULL.with("switch_probe"),
            DMIWidgetKind::Button,
            "case_switch_button",
        );
        assert_eq!(bool_override(target, "visible"), None);
        assert_eq!(
            call_dmi(&switch_command(target, "STATE", "")),
            "{\"result\":\"OK\"}"
        );
        assert_eq!(bool_override(target, "visible"), Some(false));
        assert_eq!(
            call_dmi(&switch_command(target, "STATE", "")),
            "{\"result\":\"OK\"}"
        );
        assert_eq!(bool_override(target, "visible"), Some(true));
    }

    /// 携带附加参数时拒绝执行，并指出该接口只接收四个基本字段。
    /// Extra arguments are refused with a four-field suggestion.
    #[test]
    fn switch_refuses_extra_arguments() {
        let target = allocate(
            Id::NULL.with("switch_extra"),
            DMIWidgetKind::Button,
            "case_switch_extra",
        );
        let response = call_dmi(&switch_command(target, "STATE", "\"visible\":true"));
        assert!(response.contains("ARGUMENT_NOT_FOUND"), "{response}");
        assert!(response.contains("does not accept argument"), "{response}");
        assert_eq!(bool_override(target, "visible"), None);
    }

    /// 未登记编号返回 TARGET_ID_INVALID，覆盖表不新增任何内容。
    /// Unknown targets are refused without writing an override.
    #[test]
    fn switch_refuses_unknown_target() {
        let ghost = DMIId::new(987_654);
        let response = call_dmi(&switch_command(ghost, "STATE", ""));
        assert!(response.contains("TARGET_ID_INVALID"), "{response}");
        assert_eq!(bool_override(ghost, "visible"), None);
    }

    /// 请求类型不是 STATE 时返回 REQUEST_TYPE_UNSUPPORTED。
    /// Non-STATE requests are refused as unsupported.
    #[test]
    fn switch_refuses_observation_request() {
        let response = call_dmi(&switch_command(DMIId::new(1), "OBSERVATION", ""));
        assert!(response.contains("REQUEST_TYPE_UNSUPPORTED"), "{response}");
    }

    /// 单选组成员的可见性跟随组父编号，接口建议改对组父编号调用。
    /// Radio members point the caller to their group parent.
    #[test]
    fn switch_points_member_to_group_parent() {
        let parent = allocate(
            Id::NULL.with("switch_group_parent"),
            DMIWidgetKind::Radio,
            "case_switch_group",
        );
        let member = allocate_child(
            Id::NULL.with("switch_group_member"),
            DMIWidgetKind::Radio,
            "case_switch_group_member",
            parent,
        );
        let response = call_dmi(&switch_command(member, "STATE", ""));
        assert!(response.contains("ACTION_FAILED"), "{response}");
        assert!(response.contains(&format!("widget {parent}")), "{response}");
        assert_eq!(bool_override(member, "visible"), None);
    }

    /// 下拉组头的可见性跟随最上层菜单，接口建议改对菜单调用。
    /// Dropdown headers point the caller to the top menu.
    #[test]
    fn switch_points_header_to_menu() {
        let menu = allocate(
            Id::NULL.with("switch_menu"),
            DMIWidgetKind::Select,
            "case_switch_menu",
        );
        let header = allocate_child(
            Id::NULL.with("switch_menu_group"),
            DMIWidgetKind::Select,
            "case_switch_menu_group",
            menu,
        );
        let _option = allocate_child(
            Id::NULL.with("switch_menu_group_item"),
            DMIWidgetKind::Select,
            "case_switch_menu_group_item",
            header,
        );
        let response = call_dmi(&switch_command(header, "STATE", ""));
        assert!(response.contains("ACTION_FAILED"), "{response}");
        assert!(response.contains(&format!("widget {menu}")), "{response}");
        assert_eq!(bool_override(header, "visible"), None);
    }

    /// 组装一次 list_widgets 命令。 / Builds a list_widgets command.
    fn list_command(target: u32, complexity: &str) -> String {
        format!(
            "{{\"request_type\":\"OBSERVATION\",\"interface\":\"list_widgets\",\"target_id\":{target},\"complexity\":\"{complexity}\"}}"
        )
    }

    /// 在应答里按名称取出一个组件。 / Finds one widget by name in the response.
    fn find_widget(response: &str, name: &str) -> Value {
        let value: Value = serde_json::from_str(response).expect("valid json");
        let items = value["widgets"].as_array().expect("widgets array");
        items
            .iter()
            .find(|item| item["name"] == name)
            .cloned()
            .unwrap_or_else(|| panic!("widget {name} missing"))
    }

    /// simple 档返回编号、名称与类型。 / Simple returns id, name and type.
    #[test]
    fn list_widgets_simple_has_id_name_type() {
        let parent = allocate(
            Id::NULL.with("lw_simple_parent"),
            DMIWidgetKind::Button,
            "case_list_simple_parent",
        );
        let child = allocate_child(
            Id::NULL.with("lw_simple_child"),
            DMIWidgetKind::Label,
            "case_list_simple_child",
            parent,
        );
        let item = find_widget(
            &call_dmi(&list_command(0, "simple")),
            "case_list_simple_child",
        );
        assert_eq!(item["id"], Value::String(child.to_string()));
        assert_eq!(
            item["name"],
            Value::String("case_list_simple_child".to_owned())
        );
        assert_eq!(item["type"], Value::String("label".to_owned()));
        assert!(item.get("widget_text").is_none());
        assert!(item.get("parent").is_none());
    }

    /// standard 档追加组件类型。 / Standard adds the widget type.
    #[test]
    fn list_widgets_standard_adds_type() {
        let parent = allocate(
            Id::NULL.with("lw_standard_parent"),
            DMIWidgetKind::Button,
            "case_list_standard_parent",
        );
        let _child = allocate_child(
            Id::NULL.with("lw_standard_child"),
            DMIWidgetKind::Label,
            "case_list_standard_child",
            parent,
        );
        let item = find_widget(
            &call_dmi(&list_command(0, "standard")),
            "case_list_standard_child",
        );
        assert_eq!(item["type"], Value::String("label".to_owned()));
        assert_eq!(item["widget_text"], Value::String(String::new()));
        assert!(item.get("parent").is_none());
    }

    /// complex 档再追加父组件编号。 / Complex adds the parent id.
    #[test]
    fn list_widgets_complex_adds_parent() {
        let parent = allocate(
            Id::NULL.with("lw_complex_parent"),
            DMIWidgetKind::Button,
            "case_list_complex_parent",
        );
        let _child = allocate_child(
            Id::NULL.with("lw_complex_child"),
            DMIWidgetKind::Label,
            "case_list_complex_child",
            parent,
        );
        let item = find_widget(
            &call_dmi(&list_command(0, "complex")),
            "case_list_complex_child",
        );
        assert_eq!(item["type"], Value::String("label".to_owned()));
        assert_eq!(item["widget_text"], Value::String(String::new()));
        assert_eq!(item["parent"], Value::String(parent.to_string()));
    }

    /// 非 OBSERVATION 请求被拒绝，simple 失败只含两个字段。
    /// Non-observation requests fail with two simple fields.
    #[test]
    fn list_widgets_refuses_state_request() {
        let command = "{\"request_type\":\"STATE\",\"interface\":\"list_widgets\",\"target_id\":0,\"complexity\":\"simple\"}";
        assert_eq!(
            call_dmi(command),
            "{\"result\":\"FAILED\",\"error_code\":\"REQUEST_TYPE_UNSUPPORTED\"}"
        );
    }

    /// 非系统编号被拒绝，complex 失败带原因与建议。
    /// Non-system targets fail with reason and suggestion at complex.
    #[test]
    fn list_widgets_refuses_non_system_target() {
        let response = call_dmi(&list_command(1, "complex"));
        assert!(response.contains("TARGET_ID_MISMATCH"), "{response}");
        assert!(response.contains("suggestion"), "{response}");
    }
}
