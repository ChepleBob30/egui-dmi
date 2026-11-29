//! 组件状态覆盖表：保存由 DMI 写入、没有可变绑定的上报参数。
//! Override store: DMI-written reported values that have no bound variable.

use crate::dmi::observe::{DMIBasics, DMIFlags};
use crate::ui::id::DMIId;
use serde_json::{Map, Value};
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

/// 全局覆盖表：编号到"参数名到覆盖值"。
/// Global store: widget id to (argument name to value).
static OVERRIDES: OnceLock<Mutex<HashMap<DMIId, Map<String, Value>>>> = OnceLock::new();

fn lock_table() -> std::sync::MutexGuard<'static, HashMap<DMIId, Map<String, Value>>> {
    let table = OVERRIDES.get_or_init(|| Mutex::new(HashMap::new()));
    table.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// 写入一个覆盖值。 / Stores one override value.
pub fn set_override(target: DMIId, name: &str, value: Value) {
    lock_table()
        .entry(target)
        .or_default()
        .insert(name.to_owned(), value);
}

/// 读取一个覆盖值。 / Reads one override value.
pub fn get_override(target: DMIId, name: &str) -> Option<Value> {
    lock_table().get(&target).and_then(|map| map.get(name).cloned())
}

/// 某编号的全部覆盖值。 / Every override of one widget.
pub fn overrides_of(target: DMIId) -> Map<String, Value> {
    lock_table().get(&target).cloned().unwrap_or_default()
}

/// 清除某编号的全部覆盖（本阶段保留接口，暂不使用）。
/// Clears all overrides of one widget; reserved, unused this phase.
pub fn clear_overrides(target: DMIId) {
    lock_table().remove(&target);
}

/// 布尔覆盖值读取。 / Reads a boolean override.
pub fn bool_override(target: DMIId, name: &str) -> Option<bool> {
    get_override(target, name).and_then(|value| value.as_bool())
}

/// 字符串覆盖值读取。 / Reads a string override.
pub fn string_override(target: DMIId, name: &str) -> Option<String> {
    get_override(target, name).and_then(|value| value.as_str().map(str::to_owned))
}

/// 把覆盖值合并进状态记录，保证读到的就是可改的、改的就是读到的。
/// Merges overrides into a snapshot so reads and writes agree.
pub fn merge_into(
    target: DMIId,
    basics: &mut DMIBasics,
    flags: &mut DMIFlags,
    rect: &mut (f32, f32, f32, f32),
    visible: &mut bool,
) {
    if let Some(text) = string_override(target, "widget_text") {
        basics.set_text(text);
    }
    if let Some(selected) = bool_override(target, "selected") {
        basics.set_selected(selected);
    }
    for (name, slot) in [
        ("enabled", &mut flags.enabled),
        ("hovered", &mut flags.hovered),
        ("pressed", &mut flags.pressed),
        ("focused", &mut flags.focused),
        ("changed", &mut flags.changed),
        ("visible", visible),
    ] {
        if let Some(value) = bool_override(target, name) {
            *slot = value;
        }
    }
    if let Some(Value::Object(boxed)) = get_override(target, "rect") {
        let read = |key: &str| boxed.get(key).and_then(Value::as_f64).unwrap_or(0.0) as f32;
        *rect = (read("x"), read("y"), read("w"), read("h"));
    }
}
