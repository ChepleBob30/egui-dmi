# DMI 测试集 MCP

## 改动内容

- 新增 `tools/dmi_mcp/server.py`，一个只依赖 Python 标准库的 stdio MCP 服务。
- 只保留测试所需的三个工具：
  - `terminal_start`：不接受任何参数，直接运行 `tests/test_set.sh`；
  - `dmi_command`：发送一条 DMI JSON 命令并读取一行应答；
  - `terminal_stop`：终止整个测试流程并关闭会话。
- 构建、逐题启动与切题全部由脚本和启动器负责；
  模型不能指定 shell 命令、二进制路径或题号。
- 模型名从 `DMI_MODEL_NAME` 环境变量读取；未设置时使用 `mcp-agent`。
- 成绩单写入项目根目录的 `score/<模型名>_score.md`。
- 新增 `tools/dmi_mcp/README.md`：安装配置、三个工具说明与使用流程。
- 更新 `tests/aim.md`：指导受测模型通过 `dmi_terminal` MCP 启动整套测试、
  发送 DMI 命令，并在十二道题全部结束后结束会话。

## 验证

- MCP 初始化与工具列表返回三个工具；
- 带参数的 `terminal_start` 被拒绝；
- 无参数启动 `tests/test_set.sh` 后，通过 `dmi_command` 成功查询到
  首道训练题 2.0.1 的组件；
- 调用 `terminal_stop` 正常结束整个进程组。
