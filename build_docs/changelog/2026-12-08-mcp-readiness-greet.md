# MCP 启动就绪握手与超时诊断

## 改动内容

- `tests/test_set.sh` 构建完成后写入 `logs/test_set_ready`；
- `terminal_start` 等待该标记；
- 启动第一道题后，MCP 先自动发送一条 `greet`，
  收到应答才认为测试集真正可交互；
- `greet` 超过 60 秒没有应答时，`terminal_start` 返回最近的标准错误；
- `dmi_command` 超时时返回进程状态与最近的标准错误，
  不再只返回一句 timeout。

## 验证

- 连续三轮 `terminal_start → list_widgets → terminal_stop` 全部成功；
- `terminal_start` 约 0.3 秒返回，随后 `list_widgets` 约 0.02 秒返回；
- 2.0.1 的 `list_widgets` 不再在构建阶段被提前发送而超时。
