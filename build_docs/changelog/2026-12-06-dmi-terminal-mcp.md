# DMI 测试集 MCP

## 改动内容

- 新增 `tools/dmi_mcp/server.py`，一个只依赖 Python 标准库的 stdio MCP 服务。
- 只保留测试所需的三个工具：
  - `terminal_start`：只接受题号，在项目内查找最新的测试集二进制并启动；
  - `dmi_command`：发送一条 DMI JSON 命令并读取一行应答；
  - `terminal_stop`：终止测试进程并关闭会话。
- `terminal_start` 不接受自定义 shell 命令或任意路径；
  计分题自动写入根目录 `logs/<题号>.jsonl`，训练题不写日志。
- 新增 `tools/dmi_mcp/README.md`：安装配置、三个工具说明与使用流程。
- 更新 `tests/aim.md`：指导受测模型通过 `dmi_terminal` MCP 启动题目、
  发送 DMI 命令并结束会话。

## 验证

- MCP 初始化与工具列表返回三个工具；
- 非法题号被拒绝；
- 实际启动 `2.1`，发送 `list_widgets` 成功读取组件列表；
- 调用 `terminal_stop` 正常结束进程。
