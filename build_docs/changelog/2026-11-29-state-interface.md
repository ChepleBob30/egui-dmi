# 2026-11-29 DMI Phase 6：State 接口 `change_widget_status`

- 依据：`build_docs/plan/dmi.md` §3.3 与已批准的蓝图
  `build_docs/blueprint/dmi_phase6.md`（决定 1 至 10）。

## 新增

- `src/dmi/state.rs`：State 请求处理。
  - `DMIStateArgument`（参数名、期望值类型、最低详细等级、写入去处）与
    `DMIStateApply`（绑定变量 / 覆盖表 / 一次性触发）；
  - `COMMON_ARGS` 为全部组件统一的参数（`enabled` 与 complex 档七个）；
    各组件专属参数常量：`widget_text`、`checked`、`selected`、`current`、`value`；
  - `start_state`：目标未登记立即回 `TARGET_ID_INVALID`；空参数立即回 OK；
  - `take_validated`：组件消费时整体校验（名称、档位、类型），
    任一不合法立即回对应错误且什么都不写入；
  - `apply_common`：覆盖类写 `widgets.rs`，触发类返回一次性标志，绑定类交回组件；
  - `step_sessions`：超过 60 帧无人消费回 `ACTION_FAILED`。
- `src/dmi/widgets.rs`：组件状态覆盖表（`set_override`、`get_override`、
  `overrides_of`、`clear_overrides`、`merge_into`）。覆盖值同时参与组件绘制
  与状态记录，读写的值保持一致；`visible: false` 的组件跳过绘制但仍处理请求。

## 修改

- `src/dmi/call.rs`：
  - `DMICommand` 新增 `arguments` 字段，`parse_command` 收集信封字段以外的全部键值对；
  - 错误码改名：`ACCESS_REQUIRES_RUNTIME` → `RUNTIME_CHANNEL_REQUIRED`
    （ACCESS 与 STATE 共用），`MANIPULATION_FAILED` → `ACTION_FAILED`（在 access.rs）；
  - 分发拆分：`respond`（当帧应答）与 `execute`（带结果送回通道），
    跨帧请求分别交给 `access::start_access` 与 `state::start_state`；
  - 新增错误应答构造 `fail_response_dynamic`（描述与建议可携带运行时信息）。
- `src/dmi/interface.rs`：`status_response` 在 standard 档按组件类型输出状态字段
  （`checked`、`selected`、`current`、`options`、`value`、`minimum`、`maximum`），
  OBSERVATION 与 ACCESS 共用同一组装函数。
- `src/ui/widgets.rs`：
  - 七种组件的 `show()` 开头读取覆盖值（文本、可用性、可见性、选中、焦点），
    不可见时跳过绘制但仍处理请求；
  - 登记后消费 State 请求：通用校验 + 组件专属预检（下拉的 `current`
    必须对上选项文字），全部合法才写入绑定或覆盖表；
  - `clicked`、`changed` 触发标志并入本帧返回值与状态记录，
    下拉与按钮的 `clicked` 触发等价于一次真实点击（下拉切换弹出层、
    调用方点击逻辑执行一次）；
  - 删除不再使用的 `DMIUpdate::from_parts`。
- `src/ui/id.rs`：新增 `id_by_name()`，组件在绘制开始时据此定位自己的编号。
- `src/dmi/console.rs`：`pump` 每帧同时推进 Access 会话与 State 等待表。
- `demo/dmi_gallery/src/main.rs`：调用测试台的接口下拉加入
  `change_widget_status`；选中它时目标按名称定位到"开启通知"复选框，
  命令自动附带 `"checked": true`。

## 验证

- `cargo test --workspace`：**41/41**（新增 6 项 State 测试：校验矩阵、
  即时应答、超时、复选框多帧修改、触发恰好一次、下拉取值预检；
  共享全局表的测试用 `session_test_lock` 串行化，连跑稳定）；
- `cargo clippy --workspace --all-targets`：没有任何警告；
- 端到端实测（管道控制台四条命令）：
  1. standard 改 `widget_text` → `{"result":"OK"}`；
  2. simple 改 `enabled` → `{"result":"FAILED"}`（分层裁剪，档位拒绝）；
  3. complex 传未知参数 → `ARGUMENT_NOT_FOUND` 全字段应答；
  4. OBSERVATION 读回 → `widget_text` 已是新值，按钮宽度随覆盖变化。

## 已知边界

- 覆盖值不写回调用方变量，只影响本库的绘制与上报；
- 未绘制的组件无法消费请求，60 帧后回 `ACTION_FAILED`；
- 拖拽与按键触及方式仍不参与 Access 操作。
