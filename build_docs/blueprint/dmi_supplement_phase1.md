# DMI 补充蓝图（定稿）：报错分层、复杂度精简、移除 Access、可见性切换与文档完善

依据：`build_docs/plan/dmi_supplement.md` 第 1 节至第 4 节，以及 2026-12-05 的确认结果。
本蓝图只描述设计契约与施工顺序，不包含已经写好的实现代码。
本阶段不新增 trait；全部能力通过现有的结构体、枚举与自由函数提供。
本蓝图已经定稿，没有待确认项；开工前只需用户批准这份蓝图。

---

## 0. 当前代码的起点

- 失败应答：`src/dmi/call.rs` 中的 `fail_response` 与 `fail_response_dynamic`，
  目前 simple 档只输出 `result`，standard 档输出 `result`、`reason`、`error_code`，
  complex 档再输出 `suggestion`。
- 参数修改：`src/dmi/state.rs` 中的 `DMIStateArgument` 带有 `minimum_complexity`
  字段，`take_validated` 在档位不足时返回 `STATE_DENIED`。
- 状态查询：`src/dmi/interface.rs` 中的 `status_response` 在 simple 档输出
  `widget_name`、`widget_type`、`widget_text`，在 standard 档输出 `enabled`
  与类型专属字段，在 complex 档输出 `clicked`、`focused`、`changed`、
  `rect`、`visible`。
- 可见性：`src/ui/widgets.rs` 在组件被隐藏时仍然处理 State 请求，
  目的是让组件之后还能被改回可见。
- Access：`src/dmi/access.rs` 保存虚拟动作队列与跨帧会话，
  `src/dmi/call.rs` 把 `request_type: ACCESS` 交给会话处理。
- 状态记录：`src/dmi/observe.rs` 的 `DMIWidgetSnapshot` 带有
  `rect` 字段，`response_rect` 负责把 egui 的矩形转成四元组。
- 编号定位：`src/ui/id.rs` 的 `located` 表与 `locate` 函数只服务于 Access 会话。

---

## 1. 设计决定（已确认）

### 1.1 报错机制

1. 失败应答改为三级：
   - simple：`result` 与 `error_code`；
   - standard：再加 `reason`；
   - complex：再加 `suggestion`。
   命令本身解析失败时无法得知请求等级，统一按 standard 返回。
2. 报错文案分两类：
   - 格式错误与协议错误继续使用笼统的原因与笼统的解决方案；
   - 因修改值失败而产生的报错，原因中要写清是哪一个组件、
     哪一个参数、因为什么原因失败；建议中要给出一个可以直接执行的解决方案。
3. 对于 `visible` 生效值不为 true 的组件，DMI 一律不允许修改，统一返回
   `ACTION_FAILED`；该错误的原因与建议随具体原因变化。
   只读查询不受此限制；唯一例外是 `switch_widget_visibility`，
   它专门用来修改隐藏组件的可见性，因此不受这条限制。
4. 组件被 `visible: false` 或 `enabled: false` 挡住时，`change_widget_status`
   一律返回 `ACTION_FAILED`，并写明是哪一个组件、哪一类阻挡。
5. 删除 `STATE_DENIED`，同时删除参数表里的最低档位限制；
   任何可修改参数都可以在 simple、standard、complex 三个等级下修改。
   详细等级从此只决定应答里出现多少字段。

### 1.2 复杂度与状态查询

1. `check_widget_status` 的输出改为：
   - simple 只输出 `DMIRecord` 中记录的四项内容：
     `widget_id`、`widget_name`、`widget_type`、`parent`；
   - standard 在此基础上追加 `widget_text` 与组件专属状态；
   - complex 在此基础上追加 `enabled`、`visible`，并保留
     `clicked`、`focused`、`changed`。
2. `rect` 从状态记录、状态查询、组件绘制与全部相关测试中删除。
3. `widget_id` 与 `parent` 使用字符串形式的编号，例如 `"1.2"` 与 `"1"`；
   根组件的 `parent` 为 `"0"`。

### 1.3 接口调整

1. 移除 Access 类型接口：
   - 删除 `request_type: ACCESS`，请求类型只剩 `STATE` 与 `OBSERVATION`；
   - 删除 `src/dmi/access.rs`、`DMIAction`、虚拟动作队列、会话推进与
     `DMIFlags::with_actions`；
   - 删除只为 Access 服务的编号定位能力：`src/ui/id.rs` 的 `located` 表、
     `locate` 函数与对应测试；
   - 三份 demo、矩阵驱动脚本、`interface.md`、`docs` 中所有 Access 说明同步删除。
2. `change_widget_status` 现在不支持修改 `visible` 或 `enabled` 为 false 的组件。
   这条规则按“无法恢复”的方向实现：
   - 允许通过 `change_widget_status` 把组件写成 `visible: false` 或 `enabled: false`；
   - 写入成功后，该组件对所有 `change_widget_status` 请求返回 `ACTION_FAILED`；
   - 可见性可以用新接口 `switch_widget_visibility` 恢复；
   - 可用性没有对应的新接口，写入 `enabled: false` 后只能由应用侧恢复。
3. 新增 `switch_widget_visibility`：
   - 接口名称固定为 `switch_widget_visibility`，请求类型固定为 `STATE`；
   - 只需要 `request_type`、`interface`、`target_id`、`complexity` 四个基本字段，
     不接受任何附加参数；
   - 作用是把目标组件自身的 `visible` 参数取反：当前为 true 就写 false，
     当前为 false 就写 true；
   - 成功应答与 `change_widget_status` 相同，只有 `{"result":"OK"}`；
     失败应答沿用三级报错规则；
   - 它必须在组件隐藏时仍然可用，否则无法把组件恢复出来；
   - 它只切换目标自身的 `visible` 参数，不改变任何上级组件的可见性；
   - 它在命令当帧直接完成，不需要等待组件消费，因此同步的 `call_dmi` 也能调用；
   - 当前值只读取目标自身的 `visible` 覆盖值，没有覆盖值时视为 true；
     不读取绘制结果，也不考虑上级是否遮挡。
4. `check_widget_status` 只支持 `OBSERVATION`；
   `change_widget_status` 与 `switch_widget_visibility` 只支持 `STATE`；
   `greet` 与 `list_widgets` 只支持 `OBSERVATION`。
5. `RUNTIME_CHANNEL_REQUIRED` 只保留给同步入口上的 `change_widget_status`；
   `switch_widget_visibility` 是当帧完成的 State 接口，不受这条限制。

### 1.4 文档与示例

1. 重写 `build_docs/interface.md`，按当前设计直接叙述，不强调发生过修改。
2. 补写根目录 `README.md` 与 `README_zh-CN.md`；
   `README.md` 用英文，`README_zh-CN.md` 用中文。
3. 更新 `docs/design-system.md`、`docs/id-system.md` 中与请求类型、
   字段分层、编号定位、可见性规则有关的段落。
4. 新增 `demo/dmi_gate` 示例程序，演示隐藏、禁用、收起菜单与
   `switch_widget_visibility` 的恢复过程；升级 `demo/dmi_matrix/drive.py`
   作为新规则的验收脚本。

---

## 2. 契约

### 2.1 失败应答的分层（`src/dmi/call.rs`）

保留现有的两个组装函数，只改变它们写入字段的数量与顺序：

```rust
/// 用静态文案组装失败应答，字段随详细等级逐级增加。
pub fn fail_response(failure: &DMIFailure, complexity: DMIComplexity) -> String;

/// 用运行时文案组装失败应答，原因与建议可以携带组件编号、名称与参数名。
pub fn fail_response_dynamic(
    reason: String,
    code: &str,
    suggestion: String,
    complexity: DMIComplexity,
) -> String;
```

字段组成与顺序：

| 详细等级 | 字段（按输出顺序） |
| --- | --- |
| simple | `result`、`error_code` |
| standard | `result`、`error_code`、`reason` |
| complex | `result`、`error_code`、`reason`、`suggestion` |

- `result` 的值固定为 `"FAILED"`，并且始终排在第一位。
- 解析失败统一按 standard 档返回，因此至少包含 `result`、`error_code`、`reason`。
- 命令解析成功的请求，按命令自带的 `complexity` 档位裁剪字段。
- 成功应答仍由 `ok_response` 生成，`result` 固定为 `"OK"` 并排在第一位。

### 2.2 动态错误的说明结构（`src/dmi/state.rs`）

新增一个只承载说明文字的结构体，避免把原因与建议散落成多个字符串参数：

```rust
/// 参数值检查失败时的具体说明与可以执行的修正建议。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DMIValueError {
    /// 具体原因，例如取值不在候选列表中。
    pub detail: String,
    /// 一条可以直接执行的修正建议，例如改传某个候选值。
    pub suggestion: String,
}
```

组件的参数预检闭包由“返回布尔值”改为“返回结果”：

```rust
/// 校验并执行一条 State 请求；返回本帧的一次性触发标志。
fn handle_state(
    dmi_id: DMIId,
    accepted: &[state::DMIStateArgument],
    frame: state::DMIFrameState,
    check_value: impl FnMut(&str, &Value) -> Result<(), state::DMIValueError>,
    bind: impl FnMut(&str, &Value),
) -> (bool, bool);
```

### 2.3 可操作性检查（`src/dmi/state.rs`）

在 State 请求流程里增加“此刻能否修改这个组件”的判断。
它读取状态记录、覆盖值与组件本帧的可见可用状态，只服务于修改类请求，
不影响只读查询：

```rust
/// 组件不能接受修改操作的原因，每一类都对应可读的原因与建议。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DMIBlockCause {
    /// 组件在等待期内一直没有出现，或者没有可供检查的状态记录。
    NotDrawn,
    /// 组件自身的可见性生效值为 false。
    /// `switchable` 表示这份隐藏是否来自本组件自己的 visible 覆盖值。
    HiddenSelf { switchable: bool },
    /// 组件位于一个已经收起的下拉菜单中。
    ClosedPopup { menu: DMIId },
    /// 组件自身的可用性生效值为 false。
    DisabledSelf,
    /// 某一个上级组件的可见性生效值为 false。
    /// `switchable` 表示这份隐藏是否来自该上级自己的 visible 覆盖值。
    HiddenAncestor { ancestor: DMIId, switchable: bool },
    /// 某一个上级组件的可用性生效值为 false。
    DisabledAncestor { ancestor: DMIId },
}

impl DMIBlockCause {
    /// 生成完整的原因说明，包含目标编号、名称以及具体原因。
    pub fn reason(&self, target: DMIId) -> String;
    /// 生成一条可以实际执行的修改建议。
    pub fn suggestion(&self, target: DMIId) -> String;
    /// 直接组装 ACTION_FAILED 应答，字段按详细等级裁剪。
    pub fn response(&self, target: DMIId, complexity: DMIComplexity) -> String;
}

/// 组件本帧的可见与可用生效值，供修改请求的准入检查使用。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DMIFrameState {
    /// 本帧实际参与绘制的可见性。 / Effective visibility of this frame.
    pub visible: bool,
    /// 本帧实际生效的可用性。 / Effective enablement of this frame.
    pub enabled: bool,
}

/// 检查目标此刻是否允许 DMI 修改；允许时返回 None。
/// `frame` 由正在绘制的组件提供，因此目标自身状态永远是最新的一帧。
pub fn operation_block(
    target: DMIId,
    frame: DMIFrameState,
) -> Option<DMIBlockCause>;
```

判断顺序固定如下，先命中的原因就是最终返回的原因：

1. 注册表里找不到该编号：返回 `None`，由 State 流程继续给出 `TARGET_ID_INVALID`。
2. 沿上级链从近到远检查可见性：
   - 每一级先看自己的 `visible` 覆盖值；为 false 就返回
     `HiddenAncestor { ancestor, switchable: true }`；
   - 下拉组头没有自己的覆盖值时，不单独报告它的状态记录，
     因为组头的可见性跟随最上层的下拉菜单；继续向更远的上级检查；
   - 遇到最上层的下拉菜单时，如果它自己的覆盖值为 false，
     返回 `HiddenAncestor { ancestor, switchable: true }`；
     如果没有覆盖值但状态记录为不可见，返回
     `HiddenAncestor { ancestor, switchable: false }`；
   - 其他非下拉上级如果没有覆盖值、状态记录又不可见，
     返回 `HiddenAncestor { ancestor, switchable: false }`；
   - 其余情况继续检查更远的上级。
3. 沿上级链从近到远检查可用性：有上级不可用就返回 `DisabledAncestor`。
4. 目标自身的 `frame.visible` 为 false，按下面的顺序判断：
   - 如果目标自己的 `visible` 覆盖值为 false，
     返回 `HiddenSelf { switchable: true }`；
   - 如果没有覆盖值，而上级链里存在仍然可见的下拉菜单，
     返回 `ClosedPopup`，并记录最上层的那个下拉菜单编号；
   - 否则返回 `HiddenSelf { switchable: false }`。
5. 目标自身的 `frame.enabled` 为 false：返回 `DisabledSelf`。
6. 以上都通过：返回 `None`。

`NotDrawn` 不由 `operation_block` 返回，因为调用它的组件正在绘制自己。
该原因只用于 `step_sessions` 在等待 60 帧仍无人消费时组装超时应答。

下拉菜单本身被隐藏时不能报成“菜单收起”，必须报成上级隐藏；
两者的区别是：菜单收起时菜单仍然可见，只有菜单里的内容不可见。

“生效值”的读取规则：

- 目标自身的可见与可用状态直接使用正在绘制它的组件提供的 `frame`；
  这样不会因为上一帧的状态记录而误判，也不会在组件第一次绘制时误报“尚未绘制”。
- 上级的可见与可用状态先读状态覆盖表；没有覆盖时读状态记录；
  缺少状态记录的上级视为可见且可用，不因缺少记录而误报。

`DMIBlockCause` 的文案模板（程序实际输出为英文，括号内是中文说明）：

| 原因 | `reason` | `suggestion` |
| --- | --- | --- |
| `HiddenSelf`（`switchable` 为 true） | `Failed to operate widget {id} "{name}": the widget is hidden because its visible flag is false.`（组件的可见标记为 false，因此不能修改） | `Use switch_widget_visibility on widget {id} to make it visible.`（用新接口把该组件切回可见） |
| `HiddenSelf`（`switchable` 为 false） | `Failed to operate widget {id} "{name}": the widget is hidden by the application or its layout, not by a DMI visible flag.`（组件由应用或布局隐藏，不是由 DMI 的可见标记隐藏） | `Ask the application to show widget {id}; switch_widget_visibility cannot change layout visibility.`（请应用显示该组件；新接口无法改变布局的可见性） |
| `ClosedPopup` | `Failed to operate widget {id} "{name}": the widget is inside a closed dropdown menu (menu widget {menu}).`（组件位于收起状态的下拉菜单内） | 叶子选项：`Send a STATE command with "clicked": true to widget {menu} to open the menu, or set widget {menu}'s "current" argument to "{text}".`；组头：`Send a STATE command with "clicked": true to widget {menu} to open the menu.`（先展开菜单，或直接修改菜单的 `current`） |
| `DisabledSelf` | `Failed to operate widget {id} "{name}": the widget is disabled because its enabled flag is false.`（组件的可用标记为 false） | `Ask the application to enable widget {id}. DMI has no interface to re-enable a disabled widget.`（请应用把该组件改为可用；DMI 没有恢复可用性的接口） |
| `HiddenAncestor`（`switchable` 为 true） | `Failed to reach widget {id}: ancestor widget {ancestor} "{ancestor_name}" is hidden by its visible flag.`（某个上级组件的可见标记为 false） | `Use switch_widget_visibility on widget {ancestor} to make it visible.`（用新接口把该上级组件切回可见） |
| `HiddenAncestor`（`switchable` 为 false） | `Failed to reach widget {id}: ancestor widget {ancestor} "{ancestor_name}" is hidden by the application or its layout.`（某个上级组件由应用或布局隐藏） | `Ask the application to show widget {ancestor}; switch_widget_visibility cannot change layout visibility.`（请应用显示该上级组件；新接口无法改变布局的可见性） |
| `DisabledAncestor` | `Failed to reach widget {id}: ancestor widget {ancestor} "{ancestor_name}" is disabled.`（某个上级组件不可用） | `Ask the application to enable widget {ancestor}. DMI has no interface to re-enable a disabled widget.`（请应用把该上级组件改为可用） |
| `NotDrawn` | `Failed to operate widget {id} "{name}": the widget has not been drawn by the application.`（组件尚未被绘制） | `Open the screen that contains widget {id}, wait one frame, then retry.`（打开包含该组件的界面后重试） |

`ClosedPopup` 的“叶子选项”与“组头”通过注册表判断：
如果存在某条记录的 `parent` 等于目标编号，目标就是组头或容器；否则是叶子选项。
叶子选项的建议会带上它当前的显示文字 `text`，方便直接写入菜单的 `current`。

### 2.4 State 请求流程（`src/dmi/state.rs`）

参数定义删除档位字段：

```rust
/// 可修改参数的一项定义：名称、期望的 JSON 类型与写入去处。
#[derive(Debug, Clone, Copy)]
pub struct DMIStateArgument {
    pub name: &'static str,
    pub value_type: &'static str,
    pub apply: DMIStateApply,
}
```

删除 `minimum_complexity` 字段与 `state_denied` 函数，删除 `STATE_DENIED` 常量。
`ENABLED_ARG`、`VISIBLE_ARG`、`CLICKED_ARG`、`FOCUSED_ARG`、`CHANGED_ARG`
以及全部组件专属参数常量的名称与写入去处保持不变。

`take_validated` 增加本帧状态参数，检查顺序改为：

```rust
/// 取走并校验一条等待请求；frame 是目标本帧的可见与可用生效值。
pub fn take_validated(
    target: DMIId,
    accepted: &[DMIStateArgument],
    frame: DMIFrameState,
) -> Option<StateRequest>;
```

1. 取走发给该编号的等待请求；
2. 调用 `operation_block(target, frame)`，命中原因就把
   `ACTION_FAILED` 应答送回，并且一个参数都不写入；
3. 逐个检查参数名是否在组件受理表内，表外参数返回 `ARGUMENT_NOT_FOUND`；
4. 逐个检查 JSON 值类型，类型不符返回 `ARGUMENT_INVALID`；
5. 全部通过后把参数交回组件，由组件自己的预检闭包继续检查取值细节。

`ARGUMENT_NOT_FOUND` 的新文案：

```rust
/// 生成参数不在受理表内的失败应答，建议中列出该组件真正接受的参数。
pub fn argument_not_found(
    name: &str,
    target: DMIId,
    accepted: &[DMIStateArgument],
    complexity: DMIComplexity,
) -> String;
```

- `reason`：`Widget {id} "{name}" does not accept argument "{arg}".`
- `suggestion`：`Remove "{arg}". Widget {id} accepts: {list}.`
  `{list}` 是组件受理表中全部参数名按表内顺序用逗号连接的结果。

`ARGUMENT_INVALID` 的新文案：

```rust
/// 生成参数值不合法时的失败应答，原因与建议来自具体的检查结果。
pub fn argument_invalid(
    name: &str,
    target: DMIId,
    error: DMIValueError,
    complexity: DMIComplexity,
) -> String;
```

- `reason`：`Widget {id} "{name}" rejected argument "{arg}": {detail}.`
- `suggestion`：直接使用 `error.suggestion`。
- 类型不符时，`detail` 写成 `expected a JSON boolean, received a string` 这种形式；
  建议写成 `Pass a JSON boolean value for "checked".`。
- 下拉菜单与单选组父编号的 `current` 不在候选中时，`detail` 要列出全部候选项，
  建议写 `Pass one of the listed options exactly as shown.`；
  推荐同时给出第一个候选值的示例。

空参数命令的处理保持不变：目标编号已经登记时不进入等待表，
立即返回 `{"result":"OK"}`。它不修改任何值，因此不触发可操作性检查。

等待超时的处理：

```rust
/// 每帧结束检查等待表；超过帧数上限时用 NotDrawn 原因组装 ACTION_FAILED。
pub fn step_sessions();
```

超时不再使用笼统的 `Failed to manipulate {id} widget.` 文案，
改为 `DMIBlockCause::NotDrawn.response(target, complexity)`。

### 2.5 组件配合（`src/ui/widgets.rs`）

- 每个组件在自己的 `show()` 里组装一份 `DMIFrameState`：
  - 正常绘制路径：`visible` 为 true，`enabled` 为组件本帧实际生效的可用性；
  - 隐藏分支：`visible` 为 false，`enabled` 仍然按覆盖值计算；
  - 单选组成员：`visible` 取组父编号的生效可见性，`enabled` 取组父编号的生效可用性；
  - 下拉子项与组头：`visible` 取“本帧是否被绘制”的结果，
    也就是子项是否出现在 `drawn_texts` 中、组头是否出现在 `drawn_group_names` 中；
    `enabled` 取该子项自己的生效可用性。
- 所有 `handle_state` 调用都接收这份 `DMIFrameState`，由 `take_validated`
  统一做准入检查。组件被隐藏时不再“跳过绘制但仍然执行修改”，
  而是由同一条规则拒绝，并把状态记录写成不可见。
- `handle_group_state` 增加同样的 `DMIFrameState` 参数；单选组父编号的
  可见性取组父编号的生效可见性，可用性取组父编号的生效可用性。
- 所有 `handle_state` 调用中的预检闭包改为返回 `Result<(), state::DMIValueError>`；
  没有取值约束的组件写 `|_, _| Ok(())`。
- 下拉菜单的 `current`、单选组父编号的 `current` 在预检中生成详细错误，
  包括非法取值与完整候选列表。
- 删除全部 `observe::response_rect` 调用与 `DMIWidgetSnapshot` 的 `rect` 字段。
- 删除 `observe_group_parent` 中只为矩形服务的包围盒计算，
  单选组父记录只保留 `current`、`options`、可用性、可见性与三个交互字段。

移除 Access 后组件层需要同步的改动：

- 删除 `use crate::dmi::access;`；
- 删除全部 `access::take_actions` 与 `access::clicked_by_actions` 调用；
- 删除 `DMIFlags::with_actions` 以及所有 `.with_actions(&actions)` 调用，
  状态记录只使用 `DMIFlags::from_response`；
- 按钮、单选框、下拉、滑块、输入框的 `clicked` 判断改为
  `response.clicked() || trigger_click` 这种形式；
- 复选框需要补一条原先由虚拟动作完成的逻辑：
  `trigger_click` 为 true 且本帧 `response.changed()` 为 false 时，
  翻转 `*self.checked`，并把 `changed` 置为 true；
  加上 `response.changed()` 的判断是为了避免真实点击与 `clicked` 触发同帧发生时翻转两次；
- 下拉父编号的 `trigger_click` 继续调用 `egui::Popup::toggle_id` 展开或收起菜单，
  这是没有 Access 之后打开菜单的唯一方式；
- 下拉子项的 `trigger_pick` 继续写回绑定值；
- 单选组成员的 `clicked` 触发继续写回组绑定值；
- 输入框与滑块的 `clicked` 触发继续请求键盘焦点。

组件完全没有被调用绘制时不会执行 `handle_state`；这类请求由
`step_sessions` 的帧数上限兜底，返回 `NotDrawn` 的 `ACTION_FAILED`。

### 2.6 新接口 `switch_widget_visibility`（`src/dmi/interface.rs`）

```rust
/// 切换目标组件自身的 visible 参数；成功时只返回 result: OK。
pub fn switch_widget_visibility(command: &DMICommand) -> String;
```

处理顺序：

1. `request_type` 必须是 `STATE`，否则返回 `REQUEST_TYPE_UNSUPPORTED`；
2. `target_id` 必须在注册表里，否则返回 `TARGET_ID_INVALID`；
3. `arguments` 必须为空；携带任何附加参数都返回 `ARGUMENT_NOT_FOUND`：
   原因为 `Interface switch_widget_visibility does not accept argument "{arg}".`，
   建议为 `Remove "{arg}" and send only request_type, interface, target_id and complexity.`；
4. 目标必须拥有独立的 `visible` 参数：
   - 单选组成员没有独立可见性，它跟随组父编号；
   - 下拉组头没有独立可见性，它跟随下拉菜单；
   - 遇到这两种目标时返回 `ACTION_FAILED`，
     原因为 `Widget {id} "{name}" does not have an independent visible parameter.`，
     建议为 `Call switch_widget_visibility on widget {alternative} instead.`；
     单选组成员的 `{alternative}` 是组父编号，下拉组头的 `{alternative}` 是最上层菜单编号；
   - 判断方式：单选组成员是上级编号非 0 的单选框；下拉组头是上级编号非 0、
     并且存在下级记录的下拉菜单条目；
5. 读取 `crate::dmi::widgets::bool_override(target, "visible")`；
   没有覆盖值时视为 true；
6. 把相反的值写入覆盖表，调用 `crate::dmi::widgets::set_override`；
7. 返回 `{"result":"OK"}`。

语义说明：

- 它只切换目标自身的 `visible` 参数，不读取状态记录，也不考虑上级遮挡；
  如果目标被上级隐藏，需要对上级再调用一次本接口；
- 它不检查目标当前是否可见或可用，因为它的用途正是在组件隐藏时把组件恢复出来；
- 它当帧完成，不进入 State 等待表；`call_dmi` 与控制台都可以直接调用；
- 新值从下一帧的绘制与状态记录开始生效；
  需要确认结果时，用 `check_widget_status` 的 complex 档查看 `visible`。

### 2.7 请求类型与命令转发（`src/dmi/call.rs`、`src/dmi/console.rs`）

```rust
/// 请求类型只剩两类：直接设置状态与只读观察。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DMIRequestType {
    /// 直接设置组件目标状态。 / Set widget state directly.
    State,
    /// 只读获取组件状态，不改动界面。 / Read state without touching the UI.
    Observation,
}
```

- `DMIRequestType::parse` 只接受大写 `STATE` 与 `OBSERVATION`；
  `ACCESS` 及其他值返回 `REQUEST_TYPE_INVALID`。
- `respond` 的分派：
  - `greet`、`list_widgets`、`check_widget_status` 交给 `interface` 模块；
  - `change_widget_status` 在同步入口上收到 `STATE` 时返回
    `RUNTIME_CHANNEL_REQUIRED`，收到其他类型时返回 `REQUEST_TYPE_UNSUPPORTED`；
  - `switch_widget_visibility` 直接交给 `interface` 模块，当帧完成；
  - 其余接口名返回 `INTERFACE_NOT_FOUND`。
- `execute` 的跨帧判断只剩一项：
  `change_widget_status` 且请求类型为 `STATE` 时交给 `state::start_state`；
  其余命令都在当帧组装应答并送回。
- `DMIConsole::pump` 删除 `access::step_sessions` 调用，只保留
  `state::step_sessions`；执行完本批命令后调用一次
  `ui.ctx().request_repaint()`，保证 `switch_widget_visibility` 写入的新值
  在下一帧绘制时生效。
- 删除 `src/dmi.rs` 中的 `pub mod access;` 与 `pub use access::DMIAction;`。

### 2.8 状态查询输出（`src/dmi/interface.rs`）

`status_response` 的字段组成改为：

| 详细等级 | 字段（按输出顺序） |
| --- | --- |
| simple | `result`、`widget_id`、`widget_name`、`widget_type`、`parent` |
| standard | 在 simple 基础上追加 `widget_text` 与类型专属字段 |
| complex | 在 standard 基础上追加 `enabled`、`visible`、`clicked`、`focused`、`changed` |

类型专属字段保持现有语义：

| 组件形态 | standard 档追加的字段 |
| --- | --- |
| 复选框 | `checked` |
| 独立单选框 | `selected` |
| 单选组父编号 | `current`、`options` |
| 下拉菜单父编号 | `current`、`options` |
| 滑块 | `value`、`minimum`、`maximum` |
| 按钮、标签、输入框、下拉子项、组头 | 无 |

- `widget_id` 与 `parent` 使用字符串形式的编号。
- `parent` 为 `"0"` 表示根组件。
- `rect` 不再输出，也不再保存。
- 已注册但从未被绘制的编号，仍返回 `TARGET_ID_INVALID`；
  该分支的 `reason` 改为 `Target id {id} invalid: the widget has not been drawn yet.`，
  建议改为 `Open the screen that contains widget {id}, wait one frame, then retry.`。
  这是运行时诊断信息，不属于格式错误，因此使用动态文案。
- `status_response` 的注释删除“OBSERVATION 与 ACCESS 共用”的说法，
  改为只服务于 `check_widget_status` 的 `OBSERVATION` 请求。

### 2.9 错误码总表

| 错误码 | 分类 | 文案来源 | 主要触发条件 |
| --- | --- | --- | --- |
| `COMMAND_JSON_INVALID` | 协议 | 静态 | 输入不是 JSON 对象，缺少四个信封字段，或字段类型不对 |
| `REQUEST_TYPE_INVALID` | 协议 | 静态 | `request_type` 不是 STATE 或 OBSERVATION |
| `COMPLEXITY_INVALID` | 协议 | 静态 | `complexity` 存在但不是 simple、standard、complex |
| `TARGET_ID_INVALID` | 协议或查询 | 静态与动态 | 编号无法解析；编号未登记；已登记但从未绘制 |
| `INTERFACE_NOT_FOUND` | 协议 | 静态 | 接口名不在五个已注册接口中 |
| `REQUEST_TYPE_UNSUPPORTED` | 协议 | 静态 | 接口存在，但不支持这种请求类型 |
| `TARGET_ID_MISMATCH` | 协议 | 静态 | 系统级接口使用了非 0 编号 |
| `CONSOLE_TIMEOUT` | 通道 | 静态 | 控制台命令进入队列后 10 秒内没有被绘制循环处理 |
| `RUNTIME_CHANNEL_REQUIRED` | 通道 | 静态 | 同步的 `call_dmi` 收到 `change_widget_status` 的 STATE 请求 |
| `ACTION_FAILED` | 修改 | 动态 | 组件不可见、不可用、位于收起的菜单中、上级阻挡、60 帧内无人消费，或者 `switch_widget_visibility` 遇到没有独立可见参数的下拉组头与单选组成员 |
| `ARGUMENT_NOT_FOUND` | 修改 | 动态 | 参数不在该组件的受理表内；`switch_widget_visibility` 收到附加参数 |
| `ARGUMENT_INVALID` | 修改 | 动态 | 参数类型不符，或取值不在候选内 |

检查顺序在文档中固定写出，避免调用方猜测：

1. 命令解析阶段依次检查 `request_type`、`interface`、`target_id`、`complexity`，
   遇到第一个问题就返回对应的协议错误；
2. 接口存在之后，检查请求类型是否受该接口支持；
3. 系统级接口检查目标编号是否为 0；
4. State 请求先做可操作性检查，再检查参数名、参数类型与参数取值；
5. `switch_widget_visibility` 先检查登记，再检查是否携带了附加参数。

`STATE_DENIED` 从代码、测试与文档中全部删除。
`interface.md` 中保留 `PROJECT_NAME_NOT_FOUND` 的说明段落，标明它是给未来接口预留的编号。
建议顺带修改两条静态建议，使它们与新的接口集合一致：

- `REQUEST_TYPE_INVALID` 的建议改为 `Use STATE or OBSERVATION in uppercase.`；
- `INTERFACE_NOT_FOUND` 的建议改为
  `Use greet, list_widgets, check_widget_status, change_widget_status or switch_widget_visibility.`；
- `REQUEST_TYPE_UNSUPPORTED` 的建议改为
  `Call this interface with its supported request type.`

### 2.10 文档结构

`build_docs/interface.md` 按以下顺序重写：

1. 应答结构：成功与失败的字段、三个详细等级各包含哪些字段、字段顺序；
2. 检查顺序：从命令解析到组件消费的固定顺序；
3. 接口清单：五个接口各自支持的请求类型、目标编号要求、是否跨帧；
4. 错误码总表：错误代码、分类、描述、建议、触发条件；
5. 修改类错误的文案模板：参数不在表内、参数值非法、组件不可见、
   组件不可用、菜单收起、上级阻挡、尚未绘制；
6. 命令与应答示例：每个详细等级各给一组成功与失败示例，
   并给出一条 `switch_widget_visibility` 的完整示例；
7. 备注：`PROJECT_NAME_NOT_FOUND` 是给未来接口预留的编号，
   当前 `greet` 不会返回它。

根目录 `README.md` 与 `README_zh-CN.md` 按以下顺序撰写：

1. 项目定位：面向大模型操作的界面实验项目，通过 JSON 命令查看与修改
   egui 组件；
2. 目录结构：`src/ui`、`src/dmi`、`demo`、`build_docs`、`docs` 各自的作用；
3. 快速开始：启动组件画廊、矩阵测试程序、门禁示例程序，以及运行时控制台的用法；
4. 一条最小的 OBSERVATION 命令、一条最小的 STATE 命令与一条
   `switch_widget_visibility` 命令示例；
5. 文档索引：接口错误列表、编号系统、设计系统、蓝图与计划目录；
6. 验证方式：`cargo test --workspace` 与矩阵驱动脚本的运行命令。

---

## 3. 文件改动清单

| 文件 | 改动内容 |
| --- | --- |
| `src/dmi/call.rs` | 调整失败应答字段；请求类型缩减为 STATE 与 OBSERVATION；分派新接口；修改静态建议；同步测试 |
| `src/dmi/observe.rs` | 删除快照的 `rect` 与 `response_rect`；删除 `with_actions`；同步测试 |
| `src/dmi/state.rs` | 删除最低档位与 `STATE_DENIED`；新增 `DMIValueError`、`DMIBlockCause`、`DMIFrameState` 与 `operation_block`；改写参数错误与超时文案；测试删除 Access 推进调用 |
| `src/dmi/access.rs` | 整份文件删除 |
| `src/dmi.rs` | 删除 `access` 模块声明与 `DMIAction` 再导出 |
| `src/dmi/console.rs` | 删除 Access 会话推进，只保留 State 等待表推进 |
| `src/dmi/interface.rs` | 改写 `status_response` 的分层字段；删除 `rect`；新增 `switch_widget_visibility` |
| `src/ui/id.rs` | 删除只为 Access 服务的 `located` 表与 `locate` 函数；同步测试 |
| `src/ui/widgets.rs` | 删除全部 Access 虚拟动作调用；补上复选框的 `clicked` 翻转；预检闭包改为返回结果；隐藏分支统一拒绝；删除全部矩形处理 |
| `demo/dmi_gallery/src/main.rs` | 请求类型下拉删除 ACCESS |
| `demo/dmi_matrix/drive.py` | 改成新规则：simple 档带错误码、无档位拒绝、无 `rect`、无 ACCESS、子项先展开再修改、测试可见性切换与禁用后的失败 |
| `demo/dmi_matrix/src/main.rs` | 只跟随库里字段变化做必要调整 |
| `demo/dmi_gate/Cargo.toml`、`demo/dmi_gate/src/main.rs` | 新增最小示例程序，演示隐藏、禁用、收起菜单与 `switch_widget_visibility` 的恢复过程 |
| `Cargo.toml` | 工作区成员加入 `demo/dmi_gate` |
| `docs/design-system.md` | 更新请求类型、状态查询字段分层、复杂度不再限制修改、可见性切换与 Access 删除 |
| `docs/id-system.md` | 删除 Access 与编号定位相关的段落，保留名称、复用、父子编号的说明 |
| `build_docs/interface.md` | 完整重写：分层规则、检查顺序、五个接口、全部错误码、动态文案模板与触发条件 |
| `README.md`、`README_zh-CN.md` | 从空文件补成项目说明、目录结构、启动方式、接口示例与文档索引 |
| `build_docs/structure.md` | 在实现完成后更新目录树与变更记录 |
| `build_docs/changelog/2026-12-05-dmi-supplement.md` | 实现完成后新增本次改动日志 |

---

## 4. 测试计划

### 4.1 单元测试

1. 失败分层：simple 只含 `result` 与 `error_code`，standard 追加 `reason`，
   complex 再追加 `suggestion`，键顺序与设计一致。
2. 解析失败统一按 standard 返回；`ACCESS` 请求类型返回 `REQUEST_TYPE_INVALID`。
3. 参数修改在 simple 档可用：给复选框写 `checked`、给下拉写 `current`
   都能成功，且不再出现 `STATE_DENIED`。
4. 可操作性检查的原因判定：
   目标自身隐藏、位于收起菜单、上级隐藏、自身禁用、上级禁用，
   以及 60 帧超时的尚未绘制，六类各一例。
5. 修改类错误的原因包含组件编号与名称，建议包含可直接执行的修正方法。
6. 下拉与单选组的非法 `current` 在原因中列出全部候选项。
7. 状态查询三个等级的字段集合与顺序；simple 不再含 `widget_text`，
   standard 不含 `enabled`，complex 不含 `rect`。
8. 状态记录快照不再有矩形字段，单选组父记录仍能给出 `current` 与 `options`。
9. `switch_widget_visibility`：
   - 可见组件调用后覆盖值为 false；
   - 再次调用后恢复为 true；
   - 对隐藏组件调用后可以继续用 `change_widget_status` 修改；
   - 携带附加参数返回 `ARGUMENT_NOT_FOUND`；
   - 未登记编号返回 `TARGET_ID_INVALID`；
   - 请求类型不是 STATE 时返回 `REQUEST_TYPE_UNSUPPORTED`；
   - 对单选组成员调用时返回 `ACTION_FAILED`，建议指向组父编号；
   - 对下拉组头调用时返回 `ACTION_FAILED`，建议指向最上层菜单编号；
   - 同步入口 `call_dmi` 可以直接调用并得到 `{"result":"OK"}`。
10. `change_widget_status`：
    - 对 `visible: false` 的组件返回 `ACTION_FAILED`，原因指向 `switch_widget_visibility`；
    - 对 `enabled: false` 的组件返回 `ACTION_FAILED`，原因说明没有恢复接口；
    - 同步入口仍然返回 `RUNTIME_CHANNEL_REQUIRED`。
11. 复选框的 `clicked` 触发在移除 Access 后仍然翻转绑定值，
    且下一帧不再重复翻转。
12. 删除 Access 后，`cargo test --workspace` 中不再有 Access 会话测试；
    其余既有测试按新规则更新后全部通过。

### 4.2 矩阵驱动脚本

`demo/dmi_matrix/drive.py` 改成新规则的验收脚本：

- `TABLES` 去掉最低档位，只保留参数名与写入方式；
- `PARAMS` 增加 `widget_id` 与 `parent`，删除 `rect`，删除 ACCESS；
- `expect_fail` 的 simple 形态改为 `result` 与 `error_code`；
- 状态查询的形状按新的三个等级核对；
- 逐目标循环只测试 `enabled: true` 与 `visible: true` 这类无副作用写入；
  `visible: false` 与 `enabled: false` 移到独立步骤，避免目标在后续步骤中不可操作；
- 独立步骤一：对一个可丢弃的按钮调用 `switch_widget_visibility` 隐藏它，
  等待一帧，断言 `change_widget_status` 返回 `ACTION_FAILED` 且原因包含
  `switch_widget_visibility`；再调用一次恢复，等待一帧，
  断言修改重新成功；
- 独立步骤二：对一个可丢弃的按钮写入 `enabled: false`，断言后续修改返回
  `ACTION_FAILED`；该步骤放在最后，因为可用性没有恢复接口；
- 独立步骤三：在菜单收起时修改下拉子项，断言 `ACTION_FAILED` 与原因片段；
  再给菜单父编号发送 `clicked: true` 展开，修改子项，断言成功；
- `extras` 删除原来的 ACCESS 抽查，保留空参数、未知编号、类型反例、
  已删除参数等检查。

### 4.3 验证命令

- `cargo test --workspace`
- `cargo clippy --workspace --all-targets`
- `cargo build -p dmi-matrix`
- `python3 demo/dmi_matrix/drive.py`
- 手动启动 `cargo run -p dmi-gate`，在终端依次输入：
  对正常按钮的合法修改、对禁用按钮的修改、
  用 `switch_widget_visibility` 隐藏一个按钮后再修改它（应返回 `HiddenSelf`）、
  再切换回来并修改成功、
  对收起下拉子项的修改与展开后的修改；
  核对四类失败原因与建议，并确认恢复路径可用。

---

## 5. 可能存在的问题与对策

| 风险 | 说明与对策 |
| --- | --- |
| `enabled: false` 写入后无法恢复 | 这是确认过的“无法恢复”设计；文档明确写出可用性没有恢复接口，只有应用侧能重新启用组件。测试把这条用例放在最后，避免污染后续步骤 |
| `visible: false` 写入后无法用旧接口恢复 | 新接口 `switch_widget_visibility` 专门负责恢复可见性；它的建议文案与 `HiddenSelf`、`HiddenAncestor` 的错误建议互相指向 |
| 新接口只切换自身参数 | `switch_widget_visibility` 不改变上级可见性与应用布局；如果目标被上级遮挡，调用方需要对上级再调用一次；如果目标由应用或布局隐藏，切换自身标记后仍可能不可见，应以 `check_widget_status` 的 `visible` 为准。文档与错误建议都写明这一点 |
| 同步与跨帧行为不一致 | `change_widget_status` 进入等待表，同步入口拒绝；`switch_widget_visibility` 当帧完成，同步入口可用。`interface.md` 的接口清单单独列出这一点，避免调用方混淆 |
| 移除 Access 后没有自动导航 | 打开下拉菜单改用父编号的 `clicked` 触发，直接选择改用父编号的 `current`；相关建议文案不再提 Access |
| 复选框点击语义丢失 | 原先由 Access 的虚拟动作完成翻转；移除后由 `trigger_click` 自己翻转绑定值，并补一条回归测试 |
| 状态快照有一帧延迟 | 目标自身的可见与可用状态由正在绘制的组件直接提供，没有延迟；上级状态读覆盖表与状态记录。下拉菜单是否展开由本帧是否绘制出子项决定 |
| `Response::visible` 会因滚出可视区域而为 false | 这是新规则的真实后果；此类组件同样返回 `ACTION_FAILED`，建议中提示先打开或滚动到包含该组件的界面 |
| 从未绘制的组件只能等 60 帧超时 | 保留超时机制，但文案改为“尚未绘制”，并给出打开对应界面的建议 |
| 矩阵脚本改动较大 | 先改库与单元测试，再改脚本；脚本按“状态查询、修改、复查、恢复”四段拆分，先跑通单个目标，再跑全量 |
| 文档描述容易与代码脱节 | 实现完成后统一重写 `interface.md`，并在 `docs/design-system.md`、`docs/id-system.md` 中用同一套描述；变更日志记录最终规则 |

---

## 6. 本蓝图不做

- 不增加 `switch_widget_enabled` 或其他恢复可用性的接口。
- 不恢复 `widget_function`、`hovered`、`pressed` 等已删除参数。
- 不增加新的请求类型；请求类型只剩 STATE 与 OBSERVATION。
- 不引入按帧号清理注册表或状态记录的机制。
- 不新增 trait，不拆分新的功能模块文件。
- 不改变 `greet` 与 `list_widgets` 的分层内容。

---

## 7. 已确认的决定（2026-12-05）

1. `change_widget_status` 按“无法恢复”的方向实现：
   允许写入 `visible: false` 与 `enabled: false`，写入后组件对该接口不可操作；
   可见性由新接口 `switch_widget_visibility` 恢复，可用性只能由应用恢复。
2. complex 档保留 `clicked`、`focused`、`changed`。
3. simple 档输出 `widget_id`、`widget_name`、`widget_type`、`parent`。
4. `README.md` 用英文，`README_zh-CN.md` 用中文。
5. 移除 Access 类型接口，并删除它依赖的虚拟动作、会话与编号定位能力。

---

## 8. 执行顺序

每一步都要能单独编译并通过当时的测试，方便用户逐步检查。

1. 修改 `src/dmi/call.rs`：失败分层与对应测试。
2. 在 `src/dmi/interface.rs` 增加 `switch_widget_visibility`，
   并在 `src/dmi/call.rs` 接通当帧分派与测试。
3. 一次性删除 Access：
   `src/dmi/access.rs`、`src/dmi.rs` 的模块声明、
   `src/dmi/console.rs` 的会话推进、`src/dmi/observe.rs` 的 `with_actions`、
   `src/ui/widgets.rs` 的虚拟动作调用、`src/ui/id.rs` 的定位表、
   `src/dmi/call.rs` 的请求类型与分派、`src/dmi/state.rs` 测试中的会话推进；
   同时更新 `demo/dmi_gallery` 与驱动脚本里的 ACCESS 用例。
4. 修改 `src/dmi/state.rs` 与 `src/ui/widgets.rs`：
   删除档位限制，新增可操作性检查与 `DMIFrameState`，
   改写参数错误、超时文案、隐藏分支与复选框翻转；
   同时删除 `src/dmi/observe.rs` 与组件层的矩形处理。
5. 修改 `src/dmi/interface.rs` 的状态查询分层输出与测试。
6. 新增 `demo/dmi_gate`，更新 `demo/dmi_matrix` 与驱动脚本的新规则用例。
7. 重写 `build_docs/interface.md`，更新 `docs/design-system.md`、
   `docs/id-system.md`，补写两份 README。
8. 运行验证命令，更新 `build_docs/structure.md` 与变更日志。
9. 向用户说明改动位置、作用与一条英文提交信息，由用户自行提交。
