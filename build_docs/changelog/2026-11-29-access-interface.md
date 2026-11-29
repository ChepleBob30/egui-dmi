# 2026-11-29 DMI Phase 5：Access 接口（跨帧会话模拟人类操作）

- 依据：`build_docs/plan/dmi.md` §3.2 + 定稿蓝图 `build_docs/blueprint/dmi_phase5.md`。

## 新增 `src/dmi/access.rs`

| 项目 | 功能 |
| --- | --- |
| `DMIAction` | 六种虚拟动作（点击、右键、中键、双击、悬停、焦点），由 `UIEntry` 触及方式翻译而来；拖拽与按键本阶段不支持。 |
| `post_action` / `take_actions` | 全局虚拟动作队列：会话按 egui 身份投递，组件在 `show()` 中读取消费。 |
| `clicked_by_actions` / `hovered_by_actions` / `focus_by_actions` | 判定动作列表内容，供组件合并交互状态。 |
| `start_access` | 校验并建立会话：根编号必须存在；已登记环节的上级功能名必须可解析（否则 `FUNCTION_NOT_FOUND`）；目标功能为空同样报错；无回执通道时把错误直接返回。 |
| `step_sessions` | 每帧绘制结束时推进全部会话：找到第一个未出现的路径节点，在其父组件上投递揭示动作；全链就绪后对目标投递功能映射里的首个动作；随后组装并送回与 OBSERVATION 同格式的状态应答。 |
| `build_path` | 由目标编号展开完整路径，例如 `5.1.2` 展开为 `5`、`5.1`、`5.1.2`。 |
| 重试预算 | 操作对象 60 帧内始终不出现，返回 `MANIPULATION_FAILED`；揭示动作后等待 2 帧生效，最终触及后等待 1 帧，保证应答读取的是点击生效那一帧的快照。 |

## 修改

- `src/dmi/call.rs`：
  - 新增错误码 `ACCESS_REQUIRES_RUNTIME` 与动态文案构造函数 `fail_response_dynamic`
    （`FUNCTION_NOT_FOUND` 与 `MANIPULATION_FAILED` 的描述、建议中要携带具体编号）；
  - 分发拆成 `respond`（当帧应答）与 `execute`（带回执通道）；
    `call_dmi` 对 ACCESS 明确拒绝，`execute` 把 ACCESS 交给跨帧会话。
- `src/dmi/interface.rs`：应答组装提取为 `status_response`，
  OBSERVATION 与 ACCESS 共用，保证两种类型输出逐字段一致。
- `src/dmi/observe.rs`：`DMIFlags::with_actions` 把虚拟动作合并进状态记录，
  虚拟点击与真实点击同等生效。
- `src/ui/components.rs`：
  - 七种组件在 `show()` 中消费发给自己的虚拟动作：按钮与单选框并入 clicked，
    复选框执行翻转，输入框与滑块请求焦点，下拉按钮切换弹出层、选项完成点选；
  - `register()` 增加功能映射参数；下拉父号声明 `expand`、单选组父号声明 `select`，
    选项声明 `pick`、组成员声明 `select`、组头声明 `hover`（均为实现代码显式声明）；
  - 下拉弹出层保持使用 egui 的 `ComboBox`，通过公开的
    `Popup::toggle_id` / `Popup::close_all` 控制开合，显示与自定义能力不变。
- `src/dmi/console.rs`：`pump` 修正为每帧都推进会话（此前收件队列为空时
  提前返回，跨帧会话无法推进——端到端实测发现并修复）。
- `demo/dmi_gallery/src/main.rs`：启动时预登记 `save_button` 的功能映射
  `("save", [LeftClick])`，供 ACCESS 端到端演示。

## 验证

- `cargo test --workspace`：**35/35**。新增 3 项：
  动作队列读写往返；路径展开；校验拒绝三例；
  **完整会话集成测试**：无头多帧驱动真实下拉——会话先虚拟展开弹出层，
  再点选第二项，断言绑定值写回且应答字段与 OBSERVATION 一致；
  硬编码 ACCESS 拒绝测试。
- 端到端实测（管道控制台）：
  - `ACCESS check_widget_status target 1 complex` →
    `{"result":"OK",...,"widget_function":{"save":["LeftClick"]},"clicked":true,...,"rect":{...},"visible":true}`；
  - `target 999` → `TARGET_ID_INVALID`；
  - OBSERVATION 与 greet 通道回归正常。

## 已知边界

- 拖拽与按键触及方式暂不投递（报 `MANIPULATION_FAILED`）；
- 会话串行（同一时间一条命令在途，与控制台协议一致）；
- 普通组件默认功能映射为空，需要 ACCESS 操作的组件应由使用方预登记功能。
