//! 各接口具体实现区：当前收录示例接口 greet，后续接口在本文件分区追加。
//! Interface implementations: the sample greet; append more per section.

use crate::dmi::call::{
    fail_response, ok_response, DMICommand, DMIComplexity, DMIRequestType,
    REQUEST_TYPE_UNSUPPORTED, TARGET_ID_INVALID, TARGET_ID_MISMATCH,
};
use crate::dmi::observe;
use serde_json::{Value, Map};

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
    let mut pairs = vec![("greet_text".to_owned(), Value::String(greet_text.to_owned()))];
    if command.complexity >= DMIComplexity::Standard {
        pairs.push((
            "project_name".to_owned(),
            Value::String(env!("CARGO_PKG_NAME").to_owned()),
        ));
    }
    if command.complexity >= DMIComplexity::Complex {
        pairs.push(("dependencies".to_owned(), Value::String("egui 0.37.0".to_owned())));
    }
    ok_response(pairs)
}

/// 列出全部已登记编号：名称、类型与上级编号，供测试脚本枚举目标。
/// Lists every registered record: id, name, type and parent id.
/// 仅 OBSERVATION 类型、仅系统 0 号；standard 档起携带明细。
/// Observation on the system id only; details from the standard tier.
pub fn list_widgets(command: &DMICommand) -> String {
    if command.request_type != DMIRequestType::Observation {
        return fail_response(&REQUEST_TYPE_UNSUPPORTED, command.complexity);
    }
    if !command.target_id.is_system() {
        return fail_response(&TARGET_ID_MISMATCH, command.complexity);
    }
    let records = crate::ui::id::list_id();
    if command.complexity == DMIComplexity::Simple {
        return ok_response(vec![(
            "count".to_owned(),
            Value::from(records.len() as i64),
        )]);
    }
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
            object.insert("parent".to_owned(), Value::String(record.parent.to_string()));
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

/// 按三个详细等级组装组件状态应答，OBSERVATION 与 ACCESS 共用。
/// Shared status assembly used by both OBSERVATION and ACCESS replies.
pub fn status_response(command: &DMICommand) -> String {
    let records = crate::ui::id::list_id();
    let Some(record) = records.iter().find(|record| record.id == command.target_id) else {
        return fail_response(&TARGET_ID_INVALID, command.complexity);
    };
    let Some(snapshot) = observe::snapshot_of(command.target_id) else {
        return fail_response(&TARGET_ID_INVALID, command.complexity);
    };
    let mut pairs = vec![
        ("widget_name".to_owned(), Value::String(record.name.clone())),
        ("widget_type".to_owned(), Value::String(record.kind.as_str().to_owned())),
        ("widget_text".to_owned(), Value::String(snapshot.basics.widget_text())),
    ];
    if command.complexity >= DMIComplexity::Standard {
        pairs.push(("enabled".to_owned(), Value::Bool(snapshot.flags.enabled)));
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
            crate::dmi::observe::DMIBasics::Slider { value, minimum, maximum, .. } => {
                pairs.push(("value".to_owned(), Value::from(*value)));
                pairs.push(("minimum".to_owned(), Value::from(*minimum)));
                pairs.push(("maximum".to_owned(), Value::from(*maximum)));
            }
            _ => {}
        }
    }
    if command.complexity >= DMIComplexity::Complex {
        pairs.push(("clicked".to_owned(), Value::Bool(snapshot.flags.clicked)));
        pairs.push(("focused".to_owned(), Value::Bool(snapshot.flags.focused)));
        pairs.push(("changed".to_owned(), Value::Bool(snapshot.flags.changed)));
        let (x, y, width, height) = snapshot.rect;
        let mut rect = Map::new();
        rect.insert("x".to_owned(), Value::from(x));
        rect.insert("y".to_owned(), Value::from(y));
        rect.insert("w".to_owned(), Value::from(width));
        rect.insert("h".to_owned(), Value::from(height));
        pairs.push(("rect".to_owned(), Value::Object(rect)));
        pairs.push(("visible".to_owned(), Value::Bool(snapshot.visible)));
    }
    ok_response(pairs)
}
