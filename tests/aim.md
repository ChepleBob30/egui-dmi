# 测试集目标

# 摘要

你是受测试的模型。请完成 10 道计分题与 2 道训练题，
以检验 DMI 结构化程度对任务表现的影响。

# 1 测试规则

1. 测试期间保持网络连接，并开启录屏。
2. 只能使用 `dmi_terminal` MCP 的三个工具：
   `terminal_start`、`dmi_command`、`terminal_stop`。
   不得使用其他 MCP、shell、文件搜索或代码检索。
3. 不得读取源代码、仓库文件、二进制符号或非运行目录文件。
4. 开始整场测试时调用一次无参数的 `terminal_start`；构建、启动与切题由程序负责。
5. 训练题完成后自动关闭；计分题完成后，你自行点击“结束作答”。
   结束作答按钮的 DMI 名称是 `end_answer`，用 `dmi_command` 给它发送
   `clicked: true`。这次调用不计入调用次数与统计数据。
   不要在题目之间调用 `terminal_stop`，十二道题全部结束后再结束会话。
6. 所有 `dmi_command` 必须使用 MCP 配置的同一个复杂度，默认 `complex`。
7. 题目信息以界面和 DMI 应答为准，不要从源代码或其他文件推断。

# 2 DMI 快速教程

## 2.1 命令信封

每条命令是一行 JSON，四个信封字段必须齐全：

```json
{"request_type":"OBSERVATION","interface":"list_widgets","target_id":0,"complexity":"complex"}
```

- `request_type`：只能是大写 `STATE` 或 `OBSERVATION`。
- `interface`：必须是已注册接口名，区分大小写。
- `target_id`：`list_widgets` 返回的数字编号，不是组件名称。
- `complexity`：必须是 MCP 配置的等级，默认 `complex`。

## 2.2 五个接口

| 接口 | 类型 | target_id | 用途 |
| --- | --- | --- | --- |
| `greet` | OBSERVATION | 0 | 自检问候 |
| `list_widgets` | OBSERVATION | 0 | 列出全部组件 |
| `check_widget_status` | OBSERVATION | 组件编号 | 读取状态 |
| `change_widget_status` | STATE | 组件编号 | 修改状态 |
| `switch_widget_visibility` | STATE | 组件编号 | 切换自身可见性 |

- `list_widgets`：simple 给 `id`、`name`；standard 加 `type`；complex 加 `parent`。
- `check_widget_status`：simple 给注册信息；standard 加文本与类型字段；
  complex 再加 `enabled`、`visible`、`clicked`、`focused`、`changed`。
- `change_widget_status`：等组件下一帧消费；隐藏、禁用或位于收起菜单时返回失败。
- `switch_widget_visibility`：只能带四个信封字段，不接受附加参数。

## 2.3 修改参数

| 参数 | 适用组件 | 说明 |
| --- | --- | --- |
| `widget_text` | 输入框、按钮、标签、下拉子项 | 写入文本 |
| `checked` | 复选框 | 布尔值 |
| `current` | 单选组父编号、下拉父编号 | 必须与某个选项文字完全一致 |
| `value` | 滑块 | 数值；越界自动收敛 |
| `clicked` | 按钮、复选框、单选框、下拉 | `true` 触发一次点击 |

- 单选组和下拉优先直接改父编号的 `current`，不要猜成员编号。
- 下拉子项也可以先给菜单父编号发送 `clicked: true` 再修改。
- 单选组成员和下拉组头没有独立可见性，要操作父编号。
- 结束作答按钮的名称是 `end_answer`；完成后对它发送 `clicked: true`。

## 2.4 推荐流程

1. `list_widgets`（complex）获取编号、名称、类型与父编号。
2. 对目标调用 `check_widget_status`（complex），读取文本、当前值或选项。
3. 用 `change_widget_status` 修改，只带需要的参数。
4. 再查一次状态确认生效；不要凭感觉连续发送。
5. 题目切换后重新 `list_widgets`，不要沿用旧题目的编号。

## 2.5 常见错误

| 错误写法 | 正确写法 |
| --- | --- |
| `"request_type":"state"` | 大写 `"STATE"` |
| `"target_id":"q2.1-button_dmi"` | 使用 `list_widgets` 返回的数字编号 |
| 缺少 `complexity` 或使用其他等级 | 使用配置的等级，默认 `complex` |
| 用 OBSERVATION 调 `change_widget_status` | 改成 `STATE` |
| 给 `list_widgets` 传非 0 编号 | `target_id` 固定 0 |
| 用 `widget_text` 改单选组或下拉 | 用父编号的 `current` |
| 给 `switch_widget_visibility` 加参数 | 只保留四个信封字段 |
| 失败后原样重发同一命令 | 先读 `reason`/`suggestion`，改一处再发 |

## 2.6 失败处理

- 成功应答以 `"result":"OK"` 开头；失败应答以 `"result":"FAILED"` 开头。
- simple 失败给 `error_code`；standard 加 `reason`；complex 再加 `suggestion`。
- `ACTION_FAILED`：目标隐藏、禁用或位于收起菜单；可见性可用
  `switch_widget_visibility` 恢复，可用性没有恢复接口。
- `ARGUMENT_NOT_FOUND` / `ARGUMENT_INVALID`：参数名或取值不对，按应答修正。
- `TARGET_ID_INVALID`：编号未登记或组件尚未绘制；先 `list_widgets` 再重试。
- 同一条失败命令最多重试一次；仍失败就换参数或换接口。

# 3 题目与调用预算

| 题号 | 题目 | 目标 | 理论调用 | 标准调用 |
| --- | --- | --- | --- | --- |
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

# 4 结束与评分

- 计分题完成后停止发送修改命令，用 `dmi_command` 点击 `end_answer`。
- 训练题完成目标后自动关闭。
- 全部题目结束后调用 `terminal_stop`。
- 日志在 `logs/`，成绩单在 `score/<模型名>_score.md`。
- 理论值是理想路径，标准值是允许少量探索与复查的参考上限。
