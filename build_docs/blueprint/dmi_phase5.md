# DMI Phase 5 蓝图（定稿）：Access 接口——沿功能链模拟操作触及目标组件

依据：`build_docs/plan/dmi.md` §3.2。
目标：对 ACCESS 类型的 `check_widget_status`，DMI 依据注册表里每条记录的
功能映射（`function`）与上级信息（`parent`），从初始状态逐层模拟操作，
直到触及目标组件，然后返回与 OBSERVATION 类型格式完全一致的状态应答。
大模型只描述需求，不需要自己读屏幕、模拟鼠标。

已确认的设计决定：
1. egui 0.37 没有公开的系统级事件注入通道（`begin_pass` 每帧重建输入状态、
   弹出层开关接口是 `pub(crate)`、eframe 不暴露下一帧 `RawInput`），
   因此 Access 用"虚拟动作队列 + 组件配合"实现，效果与真人操作等价；
2. `DMISelect` 继续使用 egui 的 `ComboBox`，弹出层的开合通过公开接口
   `Popup::toggle_id` 与 `Popup::close_all` 控制；显示效果与可自定义能力
   与直接调用 egui 接口完全相同（因为走的就是同一套 egui 组件）；
3. 硬编码调用遇到 ACCESS 返回 `ACCESS_REQUIRES_RUNTIME`；
4. 操作依据只有记录本身的两个字段：`parent` 的第二个元素是"上级功能名"，
   `function` 是"本组件功能名 → 触及方式列表"。功能映射为空时无法操作，
   报 `FUNCTION_NOT_FOUND`；
5. `MANIPULATION_FAILED` 只在 Access 操作过程失败时触发，
   描述为 "Failed to manipulate {id} widget."。

---

## 1. 记录的字段语义（本设计的基础）

```text
DMIRecord.parent   = (上级编号, 上级功能名)
                     含义：要触及本条目，先执行上级组件的这个功能。
                     根组件 = (0, "Direct")，表示没有上级、直接可见。
DMIRecord.function = [(功能名, [触及方式, ...]), ...]
                     含义：本组件对外声明的功能，以及完成每个功能所需的操作。
```

举例：分组下拉的孙选项 `5.1.2` 记录 `parent = (5.1, "expand")`，
父记录 `5.1` 的 `function` 含 `("expand", [LeftClick])`——
操作链就是"在 5.1 上执行 expand 功能（左键点击），使 5.1.2 出现"。

功能映射的来源有两类：
- 复合组件（`DMISelect`、`DMIRadio::group`）的父编号功能由组件实现代码
  在登记时声明（下拉父 = `("expand", [LeftClick])`，单选组父 = `("select", [LeftClick])`），
  保证子条目的上级功能名总能解析；
- 其余组件的功能映射由使用方通过 `id::allocate()` 预登记（同名复用，
  首声明优先），未预登记的组件功能映射为空，对它的 ACCESS 报 `FUNCTION_NOT_FOUND`。

## 2. 新增模块 `src/dmi/access.rs` 的契约

```rust
/// 一次虚拟动作，对应一种 UIEntry 触及方式。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DMIAction {
    Click,        /// 左键点击。
    RightClick,   /// 右键点击。
    MiddleClick,  /// 中键点击。
    DoubleClick,  /// 双击。
    Hover,        /// 悬停。
    Focus,        /// 请求键盘焦点。
}

/// 向某个 egui 身份投递一个虚拟动作（Access 会话调用）。
pub fn post_action(egui_id: egui::Id, action: DMIAction);

/// 组件在 show() 中取走发给自己的全部动作（读取即消费）。
pub fn take_actions(egui_id: egui::Id) -> Vec<DMIAction>;

/// 启动一次 Access 会话；校验失败时直接返回错误应答字符串。
pub fn start_access(command: &DMICommand, reply: Option<Sender<String>>) -> Option<String>;

/// 每帧绘制结束时推进全部会话（由 console.pump 末尾调用）。
pub fn step_sessions(ctx: &egui::Context);
```

存储与注册表同口径：`OnceLock<Mutex<HashMap<Id, Vec<DMIAction>>>>` 动作队列，
`OnceLock<Mutex<Vec<AccessSession>>>` 会话表。

## 3. 会话推进逻辑

`start_access` 依次做三项即时校验，任一失败直接返回错误应答、不建会话：

1. 目标编号在注册表中存在，否则 `TARGET_ID_INVALID`；
2. 目标记录的 `function` 非空，否则 `FUNCTION_NOT_FOUND`
   （描述 "Function not found."，建议 "Rewrite the function of widget {id}."）；
3. 从目标沿 `parent` 回溯出完整路径并反转；路径中每一步的上级功能名
   必须能在上级记录的 `function` 里找到，否则 `FUNCTION_NOT_FOUND`。

会话步骤队列：

```text
对路径上每个非根节点：
  步骤 = 在其父组件上执行 child.parent.1 对应的触及方式列表；
最后一步：
  在目标自身上执行它功能映射里第一个功能的触及方式列表（最终触及）。
```

每帧结束时 `step_sessions` 推进一个动作：

```text
若正在等待生效（剩余等待帧数 > 0）：帧数减一。
否则取下一个动作：
  locate() 找到操作对象的 egui 身份，状态记录表确认它本帧被绘制过；
  找不到 → 累计重试帧数，超过 60 帧报 MANIPULATION_FAILED
           （描述 "Failed to manipulate {id} widget."，
             建议 "Try again later and check whether 'target id' is filled in accurately."）；
  找到   → 投递对应 DMIAction，置等待 2 帧，前进到下一个动作。
全部动作完成 → 目标已被触及：
  读取目标记录与状态记录，组装与 OBSERVATION 相同格式的应答，
  通过结果送回通道发回控制台线程，并把会话从列表中移除。
```

60 帧上限远小于控制台的 10 秒等待；界面停帧不重绘时会话无法推进，
超时情况由控制台的 10 秒等待处理，两个机制不会互相矛盾。

## 4. 组件配合点（`src/ui/widgets.rs`）

每个组件在 `show()` 的交互判定处合并虚拟动作，与真人操作走同一条状态变化路径：

| 组件 | 消费动作后的行为 |
| --- | --- |
| `DMIButton` | 点击类动作使本次 `DMIUpdate.clicked` 为 `true`，调用方代码如同被真人点击 |
| `DMISelect` | 按钮上的点击切换弹出层开合；选项上的点击等价于真人点选（写回当前值、`changed` 为 `true`） |
| `DMICheckbox` | 点击翻转绑定的布尔值，`changed` 为 `true` |
| `DMIRadio` | 点击使 `clicked` 与 `changed` 为 `true`，调用方写回选中值 |
| `DMISlider` | 点击使其获得键盘焦点 |
| `DMITextInput` | 点击或 `Focus` 动作使其获得键盘焦点 |
| `DMILabel` | 悬停动作更新状态记录，无其他效果 |

状态记录（`observe`）同步反映虚拟动作：被点击的帧 `clicked` 为 `true` 等。

## 5. `DMISelect` 的弹出层控制方式

ComboBox 自己管理弹出层的开合，但相关状态可以通过公开接口操作：

- ComboBox 的按钮身份等于 `ui.make_persistent_id(id_salt)`（0.37 源码实现），
  本库登记的 id 盐就是组件的 `label`，因此按钮身份可以在绘制前后稳定推导；
- 弹出层状态键等于按钮身份再附加 `"popup"` 后缀（`Id::with` 是公开方法）；
- 开合用公开的 `Popup::toggle_id(ctx, popup_id)` 切换，
  点选后用 `Popup::close_all(ctx)` 收起；
- 因此 `DMISelect` 内部保持使用 `ComboBox`，显示效果、宽度、弹出样式、
  可自定义能力与直接调用 egui 接口完全一致；虚拟点击被组件消费时，
  等价于真人点击了同一个 ComboBox。

## 6. `call_dmi` 与命令通道

- `call_dmi` 是同步函数，Access 需要跨帧执行，因此硬编码调用不支持 ACCESS：
  返回 `{"result":"FAILED","reason":"Access requires the runtime console channel.",
  "error_code":"ACCESS_REQUIRES_RUNTIME", ...}`（按等级裁剪字段）。
  运行时控制台通道支持：`pump` 取出 ACCESS 命令后，连同结果送回通道一起交给
  `start_access`，会话完成时送回应答，控制台线程照常等待；
- `Drag` 与 `PressKey` 两种触及方式本阶段不投递动作：
  路径中遇到它们按操作过程失败处理，报 `MANIPULATION_FAILED`；
- 应答组装与 OBSERVATION 共用同一函数，保证逐字段一致。

## 7. 测试计划

1. 动作队列：投递后取走即清空；未投递返回空；
2. 会话校验：编号不存在 → `TARGET_ID_INVALID`；目标功能映射为空 →
   `FUNCTION_NOT_FOUND`；上级功能名解析不到 → `FUNCTION_NOT_FOUND`；
3. 会话推进（无头多帧）：同一 `egui::Context` 连续多帧渲染分组下拉，
   ACCESS 到孙选项：弹窗被虚拟点击打开、选项被点选写回、
   应答与 OBSERVATION 同字段；
4. 超时：动作对象始终不出现 → 60 帧后 `MANIPULATION_FAILED`；
5. 硬编码 ACCESS → `ACCESS_REQUIRES_RUNTIME`；
6. 回归：OBSERVATION 三档应答、注册表、控制台既有测试全部保持通过。

## 8. 可能存在的问题与对策

| 风险 | 对策 |
| --- | --- |
| 虚拟点击与真实点击并发 | 动作读取即消费、状态用"或"逻辑合并，两路输入互不覆盖 |
| 弹窗打开需要额外帧 | 每个动作固定等待 2 帧再校验，60 帧上限足够 |
| 弹出层状态键依赖 ComboBox 内部约定（`with("popup")`） | 该约定在 0.37 源码中唯一且稳定；升级 egui 版本时以 `ComboBox::is_open` 公开接口做回归自检 |
| 会话送回结果时，控制台线程已经超时离开 | 发送失败直接丢弃，不会遗留未释放的资源 |
| 普通组件功能映射为空导致 ACCESS 不可用 | 这是设计决定（空即 FUNCTION_NOT_FOUND）；文档给出预登记功能的用法示例 |

## 9. 本蓝图不做

STATE 接口（直接设定数值与文本）；`Drag` 与 `PressKey` 的虚拟执行；
同一会话内的并发多命令；`PROJECT_NAME_NOT_FOUND` 类动态错误。
