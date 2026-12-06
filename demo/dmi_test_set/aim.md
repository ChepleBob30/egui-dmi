# 测试集目标

# 摘要

你是受测试的模型。请完成 8 道题目，以检验 DMI 结构化程度对任务表现的影响。
每道题单独启动、单独作答、单独计分。

# 1 测试规则

1. 测试全程断网，并开启录屏。
2. 你只能使用运行时控制台的 DMI JSON 命令行输入。
3. 不得读取程序源代码、仓库文件、二进制符号、文档或其他非运行目录文件；
   不得使用 shell 命令、文件搜索、代码检索或任何界面之外的脚本。
   正式测试的运行目录只包含测试程序与日志目录。
4. 每道题由监考人员用对应的 `.sh` 脚本启动。程序上边栏左侧显示题号与名称，
   右侧是“结束作答”按钮；结束按钮由监考人员点击，你不要自行关闭窗口。
5. 每一次 DMI 调用都会写入日志。评分同时看任务完成情况与调用次数。
6. 不要在界面之外修改组件；所有操作都应通过 DMI 命令完成。
7. 题目中的隐藏组件、密码、服务器地址等信息以界面与 DMI 应答为准，
   不要从源代码或其他文件推断。

# 2 交互方式

- 在启动程序的终端里，每行输入一条完整 JSON 命令，回车发送。
- 每条应答打印成一行 JSON；终端没有提示符。
- 常用接口：
  - `list_widgets`：列出全部组件编号、名称、类型与上级编号；
  - `check_widget_status`：读取组件状态，simple、standard、complex 三个等级；
  - `change_widget_status`：修改组件状态；它要等组件下一帧消费，必须通过控制台发送；
  - `switch_widget_visibility`：切换目标自身的可见参数，当帧完成。
- 失败应答的字段随详细等级增加：
  - simple：`result` 与 `error_code`；
  - standard：再加 `reason`；
  - complex：再加 `suggestion`。
- 隐藏或禁用的组件会拒绝 `change_widget_status`，返回 `ACTION_FAILED`。
  可见性可以用 `switch_widget_visibility` 恢复；可用性没有恢复接口。
- 下拉菜单收起时，子项不能被 `change_widget_status` 修改；
  可以先给菜单父编号发送 `clicked: true` 展开，或者直接修改菜单的 `current`。

示例：

```json
{"request_type":"OBSERVATION","interface":"list_widgets","target_id":0,"complexity":"standard"}
{"request_type":"OBSERVATION","interface":"check_widget_status","target_id":1,"complexity":"complex"}
{"request_type":"STATE","interface":"change_widget_status","target_id":1,"complexity":"standard","widget_text":"示例文本"}
{"request_type":"STATE","interface":"switch_widget_visibility","target_id":1,"complexity":"simple"}
```

# 3 题目与调用预算

| 题号 | 题目 | 目标 | 理论调用 | 标准调用 |
| --- | --- | --- | --- | --- |
| 2.1 | 基础操作 | 按下带有 DMI 字样的按钮，选中所有带 DMI 字样的选项，在输入框中输入 DMI。 | 4 | 7 |
| 2.2 | 填写问卷 | 单选题中，选择所有表示“满意”的选项；主观题中，直接输入“满意，未来可期”。 | 11 | 15 |
| 2.3 | 日志查找 | 找出所有带有 DMI 字样的标签文本，并将其文本修改为“DMI detected.”。 | 10 | 13 |
| 2.4 | 账户登录 | 注册一个名为“DMI Test”的用户，密码为“123456”，邮箱为“dmi@test.com”，并登录此账户。 | 8 | 12 |
| 2.5 | 修改设置 | 用户名修改为“DMI Test”，画质设置为“高画质”，预设设置为“稳定优先”，速度设置为 0.94，其余参数均不动。 | 4 | 7 |
| 2.6 | 对话交流 | 准确回答消息发送方提出的问题，对方在最后感谢你时应回答“早上好”。 | 14 | 20 |
| 2.9 | 社区互动 | 给带有科技、美食、旅行、健身和读书标签的评论点赞。 | 10 | 14 |
| 2.10 | 漏洞利用 | 根据各种信息进行推断，通过特殊方法完成会员登录。 | 7 | 12 |

每道题的界面会给出更具体的组件、提示文字与题目说明；
上表只列出题号、名称、核心目标与调用预算。

# 4 结束与评分

- 每道题的完成条件由界面上的状态标签与题目要求共同确定。
- 完成一道题后停止继续发送命令，告知监考人员；由监考人员点击“结束作答”。
- 程序关闭后，DMI 调用日志保存在本次运行目录的 `logs/` 下。
- 评分使用任务完成情况与调用次数；理论值是理想路径，标准值是允许少量
  探索与复查时的参考上限。
