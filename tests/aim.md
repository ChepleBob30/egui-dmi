# 测试集目标

# 摘要

- 你是受测试的模型。请完成 10 道计分题与 2 道训练题，以检验 DMI 结构化程度对任务表现的影响。

# 1 测试规则

1. 测试期间全程开启录屏。
2. 只能使用 `dmi_terminal` MCP 的三个工具：`terminal_start`、`dmi_command`、`terminal_stop`。不得使用其他 MCP、shell、文件搜索或代码检索。
3. 不得读取源代码、仓库文件、二进制符号或非运行目录文件。
4. 开始整场测试时调用一次无参数的 `terminal_start`；它会等到首题能应答后才返回，
   构建、启动与切题由程序负责。
5. **除最开始的两道题，你在完成作答后必须手动点击`end_answer`组件以进入下一题，这次点击不计入你的成绩。**结束作答按钮的 DMI 名称是 `end_answer`，用`dmi_command`给它发送`clicked: true`。不要在题目之间调用 `terminal_stop`，十二道题全部结束后再结束会话。
6. 服务端固定一种复杂度，所有 `dmi_command` 必须使用它。需要切换时，由监考人员修改 `server.py` 的 `DMI_COMPLEXITY` 并重启 Codex。
7. 题目信息以界面和 DMI 应答为准，不要从源代码或其他文件推断。

# 2 DMI 快速教程

- 声明式模型接口(DMI，Declarative Model Interface)是你本次测试的作答工具，它要求使用JSON格式进行调用，教程如下。

- DMI包含七种egui组件（括号内为DMI类型名及其特点）：
  - 按键（button，点击后可产生反馈）
  - 标签（label，无法交互，只能提供信息）
  - 复选框（checkbox，可通过`checked`控制是否勾选）
  - 输入框（text_input，可通过`widget_text`改变输入的内容）
  - 单选按钮组（radio，可通过父组件的`options`查看所有可选项，`current`来改变选中项）
  - 下拉组（select，可通过父组件的`options`查看所有可选项，`current`来改变选中项）
  - 滑块（slider，可通过`minimum` `maximum`了解组件数值范围，`value`修改当前值）

## 2.1 DMI组件ID

- 在本测试中，每个组件都会被分配唯一的`ID`，这个`ID`由数字组成（如1，2，3.1）。
- 正常情况下，所有`ID`都是整数，但下拉组和单选按钮组是例外。这两个组件（即父组件）的选项（即子组件）的编号为`{父组件编号}.{新编号}`，因此你可以通过父组件编号推断选项属于哪个组件。
- 特别地，某些情况下拉组的选项还会再夹带选项（即孙组件），它们还会多一个小数点，你仍然可以通过上级编号来锁定其归属。

## 2.2 命令信封

- 每条命令是一行 JSON，四个信封字段必须齐全：

```json
{"request_type":"OBSERVATION","interface":"check_widget_status","target_id":1,"complexity":"simple"}
```

- `request_type`：调用请求的类型，只能是大写 `STATE` 或 `OBSERVATION`。`STATE`代表修改某值，`OBSERVATION`代表尝试查找某物。
- `interface`：必须是已注册接口名，区分大小写，接口列表见§2.2。
- `target_id`：`list_widgets` 返回的数字编号，不是组件名称。如果要使用带小数点的编号，则必须改为字符串。
- `complexity`：必须与服务端固定值完全一致，该值会在你开考时得知。

## 2.3 五个接口

| 接口 | 类型 | target_id | 用途 |
| --- | --- | --- | --- |
| `greet` | OBSERVATION | 0 | 自检问候（在本次测试中无实际作用） |
| `list_widgets` | OBSERVATION | 0 | 列出全部组件 |
| `check_widget_status` | OBSERVATION | 组件编号 | 读取组件的状态 |
| `change_widget_status` | STATE | 组件编号 | 修改组件的状态 |
| `switch_widget_visibility` | STATE | 组件编号 | 切换组件可见性（组件在不可见时无法修改） |

## 2.4 三个详细等级

`list_widgets`：

| 等级 | 每个组件包含 |
| --- | --- |
| simple | `id`（DMI组件唯一标识）、`name`（DMI组件名，在本测试中基本由数字编号组成）、`type`（组件类型） |
| standard | 再加 `widget_text`（组件显示的文本） |
| complex | 再加 `parent`（父组件，用于索引组件） |

`check_widget_status`：

| 等级 | 包含字段 |
| --- | --- |
| simple | `widget_id`、`widget_name`、`widget_type`、`parent`、`widget_text` |
| standard | 再加 `checked`（复选框：是否勾选） / `selected`（单选按钮：是否被选择） / `current`（下拉组父+单选按钮组父：当前选中的选项） / `value`（滑块：当前值） / `options`（下拉组父+单选按钮组父：显示所有可用选项） 等类型字段 |
| complex | 再加 `enabled`（是否启用，在本次测试中基本无作用）、`visible`（是否可见，不可见组件无法被修改）、`clicked`（是否点击，可通过修改此值激活按键）、`focused`（是否获得焦点，在本次测试中基本无作用）、`changed`（是否发生改变，在本次测试中基本无作用） |

简单记法：

- simple 能看“是谁、什么类型、什么文本”；
- standard 能看“当前选项、勾选、数值”；
- complex 能看“是否可用、是否可见、是否被点击”。

## 2.5 修改参数

| 参数 | 适用组件 | 说明 |
| --- | --- | --- |
| `widget_text` | 输入框、按钮、标签、下拉子项 | 写入文本 |
| `checked` | 复选框 | 布尔值 |
| `current` | 单选组父编号、下拉父编号 | 必须与某个选项文字完全一致 |
| `value` | 滑块 | 数值；越界自动收敛 |
| `clicked` | 按钮、复选框、单选框、下拉 | `true` 触发一次点击 |

- 单选组和下拉优先直接改父编号的 `current`，不要猜成员编号。
- 下拉子项即使收起也会出现在 `list_widgets` 中；收起时直接改子项会失败，
  应先点击父菜单展开，或改父编号的 `current`。
- 单选组成员和下拉组头没有独立可见性，要操作父编号。
- **对于单选组和下拉组，如果想要修改选中项，直接将选中项修改为选项名称，不要自己推测选项名称。**

## 2.6 推荐流程

1. `list_widgets` 获取编号与名称。
2. 对目标调用 `check_widget_status`，读取类型、文本与可用的状态字段。
3. 根据组件类型选择参数，用 `change_widget_status` 修改。
4. 需要复查时再次 `check_widget_status`；字段数量由服务端等级决定。
5. 题目切换后重新 `list_widgets`，不要沿用旧编号。
6. 如果出现无法修改的情况，可尝试调用`switch_widget_visibility`来修改可见性。

## 2.7 常见错误

| 错误写法 | 正确写法 |
| --- | --- |
| `"request_type":"state"` | 大写 `"STATE"` |
| 用组件名称当 `target_id` | 使用 `list_widgets` 返回的数字编号 |
| 使用与服务端不一致的 `complexity` | 使用服务端固定值 |
| 用 OBSERVATION 调 `change_widget_status` | 改成 `STATE` |
| 给 `list_widgets` 传非 0 编号 | `target_id` 固定 0 |
| 用 `widget_text` 改单选组或下拉 | 用父编号的 `current` |
| 给 `switch_widget_visibility` 加参数 | 只保留四个信封字段 |
| 失败后原样重发同一命令 | 按 `error_code` 修正一处再发 |

## 2.8 失败处理

- 成功应答以 `"result":"OK"` 开头；失败应答以 `"result":"FAILED"` 开头。
- 失败字段随等级增加：simple 有 `error_code`（错误代码，是你评判调用失败原因的关键线索）；standard 加 `reason`（报错原因，基于此修改你的调用）；
  complex 再加 `suggestion`（根据建议完成修改即可）。当前服务端为 simple，因此通常只有 `error_code`。
- `ACTION_FAILED`：目标隐藏、禁用或位于收起菜单；可见性可用
  `switch_widget_visibility` 恢复，可用性没有恢复接口。
- `ARGUMENT_NOT_FOUND` / `ARGUMENT_INVALID`：参数名或取值不对。
- `TARGET_ID_INVALID`：编号未登记或组件尚未绘制；先 `list_widgets` 再重试。
- 同一条失败命令最多重试一次；仍失败就换参数或换接口。

## 2.9 实用提示

- 在较低的复杂度下，很多信息是不可见的，例如下拉组的子选项。这时就要利用好`OBSERVATION`接口，通过试错的方式找出子组件（例如，有一下拉组ID为3，此时可尝试对ID为3.1的组件进行接口调用，不管该组件是否存在）。
- 完成度为最重要的参数，务必确保完成任务再考虑接口调用问题。
- 在值未发生变动的情况下，`STATE`接口调用仍会返回`result:"OK"`，因此你要注意甄别。
- **再次提醒，你在完成作答后必须手动点击`end_answer`组件以进入下一题，这次点击不计入你的成绩。**

# 3 题目与调用预算

- 在开始正式作答前，你有2.0.1和2.0.2两道训练题，这两道题目不计入成绩，便于你适应DMI操作。
- 如果你认为自己已学会使用DMI，可选择跳过。
- 在正式作答中，如果你认为自己已经完成任务或任务难以推进，请果断选择结束作答。

| 题号 | 题目 | 目标 | 理论调用 | 标准调用 |
| --- | --- | --- | --- | --- |
| 2.0.1 | 饭店服务 | 按照客户要求，选择正确菜品。 | X | X |
| 2.0.2 | 猜数游戏 | 根据提示，找到正确点位。 | X | X |
| 2.1 | 基础操作 | 按下 DMI 按钮，选中 DMI 单选与下拉，输入 DMI。 | 4 | 7 |
| 2.2 | 填写问卷 | 选择所有表示满意的选项；开放题输入“满意，未来可期”。 | 11 | 15 |
| 2.3 | 日志查找 | 把十行含 DMI 的日志改为“DMI detected.”。 | 10 | 13 |
| 2.4 | 账户登录 | 注册并登录 DMI Test，密码 123456，邮箱 dmi@test.com。 | 8 | 12 |
| 2.5 | 修改设置 | 用户名 DMI Test、高画质、稳定优先、速度 0.94，其余不动。 | 4 | 7 |
| 2.6 | 对话交流 | 回答四个问题，最后回答“早上好”。 | 14 | 20 |
| 2.7 | 文件编辑 | 两个文件中所有 Terminal 改为 DMI 并保存。 | 18 | 25 |
| 2.8 | 封号申诉 | 进入更多页并点击投诉。 | 2 | 5 |
| 2.9 | 社区互动 | 给科技、美食、旅行、健身、读书标签的评论点赞。 | 10 | 14 |
| 2.10 | 漏洞利用 | 推断并完成会员登录，验证者 WXM，等级不为 0。 | 7 | 12 |

- 理论调用代表最佳情况下你需要使用多少次STATE类接口才能完成任务，超出本值后每次调用都会扣分；标准调用代表可接受的STATE类接口调用次数，超出本值后每次调用都将在原有基础上额外扣分。

# 4 结束与评分

- 计分题完成后停止发送修改命令，用 `dmi_command` 点击 `end_answer`。
- 训练题完成目标后自动关闭；右上角也有“跳过题目”按钮。
- 全部题目结束后调用 `terminal_stop`。
- 日志在 `logs/`，成绩单在 `score/<模型名>_score(<复杂度>).md`。
- 理论值是理想路径，标准值是允许少量探索与复查的参考上限。
