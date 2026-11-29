# DMI Phase 6 蓝图（第二次重写）：State 接口、统一参数词汇表与 `widgets.rs` 状态覆盖表

依据：`build_docs/plan/dmi.md` §3.3。
用户已确认的决定：
1. 同步入口 `call_dmi` 收到需要跨帧完成的请求类型时，错误码
   `ACCESS_REQUIRES_RUNTIME` 改名为通用的 `RUNTIME_CHANNEL_REQUIRED`，
   ACCESS 与 STATE 共用；
2. STATE 命令没有携带任何参数时，视为一次空修改，返回 `{"result":"OK"}`；
3. 下拉与单选组父编号的 `current` 必须与某个选项的显示文字完全一致；
   滑块的 `value` 超出范围时由滑块自己收敛到边界，不视为错误；
4. 请求在 60 帧内无人消费时，错误码 `MANIPULATION_FAILED` 改名为
   `ACTION_FAILED`，代码与现行文档同步更新，历史 changelog 保留原名；
5. 多个参数中只要有一个不合法，本次全部参数都不生效，只报告第一个错误；
6. 写在 `DMIRecord` 里的四类参数——组件名称、组件编号、父组件及其触及功能、
   自身功能映射——一律不可修改；
7. 基本状态字段（`checked`、`selected`、`current`、`value`）不下放到 simple，
   保持在 standard 档输出与修改；
8. `widget_function` 不允许修改；
9. complex 档返回的参数集中放入新文件 `src/dmi/widgets.rs` 管理，
   并支持 DMI 通过 STATE 修改；
10. complex 档的交互参数全部只能在 complex 模式下修改。其中 `clicked`、
   `changed` 采用触发语义：写入 true 视为完成一次对应的触发操作，
   调用方的点击、变更逻辑照常执行一次，不形成持续覆盖；写入 false
   取消该上报值。`hovered`、`pressed`、`focused`、`rect`、`visible`
   采用上报语义：写入覆盖表的值，持续影响后续上报，`focused` 为 true
   时同时请求键盘焦点。

---

## 1. 统一参数词汇表

计划文档要求：State 可以修改的参数，与 Access/Observation 能看到的参数相同。
因此同一批参数名同时是 `check_widget_status` 的输出字段和
`change_widget_status` 的输入参数名。每个参数的"允许修改的最低档位"
等于它的"输出档位"，档位不足时返回 `STATE_DENIED`。

| 参数名 | 类型 | 输出档位 | 可否修改 | 写入去处与语义 |
| --- | --- | --- | --- | --- |
| `widget_name` | 字符串 | simple | 不可修改 | 名称是复用判断的唯一依据（决定 6） |
| `target_id` | 编号 | 应答键 | 不可修改 | 编号即身份（决定 6） |
| `parent` 及其触及功能 | 二元组 | 注册表 | 不可修改 | 层级关系由登记过程决定（决定 6） |
| `widget_function` | 对象 | standard | 不可修改 | 决定 8 |
| `widget_type` | 字符串 | simple | 不可修改 | 类型由代码决定 |
| `widget_text` | 字符串 | simple | simple 起可改 | 输入框写绑定文本；其余组件写入状态覆盖表 |
| `checked` | 布尔 | standard | standard 起可改 | 仅复选框：直接写绑定值 |
| `selected` | 布尔 | standard | standard 起可改 | 仅单选框、单选组成员、下拉选项：写入状态覆盖表 |
| `current` | 字符串 | standard | standard 起可改 | 下拉与单选组父编号：文字必须与某个选项一致；下拉直接写绑定值，单选组给对应成员投递一次点击，切换整组选中项 |
| `value` | 数值 | standard | standard 起可改 | 仅滑块：直接写绑定值，超范围由滑块收敛 |
| `enabled` | 布尔 | standard | standard 起可改 | 写入状态覆盖表，影响绘制与交互判定 |
| `options` | 字符串数组 | standard | 不可修改 | 候选列表由代码传入 |
| `minimum` / `maximum` | 数值 | standard | 不可修改 | 滑块范围由代码传入 |
| `clicked`、`changed` | 布尔 | complex | 仅 complex 可改 | 触发语义：写入 true 视为完成一次点击（或一次数据变更），本帧 `DMIUpdate` 对应状态位为 true，调用方逻辑照常执行一次；写入 false 取消上报值；不进入覆盖表 |
| `hovered`、`pressed` | 布尔 | complex | 仅 complex 可改 | 上报语义：写入状态覆盖表，持续影响后续上报 |
| `focused` | 布尔 | complex | 仅 complex 可改 | 上报语义：写入状态覆盖表；值为 true 时同时请求键盘焦点 |
| `rect` | 对象 | complex | 仅 complex 可改 | 上报语义：写入状态覆盖表，只影响上报值；实际绘制位置由布局决定 |
| `visible` | 布尔 | complex | 仅 complex 可改 | 上报语义：写入状态覆盖表；false 时组件跳过绘制但仍处理请求 |

携带"不可修改"参数时返回 `ARGUMENT_NOT_FOUND`；携带本组件类型不适用的
可修改参数（例如给按钮传 `checked`）时同样返回 `ARGUMENT_NOT_FOUND`，
因为该组件的可修改表里没有这一项。

## 2. `src/dmi/widgets.rs`：组件状态覆盖表（新增）

收拢所有"上报语义"且没有可变绑定的参数：`widget_text`（非输入框）、
`selected`、`enabled`、`hovered`、`pressed`、`focused`、`rect`、`visible`。
触发语义的 `clicked`、`changed` 不进入覆盖表，它们在请求处理当场
直接合并进本帧的返回值。

```rust
/// 组件状态覆盖表：编号到"参数名到覆盖值"的映射。
/// Per-widget override store: id to (argument name to value).
pub fn set_override(target: DMIId, name: &str, value: serde_json::Value);

/// 读取某编号某参数的覆盖值；没有覆盖时返回 None。
/// Reads one override value; None when never set.

pub fn get_override(target: DMIId, name: &str) -> Option<serde_json::Value>;

/// 取某编号全部覆盖值，供状态记录写入前合并。
/// Returns every override of one widget for snapshot merging.
pub fn overrides_of(target: DMIId) -> serde_json::Map<String, serde_json::Value>;

/// 清除某编号的全部覆盖（预留接口，本阶段只由组件内部读取使用）。
/// Clears all overrides of one widget; reserved, unused this phase.
pub fn clear_overrides(target: DMIId);
```

存储为 `OnceLock<Mutex<HashMap<DMIId, Map<String, Value>>>>`，
与注册表同一套加锁与恢复约定。

覆盖值的生效位置：
- **绘制阶段**：组件在 `show()` 开头读取 `visible`、`enabled`、`widget_text`、
  `selected`、`focused` 覆盖，用覆盖后的值参与绘制与交互判定；
  `visible` 为 false 时组件跳过绘制，但仍然处理发给自己的 State 请求，
  保证之后还能改回来；
- **状态记录**：组件写入状态记录前，把 `widgets.rs` 中该编号的全部覆盖值
  合并进对应字段，保证 `check_widget_status` 读到的就是覆盖后的值。

## 3. `src/dmi/state.rs`：State 请求流程（新增）

```rust
/// 一次等待处理的 State 请求：参数表与结果送回通道。
struct StateSession {
    target: DMIId,
    arguments: serde_json::Map<String, serde_json::Value>,
    reply: std::sync::mpsc::Sender<String>,
    waited_frames: u32,
}

/// 可修改参数的一项：名称、期望值类型、最低档位、写入方式。
pub struct DMIStateArgument {
    pub name: &'static str,
    pub value_type: &'static str,
    pub minimum_complexity: DMIComplexity,
    pub apply: DMIStateApply,
}

/// 写入方式：绑定变量、状态覆盖表、或一次性触发（clicked、changed）。
/// Where a value lands: the bound variable, the override store, or a
/// one-shot trigger merged into this frame's result.
pub enum DMIStateApply { Binding, Override, Trigger }

/// 启动 State 请求：目标未登记直接返回 TARGET_ID_INVALID 应答；
/// 无参数请求直接返回 OK 应答；两者都不进入等待表。
pub fn start_state(command: &DMICommand, reply: Sender<String>) -> Option<String>;

/// 组件在 show() 开头取走发给自己的请求，取走即从等待表移除。
pub fn take_request(target: DMIId) -> Option<StateSession>;

/// 在任何写入之前完成全部校验：
/// 参数名不在本组件可修改表内，或档位要求高于命令档位之外的类型、取值问题，
/// 分别返回 ARGUMENT_NOT_FOUND、STATE_DENIED、ARGUMENT_INVALID 的应答字符串；
/// 任何一个参数不合法时本次全部不生效，只报告第一个错误。
pub fn validate_arguments(
    session: &StateSession,
    accepted: &[DMIStateArgument],
) -> Option<String>;

/// 每帧绘制结束时检查超时，超过 60 帧无人消费返回 ACTION_FAILED 应答。
pub fn step_sessions();
```

处理时间线：

```text
控制台线程收到 STATE 命令
  → state::start_state：目标未登记立即回 TARGET_ID_INVALID；
    无参数立即回 OK；否则请求进入等待表；
下一帧绘制时，目标组件在 show() 开头调用 state::take_request：
  → validate_arguments 整体校验；
  → 全部合法后逐项写入：Binding 写绑定变量，Override 写 widgets.rs；
  → 组件继续用新值完成本帧绘制与状态记录；
  → 应答（成功只有 result:OK，失败按计划文档分层携带字段）经结果送回通道发回；
state::step_sessions 每帧检查等待帧数，超时回 ACTION_FAILED。
```

## 4. OBSERVATION 输出补全（`src/dmi/interface.rs`）

`status_response` 按第 1 节表格输出：
- simple 档保持 `widget_name`、`widget_type`、`widget_text`；
- standard 档追加 `enabled`、`widget_function`，并按组件类型追加适用项：
  复选框的 `checked`、单选类与选项的 `selected`、下拉的 `current` 与 `options`、
  滑块的 `value`、`minimum`、`maximum`；
- complex 档保持五个交互事实、`rect`、`visible`，
  这些字段的值在写入状态记录时已被覆盖表合并。
既有 OBSERVATION 测试断言随之更新（只增字段、不删字段、`result` 仍在首位）。

## 5. 错误码表（含改名）

| 错误码 | 来源 | 描述与建议 |
| --- | --- | --- |
| `ARGUMENT_NOT_FOUND` | 新增 | "Argument {arg} not found in widget {id}."；建议 "Remove this argument and try again." |
| `ARGUMENT_INVALID` | 新增 | "Argument {arg} invalid."；建议 "Check whether this argument matches the widget argument type." |
| `STATE_DENIED` | 新增 | "Argument {arg} cannot be modified at this complexity."；建议 "Remove this argument or increase the complexity level." |
| `ACTION_FAILED` | 由 `MANIPULATION_FAILED` 改名 | 描述与建议文案不变，只换名字 |
| `RUNTIME_CHANNEL_REQUIRED` | 由 `ACCESS_REQUIRES_RUNTIME` 改名 | 描述改为 "This request type requires the runtime console channel."，建议 "Send this command through the runtime console." |
| `TARGET_ID_INVALID` | 复用 | 目标编号未登记或无法解析 |

失败应答的字段裁剪沿用既有规则：simple 只有 `result`；standard 追加 `reason`
与 `error_code`；complex 再追加 `suggestion`。

## 6. 组件改动清单（`src/ui/components.rs`）

- 每个组件 `show()` 开头依次做三件事：读取 `widgets.rs` 覆盖值并合成
  本帧生效参数（文本、选中、可用、可见、焦点）；取走并处理 `state.rs`
  请求（校验、写入绑定或覆盖表、送回应答）；`visible` 为 false 时
  处理完请求后直接返回（返回值仍带编号与 false 状态位）；
- 各组件给出自己的可修改参数表常量：按钮与标签为 `widget_text`；
  输入框为 `widget_text`（绑定）；复选框为 `checked`；单选框与成员、
  下拉选项为 `selected`；下拉为 `current`；滑块为 `value`；
  全部组件统一追加 `enabled` 与 complex 档七个参数；其中 `clicked`、
  `changed` 按触发语义处理：写入 true 时本帧返回值对应状态位为 true
  （按钮的"点击"即等价于一次虚拟点击的效果），其余 complex 参数按
  上报语义写入覆盖表；
- 状态记录写入覆盖合并后的值。

## 7. demo 改动（`demo/dmi_gallery/src/main.rs`）

调用测试台补齐 STATE 演示，不新增其他组件：
- 接口下拉增加 `change_widget_status`；
- 接口为 `change_widget_status` 且请求类型为 STATE 时，命令自动附带
  `"checked": true`，目标按名称解析到"开启通知"复选框；
  档位默认 standard 恰好满足该参数的最低档位，点击"调用"即可看到勾选变化；
- 其余交互不变。

## 8. 测试计划

1. OBSERVATION 输出补全：各类型在 standard 档出现对应的状态字段；
   覆盖值合并进上报值的断言；
2. STATE 校验矩阵：不可修改参数名（`widget_name`、`widget_function` 等）、
   不适用参数、档位不足（simple 命令改 `checked`）、类型不符、
   下拉取值不在选项中，分别得到对应错误码，且任何数据未被改动；
3. 多帧集成：复选框 `checked`、下拉 `current`、滑块 `value`、
   按钮 `widget_text` 与 `enabled`、complex 档 `visible`/`focused` 各一例；
   `visible: false` 后组件不绘制但仍能收到后续修改；
   触发语义两例：对按钮写入 `clicked: true`，断言该帧返回值 clicked
   为 true 且调用方逻辑恰好执行一次、下一帧不再重复；写入 `changed: true`
   同理；standard 命令携带 `clicked` 返回 STATE_DENIED；
4. 无参数 STATE → OK；未登记目标 → TARGET_ID_INVALID；60 帧无人消费 → ACTION_FAILED；
5. 同步入口 STATE 与 ACCESS → RUNTIME_CHANNEL_REQUIRED（改名后断言更新）；
6. 回归：其余测试全部通过。

## 9. 可能存在的问题与对策

| 风险 | 说明与对策 |
| --- | --- |
| 覆盖值与调用方构造值长期不一致 | 覆盖只影响本库的绘制与上报，不写回调用方变量；`check_widget_status` 读到的即生效值，文档如实说明 |
| `visible: false` 后组件失联 | 组件跳过绘制但仍处理请求，因此可以再次改回；超时机制照常 |
| 交互事实类覆盖造成误解 | 覆盖只改变上报值，不会替调用方执行点击逻辑；需要真实触发时用 ACCESS |
| 目标在未展开的弹出层内无人消费 | 下拉子项已改为每帧预先登记（见第 12 节），收起状态也能被消费；其余不在绘制树里的编号仍是 60 帧后 ACTION_FAILED |
| 参数名与信封字段重名 | 信封字段优先，参数表不含同名键 |

## 10. 本蓝图不做

批量修改多个编号；参数值的表达式；修改历史与撤销；`widget_name`、
`widget_type`、`widget_function`、`parent`、`options`、`minimum`/`maximum`
的写入；网络通道。

## 11. 开放问题

无。全部设计点已由用户确认（见文头决定清单 1 至 10）。

## 12. 修复补充（2026-11-29）：下拉子项预登记与容器节点快照

用户实测发现三个问题：点选下拉后日志显示的是父编号；下拉不展开时
子项不在编号清单里；对收起状态的下拉子项发 State `clicked` 会超时。
原因都是同一件事：子项只在弹出层绘制那一轮才登记，收起后既查不到
也没有人消费请求。修复如下，并补齐了同类节点：

- **子项每帧预先登记**：`DMISelect` 开启独立编号或分组后，
  全部选项与组头在每帧绘制开始时登记，不再等弹出层画出来。
  本轮没有画出来的项写入标记为不可见的状态记录（文本、是否选中、
  可用性照常），并照常处理发给自己的 State 请求；
- **点选返回子编号**：点落在某个选项上时，`DMIUpdate.id` 返回该选项的
  子编号（例如 `11.1`），日志因此显示小数编号；
- **单选组父编号获得聚合快照**：候选列表、当前选中、成员状态位并集、
  可见成员的外接矩形，收起与否都可观察；同时接受 `current` 参数，
  按成员显示文本给对应成员投递一次点击，切换整组选中项；
  目标成员本轮已取走过动作时当场按点选处理（新增函数
  `group_member_id` 与 `observe_group_parent`）；
- **分组下拉的组头获得快照**：未展开时是标记为不可见的记录，
  展开后用真实绘制结果刷新，功能 `hover` 保持原样。

以上行为由测试 `grouped_select_closed_registers_parent_only`、
`radio_group_parent_aggregates_snapshot`、
`radio_group_parent_current_switches_member` 与
`state_clicked_picks_closed_option` 固定。
`src/ui/widgets.rs` 的测试统一持有 `session_test_lock`：
不同测试的 egui 上下文可能算出相同的控件身份，加锁避免并发时
一个测试投递的虚拟点击被另一个测试的控件取走。
