# list_widgets 复杂度分层蓝图

依据：`build_docs/plan/dmi_supplement.md` 第 3.1 节。
本蓝图只描述设计契约与验收标准，不包含实现代码。

---

## 0. 背景与目标

第 3.1 节要求 `list_widgets` 适应项目的复杂度机制：

- simple 档：返回编号、名称与组件类型；
- standard 档：在 simple 基础上额外返回组件文本；
- complex 档：在 standard 基础上额外返回父组件编号。

当前实现不符合这条要求：

- simple 档只返回一个 `count` 数字；
- standard 与 complex 档都返回 `id`、`name`、`type`、`parent` 四个字段，
  两个档没有区别。

本阶段把 `list_widgets` 改成与 `check_widget_status` 一致的三档结构，
并同步修改依赖旧行为的脚本与文档。

---

## 1. 目标行为

### 1.1 通用规则

- 请求类型必须是 `OBSERVATION`；
- `target_id` 必须是系统编号 `0`；
- 成功应答固定包含 `result` 与 `widgets` 两个字段；
- `widgets` 是按注册顺序排列的数组；
- 每个数组元素的字段名保持现有写法：
  `id`、`name`、`type`、`parent`；
- 编号与父编号都输出字符串形式，根组件的父编号为 `"0"`；
- 失败应答仍按现有分层规则：
  simple 含 `result` 与 `error_code`，
  standard 追加 `reason`，complex 追加 `suggestion`。

### 1.2 三档字段

| 详细等级 | 每个元素的字段 | 说明 |
| --- | --- | --- |
| simple | `id`、`name`、`type` | 回答“有哪些组件、编号与类型” |
| standard | `id`、`name`、`type`、`widget_text` | 追加组件文本 |
| complex | `id`、`name`、`type`、`widget_text`、`parent` | 追加父组件编号，便于还原层级 |

### 1.3 应答示例

simple：

```json
{"result":"OK","widgets":[{"id":"1","name":"q2.1-1","type":"button"},{"id":"2","name":"q2.1-3","type":"text_input"}]}
```

standard：

```json
{"result":"OK","widgets":[{"id":"1","name":"q2.1-1","type":"button","widget_text":"DMI"},{"id":"2","name":"q2.1-3","type":"text_input","widget_text":""}]}
```

complex：

```json
{"result":"OK","widgets":[{"id":"1","name":"q2.1-1","type":"button","widget_text":"DMI","parent":"0"},{"id":"2","name":"q2.1-3","type":"text_input","widget_text":"","parent":"0"}]}
```

### 1.4 不再返回 count

- 旧的 simple 档 `count` 字段删除，三个档都不再返回 `count`；
- 需要总数的调用方直接读取 `widgets` 数组长度；
- 仓库内没有依赖 `count` 的脚本，删除不会影响现有测试。

---

## 2. 实现改动

### 2.1 `src/dmi/interface.rs`

`list_widgets` 保留两项前置检查：

1. 请求类型不是 `OBSERVATION` 时返回 `REQUEST_TYPE_UNSUPPORTED`；
2. 目标编号不是系统编号时返回 `TARGET_ID_MISMATCH`。

通过检查后：

- 读取注册表快照 `list_id()`；
- 遍历每一条记录；
- 每个元素先写入 `id` 与 `name`；
- 简单等级写入 `type`；达到 standard 时写入 `widget_text`；
- 详细等级达到 complex 时写入 `parent`；
- 用 `ok_response` 返回 `widgets` 数组；
- 删除现有 simple 档的 `count` 分支。

字段写入顺序固定为 `id`、`name`、`type`、`parent`，
与现有 JSON 保序配置一致。

### 2.2 不改动的部分

- `check_widget_status` 的三档行为不变；
- `change_widget_status` 与 `switch_widget_visibility` 不变；
- 注册表的编号分配、名称复用与顺序不变；
- 失败文案与错误码不变；
- 同步接口 `call_dmi` 与控制台通道都能直接调用 `list_widgets`。

---

## 3. 兼容性改动

### 3.1 矩阵测试脚本

`demo/dmi_matrix/drive.py` 当前用 standard 档读取 `widgets`，
并依赖 `type` 与 `parent` 两个字段。

处理：

- 把 `list_widgets` 请求的复杂度从 `standard` 改为 `complex`；
- 其余分类与层级还原逻辑不变。

### 3.2 接口文档

更新 `build_docs/interface.md` 第 3.2 节：

- simple 返回 `id` 与 `name`；
- standard 追加 `widget_text`；
- complex 追加 `parent`；
- 删除“simple 返回 count”的表述。

### 3.3 受测模型说明

更新 `tests/aim.md` 的接口说明：

- `list_widgets` 按三个详细等级返回不同字段；
- 只看名称与编号用 simple；
- 需要类型用 standard；
- 需要层级用 complex；
- 结束作答后的那次调用仍使用 complex。

### 3.4 其他文档

同步以下位置的接口描述：

- `README.md`；
- `README_zh-CN.md`；
- `docs/design-system.md`；
- `build_docs/structure.md` 中关于 `list_widgets` 的一行说明。

### 3.5 变更日志

在 `build_docs/changelog` 新增一份人类可读的修改报告，
说明复杂度分层、`count` 删除与脚本调整。

---

## 4. 测试计划

在 `src/dmi/interface.rs` 的测试模块中新增单元测试。
全局注册表由所有测试共享，因此每个测试使用唯一名称，
再按名称筛选自己的记录，不断言全局总数。

### 4.1 正常分层

1. simple：元素包含 `id`、`name` 与 `type`，不包含 `widget_text` 与 `parent`；
2. standard：元素包含 `id`、`name`、`type`、`widget_text`，不包含 `parent`；
3. complex：元素包含 `id`、`name`、`type`、`parent`。

### 4.2 字段取值

- `id` 与注册表分配的编号一致；
- `parent` 对根组件为 `"0"`，对子组件为父编号的字符串；
- `type` 与组件类型字符串一致，例如 `button`、`text_input`。

### 4.3 错误路径

- 请求类型是 `STATE` 时返回 `REQUEST_TYPE_UNSUPPORTED`；
- 目标编号不是 `0` 时返回 `TARGET_ID_MISMATCH`；
- simple 档失败只含 `result` 与 `error_code`；
- complex 档失败含 `reason` 与 `suggestion`。

### 4.4 回归

- `cargo test --workspace` 全部通过；
- `cargo clippy --workspace --all-targets` 无警告；
- `python3 demo/dmi_matrix/drive.py` 通过；
- 手工用 simple、standard、complex 各调用一次，确认字段数量正确。

---

## 5. 可能存在的问题与对策

| 风险 | 说明与对策 |
| --- | --- |
| count 删除 | 仓库内没有调用方依赖 count；外部脚本若需要总数，改用 widgets 数组长度 |
| 字段顺序 | serde_json 已开启 preserve_order，按 id、name、type、parent 顺序写入即可 |
| 测试共享注册表 | 全局注册表跨测试共享，测试只按唯一名称筛选自己的记录 |
| 矩阵脚本 | 该脚本需要 type 与 parent，必须改用 complex 档 |
| 输出体积 | complex 档数组较大，但属于观测调用，不计入评分调用数 |
| 模型误用 | aim.md 明确写出三档差异，并建议需要层级时使用 complex |

---

## 6. 执行顺序

1. 修改 `src/dmi/interface.rs` 的 `list_widgets`；
2. 增加三档正常路径与错误路径的单元测试；
3. 运行 `cargo test --workspace` 与 `cargo clippy --workspace --all-targets`；
4. 把 `demo/dmi_matrix/drive.py` 改为 complex 并运行；
5. 更新 `build_docs/interface.md`、`tests/aim.md`、两份 README、
   `docs/design-system.md` 与 `build_docs/structure.md`；
6. 新增变更日志；
7. 手工验证三档应答，停下让用户检查。
