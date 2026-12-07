# DMI 接口说明

本文件说明 DMI 的应答结构、检查顺序、五个接口、全部错误码与常见失败的文案模板。
表中英文引号内的文字是程序实际返回的原文，括号内是中文说明。
所有定义以当前代码为准；详细等级只决定应答里出现多少字段，
不再限制哪些参数可以修改。

## 1 应答结构与详细等级

成功的应答以 `{"result":"OK", ...}` 开头，`result` 始终排在第一位。

失败的应答以 `{"result":"FAILED", ...}` 开头，字段随详细等级增加：

| 详细等级 | 失败应答包含的字段（按输出顺序） |
| --- | --- |
| simple | `result`、`error_code` |
| standard | `result`、`error_code`、`reason` |
| complex | `result`、`error_code`、`reason`、`suggestion` |

- `error_code` 从 simple 档开始出现，最简应答也能判断失败类型。
- `reason` 是完整句子的失败原因，standard 档开始出现。
- `suggestion` 是一条可以直接执行的修改建议，只在 complex 档出现。
- 命令本身解析失败时无法得知请求的详细等级，统一按 standard 档返回。
- 命令解析成功后，按命令自带的 `complexity` 字段裁剪失败应答。
- 成功应答的字段由各接口自行定义，与失败应答的分层规则无关。

## 2 检查顺序

程序按下面的顺序检查一条命令，遇到第一个问题就返回对应的错误码：

1. 解析 JSON 对象，并依次检查 `request_type`、`interface`、`target_id`、
   `complexity` 四个字段是否存在且类型正确；
2. 检查 `interface` 是否存在对应的实现；
3. 检查该接口是否支持请求使用的 `request_type`；
4. 系统级接口检查 `target_id` 是否为 0；
5. `check_widget_status` 检查编号是否登记、是否已经有状态记录；
6. `change_widget_status` 先做可操作性检查，再检查参数名、参数类型与参数取值；
7. `switch_widget_visibility` 先检查编号是否登记，再检查是否携带附加参数，
   最后检查目标是否拥有独立的可见参数。

## 3 接口清单

| 接口 | 请求类型 | 目标编号 | 是否需要跨帧 | 作用 |
| --- | --- | --- | --- | --- |
| `greet` | OBSERVATION | 固定 0 | 否 | 自检问候 |
| `list_widgets` | OBSERVATION | 固定 0 | 否 | 列出注册表全部条目 |
| `check_widget_status` | OBSERVATION | 组件编号 | 否 | 读取组件状态 |
| `change_widget_status` | STATE | 组件编号 | 是 | 修改组件状态 |
| `switch_widget_visibility` | STATE | 组件编号 | 否 | 切换目标自身的可见参数 |

`change_widget_status` 需要等组件在下一次绘制时消费请求，因此只能通过运行时控制台发送；
同步的 `call_dmi` 函数收到它会返回 `RUNTIME_CHANNEL_REQUIRED`。
其余四个接口都可以在 `call_dmi` 中当帧完成。

### 3.1 `greet`

- 请求类型：OBSERVATION；`target_id` 固定为 0。
- simple：返回 `greet_text`。
- standard：追加 `project_name`。
- complex：再追加 `dependencies`。

### 3.2 `list_widgets`

- 请求类型：OBSERVATION；`target_id` 固定为 0。
- 三个等级都返回 `widgets` 数组，元素按注册顺序排列。
- simple：每项包含 `id`、`name` 与 `type`。
- standard：在 simple 基础上追加 `widget_text`。
- complex：在 standard 基础上追加 `parent`。
- 不再返回 `count`；需要总数时读取数组长度。
- 测试脚本用这个接口枚举全部目标编号；需要层级时使用 complex。

### 3.3 `check_widget_status`

- 请求类型：OBSERVATION；目标是已登记的组件编号。
- 输出字段见第 4 节。
- 编号未登记，或者编号已登记但组件从未被绘制过，返回 `TARGET_ID_INVALID`。

### 3.4 `change_widget_status`

- 请求类型：STATE；目标是已登记的组件编号。
- 在命令中附加想修改的参数，参数名与 `check_widget_status` 的输出字段同名。
- 所有可修改参数在 simple、standard、complex 三个等级下都能写入。
- 参数受理表见第 5 节。
- 目标或上级不可见、不可用，或者目标位于收起的下拉菜单中时，
  返回带具体原因的 `ACTION_FAILED`。
- 参数名不在受理表内返回 `ARGUMENT_NOT_FOUND`；
  参数类型或取值不合法返回 `ARGUMENT_INVALID`。
- 请求在 60 帧内没有被组件消费时，返回“尚未绘制”的 `ACTION_FAILED`。
- 不携带任何参数时，只要编号已登记就立即返回 `{"result":"OK"}`。

### 3.5 `switch_widget_visibility`

- 请求类型：STATE；目标是已登记的组件编号。
- 只需要四个基本字段，不接受任何附加参数。
- 把目标自身的 `visible` 覆盖值取反：当前为 true 就写 false，
  当前为 false 就写 true；没有覆盖值时按 true 处理。
- 只切换目标自身的参数，不改变任何上级的可见性，也不考虑应用布局是否隐藏。
- 单选组成员与下拉组头没有独立可见性，调用时返回 `ACTION_FAILED`，
  建议改为对组父编号或最上层菜单调用。
- 成功应答只有 `{"result":"OK"}`；新值从下一帧开始生效。
- 它当帧完成，`call_dmi` 与控制台都能直接调用。

## 4 状态查询字段

| 详细等级 | 字段（按输出顺序） |
| --- | --- |
| simple | `result`、`widget_id`、`widget_name`、`widget_type`、`parent`、`widget_text` |
| standard | 在 simple 基础上追加类型专属字段 |
| complex | 在 standard 基础上追加 `enabled`、`visible`、`clicked`、`focused`、`changed` |

- `widget_id` 与 `parent` 都是字符串形式的编号；根组件的 `parent` 为 `"0"`。
- `widget_text` 对下拉菜单与单选组父编号等于当前的 `current`；
  对滑块等于标签文字，滑块没有标签时等于数值的文本形式。

类型专属字段只在 standard 与 complex 档出现：

| 组件形态 | 追加字段 |
| --- | --- |
| 复选框 | `checked` |
| 独立单选框 | `selected` |
| 单选组父编号 | `current`、`options` |
| 下拉菜单父编号 | `current`、`options` |
| 滑块 | `value`、`minimum`、`maximum` |
| 按钮、标签、输入框、下拉子项、下拉组头 | 无 |

`rect` 已经从状态记录与应答中删除；位置信息不再通过 DMI 提供。

## 5 修改参数与受理表

所有可修改参数在任何详细等级下都可以写入。详细等级只决定失败应答携带多少字段。

| 参数 | 类型 | 写入语义 |
| --- | --- | --- |
| `widget_text` | 字符串 | 输入框写入绑定文本；其余组件写入状态覆盖表，同时影响绘制与上报 |
| `checked` | 布尔 | 只用于复选框，直接写入绑定值 |
| `selected` | 布尔 | 只用于独立单选框，写入覆盖表并影响上报 |
| `current` | 字符串 | 只用于下拉菜单与单选组父编号，直接写入绑定值；必须与某个选项文字或成员标签完全一致 |
| `value` | 数值 | 只用于滑块，直接写入绑定值；超出范围时由滑块自己收敛到边界，不视为错误 |
| `enabled` | 布尔 | 写入覆盖表，同时影响绘制、交互判定与上报 |
| `visible` | 布尔 | 写入覆盖表，值为 false 时组件跳过绘制 |
| `clicked` | 布尔 | 一次性触发，等价于完成一次点击；不进入覆盖表 |
| `focused` | 布尔 | 写入覆盖表；值为 true 时同时请求键盘焦点 |
| `changed` | 布尔 | 一次性触发，等价于完成一次数据变更；不进入覆盖表 |

只读或不存在的参数一律返回 `ARGUMENT_NOT_FOUND`，包括
`widget_id`、`widget_name`、`widget_type`、`parent`、`options`、
`minimum`、`maximum`，以及已经从接口中删除的
`widget_function`、`hovered`、`pressed`、`rect`。

各组件实际接受的参数如下表；“写入”表示受理，“拒绝”表示返回 `ARGUMENT_NOT_FOUND`：

| 参数 | 按钮 | 标签 | 输入框 | 复选框 | 独立单选 | 组成员 | 单选组父 | 下拉父 | 下拉子/孙 | 组头 | 滑块 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `widget_text` | 写入 | 写入 | 写入 | 写入 | 写入 | 写入 | 拒绝 | 拒绝 | 写入 | 写入 | 写入 |
| `checked` | 拒绝 | 拒绝 | 拒绝 | 写入 | 拒绝 | 拒绝 | 拒绝 | 拒绝 | 拒绝 | 拒绝 | 拒绝 |
| `selected` | 拒绝 | 拒绝 | 拒绝 | 拒绝 | 写入 | 拒绝 | 拒绝 | 拒绝 | 拒绝 | 拒绝 | 拒绝 |
| `current` | 拒绝 | 拒绝 | 拒绝 | 拒绝 | 拒绝 | 拒绝 | 写入 | 写入 | 拒绝 | 拒绝 | 拒绝 |
| `value` | 拒绝 | 拒绝 | 拒绝 | 拒绝 | 拒绝 | 拒绝 | 拒绝 | 拒绝 | 拒绝 | 拒绝 | 写入 |
| `enabled` | 写入 | 写入 | 写入 | 写入 | 写入 | 拒绝 | 写入 | 写入 | 写入 | 拒绝 | 写入 |
| `visible` | 写入 | 写入 | 写入 | 写入 | 写入 | 拒绝 | 写入 | 写入 | 写入 | 拒绝 | 写入 |
| `clicked` | 写入 | 拒绝 | 写入 | 写入 | 写入 | 写入 | 拒绝 | 写入 | 写入 | 拒绝 | 写入 |
| `focused` | 写入 | 拒绝 | 写入 | 写入 | 写入 | 写入 | 拒绝 | 写入 | 拒绝 | 拒绝 | 写入 |
| `changed` | 拒绝 | 拒绝 | 写入 | 写入 | 写入 | 写入 | 拒绝 | 写入 | 写入 | 拒绝 | 写入 |

单选组成员与下拉组头的 `enabled`、`visible` 跟随它们的上级，因此不能单独修改；
需要改整组或整张菜单时，对组父编号或菜单父编号操作。

### 5.1 可见与可用状态的后果

- `visible: false` 可以让组件隐藏。隐藏之后，`change_widget_status` 对它的任何修改
  都返回 `ACTION_FAILED`；用 `switch_widget_visibility` 可以把目标自身的可见值切回 true。
- `enabled: false` 可以让组件禁用。禁用之后，`change_widget_status` 对它的任何修改
  都返回 `ACTION_FAILED`；DMI 没有恢复可用性的接口，只能由应用重新启用。
- 上级不可见或不可用时，目标的修改同样返回 `ACTION_FAILED`，原因中写明阻挡的上级编号。
- 目标位于收起的下拉菜单中时，修改返回 `ACTION_FAILED`；
  可以给菜单父编号发送 `clicked: true` 展开菜单，或者直接修改菜单的 `current`。

## 6 错误码总表

| 错误代码 | 描述（程序原文） | 建议（程序原文） | 触发条件 |
| --- | --- | --- | --- |
| `COMMAND_JSON_INVALID` | "Command JSON invalid."（命令 JSON 不合法） | "Send a full JSON object with request_type, interface, target_id, complexity."（发送包含四个字段的完整 JSON 对象） | 输入不是合法 JSON；不是 JSON 对象；缺少四个信封字段中的任意一个；字段类型不正确。 |
| `REQUEST_TYPE_INVALID` | "Request type unknown."（请求类型无法识别） | "Use STATE or OBSERVATION in uppercase."（使用大写的 STATE 或 OBSERVATION） | `request_type` 不是 STATE 或 OBSERVATION，包括小写与大小写混用；`ACCESS` 已经移除，同样触发本错误。 |
| `COMPLEXITY_INVALID` | "Complexity value invalid."（详细等级取值不合法） | "Use simple, standard or complex in lowercase."（使用小写的三个等级） | `complexity` 存在，但不是 simple、standard、complex。 |
| `TARGET_ID_INVALID` | "Target id invalid."（目标编号不合法） | "Use an integer or dotted id such as 0 or 1.2."（使用整数或点分编号） | 编号无法解析，例如负数、非数字片段、超过 4 层小数、两层以上小数没有写成字符串；编号未登记；`check_widget_status` 的目标已登记但从未绘制过。 |
| `INTERFACE_NOT_FOUND` | "Interface not found."（找不到对应接口） | "Use greet, list_widgets, check_widget_status, change_widget_status or switch_widget_visibility."（使用五个已注册接口之一） | `interface` 不是五个已注册接口之一。 |
| `REQUEST_TYPE_UNSUPPORTED` | "Interface mode unsupported."（该接口不支持这种请求类型） | "Call this interface with its supported request type."（用该接口支持的请求类型调用） | 接口存在，但请求类型不匹配。 |
| `TARGET_ID_MISMATCH` | "Target id not accepted."（该接口不接受这个目标编号） | "System interfaces take target id 0."（系统级接口使用 0 号） | `greet` 或 `list_widgets` 收到非 0 目标编号。 |
| `CONSOLE_TIMEOUT` | "Console timeout."（控制台等待超时） | "Check that the app calls DMIConsole::pump each frame."（检查每帧是否调用 pump） | 控制台命令进入队列后，界面在 10 秒内没有处理它。硬编码调用不会产生本错误。 |
| `RUNTIME_CHANNEL_REQUIRED` | "This request type requires the runtime console channel."（该请求需要运行时控制台通道） | "Send this command through the runtime console."（通过运行时控制台发送） | 同步的 `call_dmi` 收到 `change_widget_status` 的 STATE 请求。 |
| `ACTION_FAILED` | "Failed to operate widget {id} \"{name}\": ..."（操作失败，原因随具体情况变化） | 随具体原因变化（见第 7 节） | 目标或上级隐藏、目标或上级禁用、目标位于收起菜单、60 帧内无人消费，或者 `switch_widget_visibility` 遇到没有独立可见参数的组件。 |
| `ARGUMENT_NOT_FOUND` | "Widget {id} \"{name}\" does not accept argument \"{arg}\"."（组件不接受这个参数） | "Remove \"{arg}\". Widget {id} accepts: {list}."（删去该参数，并给出受理列表） | 参数不在组件受理表内；`switch_widget_visibility` 收到任何附加参数。 |
| `ARGUMENT_INVALID` | "Widget {id} \"{name}\" rejected argument \"{arg}\": {detail}."（参数值不合法） | 随具体原因变化 | 参数类型不符，或者取值不在允许范围内。 |

`STATE_DENIED` 已经删除；任何可修改参数都不再受详细等级限制。

## 7 修改类错误的文案模板

### 7.1 `ACTION_FAILED`

| 原因 | `reason` | `suggestion` |
| --- | --- | --- |
| 自身因 visible 覆盖值为 false 而隐藏 | `Failed to operate widget {id} "{name}": the widget is hidden because its visible flag is false.` | `Use switch_widget_visibility on widget {id} to make it visible.` |
| 自身由应用或布局隐藏 | `Failed to operate widget {id} "{name}": the widget is hidden by the application or its layout, not by a DMI visible flag.` | `Ask the application to show widget {id}; switch_widget_visibility cannot change layout visibility.` |
| 位于收起的下拉菜单 | `Failed to operate widget {id} "{name}": the widget is inside a closed dropdown menu (menu widget {menu}).` | 叶子选项：`Send a STATE command with "clicked": true to widget {menu} to open the menu, or set widget {menu}'s "current" argument to "{text}".`；组头：`Send a STATE command with "clicked": true to widget {menu} to open the menu.` |
| 自身被禁用 | `Failed to operate widget {id} "{name}": the widget is disabled because its enabled flag is false.` | `Ask the application to enable widget {id}. DMI has no interface to re-enable a disabled widget.` |
| 上级因 visible 覆盖值为 false 而隐藏 | `Failed to reach widget {id}: ancestor widget {ancestor} "{ancestor_name}" is hidden by its visible flag.` | `Use switch_widget_visibility on widget {ancestor} to make it visible.` |
| 上级由应用或布局隐藏 | `Failed to reach widget {id}: ancestor widget {ancestor} "{ancestor_name}" is hidden by the application or its layout.` | `Ask the application to show widget {ancestor}; switch_widget_visibility cannot change layout visibility.` |
| 上级被禁用 | `Failed to reach widget {id}: ancestor widget {ancestor} "{ancestor_name}" is disabled.` | `Ask the application to enable widget {ancestor}. DMI has no interface to re-enable a disabled widget.` |
| 60 帧内一直没有绘制 | `Failed to operate widget {id} "{name}": the widget has not been drawn by the application.` | `Open the screen that contains widget {id}, wait one frame, then retry.` |
| `switch_widget_visibility` 遇到没有独立可见参数的组件 | `Widget {id} "{name}" does not have an independent visible parameter.` | `Call switch_widget_visibility on widget {alternative} instead.`（单选组成员指向组父编号，下拉组头指向最上层菜单编号） |

### 7.2 `ARGUMENT_NOT_FOUND`

- `reason`：`Widget {id} "{name}" does not accept argument "{arg}".`
- `suggestion`：`Remove "{arg}". Widget {id} accepts: {list}.`
- `{list}` 是该组件受理表中全部参数名按表内顺序连接的结果。

### 7.3 `ARGUMENT_INVALID`

类型不符时：

- `reason`：`Widget {id} "{name}" rejected argument "{arg}": expected a JSON boolean, received a string.`
- `suggestion`：`Pass a JSON boolean value for "{arg}".`

下拉菜单的 `current` 不在候选中时：

- `reason` 会列出全部选项，例如
  `Widget 5 "theme_selector" rejected argument "current": "紫色" is not one of the options (浅色, 深色, 蓝色).`
- `suggestion`：`Pass one of these options exactly as shown: 浅色, 深色, 蓝色.`

单选组父编号的 `current` 不在成员标签中时：

- `reason` 会列出全部成员标签，例如
  `Widget 4 "quality_radio" rejected argument "current": "超高画质" is not one of this group's member labels (低画质, 中画质, 高画质).`
- `suggestion`：`Pass one of these labels exactly as shown: 低画质, 中画质, 高画质.`

### 7.4 其他动态文案

- `check_widget_status` 遇到已登记但从未绘制的编号：
  - `reason`：`Target id {id} invalid: the widget has not been drawn yet.`
  - `suggestion`：`Open the screen that contains widget {id}, wait one frame, then retry.`
- `switch_widget_visibility` 携带附加参数：
  - `reason`：`Interface switch_widget_visibility does not accept argument "{arg}".`
  - `suggestion`：`Remove "{arg}" and send only request_type, interface, target_id and complexity.`

## 8 命令与应答示例

### 8.1 状态查询

```json
{"request_type":"OBSERVATION","interface":"check_widget_status","target_id":3,"complexity":"simple"}
{"result":"OK","widget_id":"3","widget_name":"notify_checkbox","widget_type":"checkbox","parent":"0"}
```

```json
{"request_type":"OBSERVATION","interface":"check_widget_status","target_id":3,"complexity":"standard"}
{"result":"OK","widget_id":"3","widget_name":"notify_checkbox","widget_type":"checkbox","parent":"0","widget_text":"开启通知","checked":true}
```

```json
{"request_type":"OBSERVATION","interface":"check_widget_status","target_id":3,"complexity":"complex"}
{"result":"OK","widget_id":"3","widget_name":"notify_checkbox","widget_type":"checkbox","parent":"0","widget_text":"开启通知","checked":true,"enabled":true,"visible":true,"clicked":false,"focused":false,"changed":false}
```

### 8.2 修改成功

```json
{"request_type":"STATE","interface":"change_widget_status","target_id":3,"complexity":"simple","checked":true}
{"result":"OK"}
```

### 8.3 隐藏后修改被拒绝

```json
{"request_type":"STATE","interface":"change_widget_status","target_id":3,"complexity":"complex","widget_text":"新文本"}
{"result":"FAILED","error_code":"ACTION_FAILED","reason":"Failed to operate widget 3 \"notify_checkbox\": the widget is hidden because its visible flag is false.","suggestion":"Use switch_widget_visibility on widget 3 to make it visible."}
```

### 8.4 参数名不被接受

```json
{"request_type":"STATE","interface":"change_widget_status","target_id":3,"complexity":"complex","rect":{"x":1}}
{"result":"FAILED","error_code":"ARGUMENT_NOT_FOUND","reason":"Widget 3 \"notify_checkbox\" does not accept argument \"rect\".","suggestion":"Remove \"rect\". Widget 3 accepts: checked, widget_text, enabled, visible, clicked, focused, changed."}
```

### 8.5 可见性切换

```json
{"request_type":"STATE","interface":"switch_widget_visibility","target_id":3,"complexity":"simple"}
{"result":"OK"}
```

再次发送同一条命令即可切回可见。切换后的值从下一帧开始生效，
需要确认时用 `check_widget_status` 的 complex 档查看 `visible`。

### 8.6 失败应答的三级形态

```json
{"result":"FAILED","error_code":"ARGUMENT_INVALID"}
{"result":"FAILED","error_code":"ARGUMENT_INVALID","reason":"Widget 3 \"notify_checkbox\" rejected argument \"checked\": expected a JSON boolean, received a string."}
{"result":"FAILED","error_code":"ARGUMENT_INVALID","reason":"Widget 3 \"notify_checkbox\" rejected argument \"checked\": expected a JSON boolean, received a string.","suggestion":"Pass a JSON boolean value for \"checked\"."}
```

## 9 补充说明

- 计划文档里出现过的 `PROJECT_NAME_NOT_FOUND` 目前不会发生：
  `greet` 的项目名称来自编译期常量。该错误代码保留给将来需要动态查询的程序接口。
- 错误代码不受详细等级影响；失败应答从 simple 档开始就包含 `error_code`。
- 命令字符串解析失败统一按 standard 档返回，因此至少包含
  `result`、`error_code`、`reason`。
- 详细等级不再限制参数修改；simple 档同样可以修改 `checked`、`current`、
  `visible` 等参数，只是失败时看到的信息更少。
