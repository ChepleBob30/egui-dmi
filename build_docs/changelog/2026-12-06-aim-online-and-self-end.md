# aim 改为联网并由模型自行结束作答

## 改动内容

- `tests/aim.md`：
  - 删除断网要求，改为测试期间保持网络连接；
  - 计分题完成后由模型自行结束作答；
  - 结束作答按钮注册为 DMI 组件，名称为 `end_answer`；
  - 模型用 `dmi_command` 对 `end_answer` 发送 `clicked: true`；
  - 该次结束调用不计入调用次数与统计数据。
- `demo/dmi_test_set/src/shell.rs`：
  - 上边栏的“结束作答”从普通按钮改为带名称的 DMI 按钮。
- `demo/dmi_test_set/src/scoring.rs`：
  - 统计与评分时排除 `end_answer` 的点击记录。
- MCP README 同步新的结束流程。

## 验证

- 2.1 完成后通过 DMI 点击 `end_answer`，窗口正常关闭；
- 成绩单仍为 10 分；
- 统计数据为总调用 5 次、STATE 4 次、OBSERVATION 1 次，
  结束作答调用没有计入。
