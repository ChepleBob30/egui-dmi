# DMI 测试集 MCP

一个不依赖第三方库的 stdio MCP 服务。调用 `terminal_start` 会直接运行
项目根目录的 `tests/test_set.sh`，由脚本和启动器负责构建、启动与切题。

模型不能指定 shell 命令、二进制路径或题号；每题之间也不需要重新启动会话。

## 安装

不需要安装依赖，只需要 Python 3.11 或更高版本（用于读取 TOML 配置）。

Codex 配置示例（`~/.codex/config.toml`）：

```toml
[mcp_servers.dmi_terminal]
command = "python3"
args = ["/Users/cheplebob/Documents/Code/ChepleBob/egui-dmi/tools/dmi_mcp/server.py"]
env = { DMI_MODEL_NAME = "deepseek-v4.1-flash-1017", DMI_COMPLEXITY = "complex" }
startup_timeout_sec = 20
tool_timeout_sec = 120
```

- `DMI_MODEL_NAME` 可选；不设置时使用 `mcp-agent`。
- `DMI_COMPLEXITY` 可选，取 `simple`、`standard` 或 `complex`，默认 `complex`。
  一个 MCP 进程只接受这一种复杂度；`dmi_command` 传入其他复杂度会被拒绝，
  命令不会发送给测试程序。
- 成绩单写入项目根目录的 `score/<模型名>_score.md`。

### 环境变量热更新

MCP 服务会在每次 `tools/list`、`terminal_start` 与 `dmi_command` 前
重新读取 `~/.codex/config.toml` 中本服务的 `env` 表。
配置只用于补齐进程环境中没有的变量；**进程环境变量优先**。
因此 shell 里导出的 `DMI_COMPLEXITY` 与 `DMI_MODEL_NAME` 不会被旧配置覆盖。

如果某个变量已经在启动 Codex 时存在于进程环境里，
修改配置文件不会覆盖它；需要修改 shell 环境并重启 Codex。
配置文件里的值只在进程环境缺少该变量时生效。

服务通过以下条件找到自己的配置：

- `args` 中包含本文件路径的 `[mcp_servers.*]` 条目；或
- 名称等于 `DMI_MCP_SERVER_NAME`，默认 `dmi_terminal`。

配置文件路径可以用 `DMI_MCP_CONFIG` 覆盖。
注意：进程启动后，操作系统层面的环境变量不会再变化；
热更新读取的是 Codex 配置文件里的 `env`。

模型名按以下优先级解析：

1. 配置条目顶层的 `model_name`；
2. 进程启动时的 `DMI_MODEL_NAME`、`MODEL_NAME`、`AI_NAME` 或 `CODEX_MODEL`；
3. 配置 `env` 里的 `DMI_MODEL_NAME`；
4. 默认 `mcp-agent`。

复杂度同理：进程环境里的 `DMI_COMPLEXITY` 优先于配置 `env`。

也可以用命令行添加：

```sh
codex mcp add dmi_terminal --env DMI_MODEL_NAME=deepseek-v4.1-flash-1017 --env DMI_COMPLEXITY=complex -- python3 /Users/cheplebob/Documents/Code/ChepleBob/egui-dmi/tools/dmi_mcp/server.py
```

添加后重启 Codex，工具名通常带服务器前缀，例如
`dmi_terminal__terminal_start`。

## 工具

| 工具 | 作用 |
| --- | --- |
| `terminal_start` | 无参数启动 `tests/test_set.sh` |
| `dmi_command` | 发送一条 DMI JSON 命令并等待一行应答；只接受 `DMI_COMPLEXITY` 指定的复杂度 |
| `terminal_stop` | 终止整个测试流程并关闭会话 |

同一时间只允许一个会话；不需要在题目之间停止，切题由程序负责。
所有 `dmi_command` 必须带同一个 `complexity`，与 `DMI_COMPLEXITY` 一致，
否则本服务会直接报错，不会把命令转给测试程序。

## 使用流程

1. 调用 `terminal_start`，不传参数。
2. 等待脚本构建并启动第一道训练题。
3. 用 `dmi_command` 操作当前题目：

```json
{"command": {"request_type": "OBSERVATION", "interface": "list_widgets", "target_id": 0, "complexity": "complex"}}
```

4. 训练题完成后自动切换到下一题；计分题完成后，用 `dmi_command`
   对名称为 `end_answer` 的按钮发送 `clicked: true`，脚本再启动下一题。
   这次结束调用不计入调用次数与统计数据。
5. 当题目切换后，重新调用 `list_widgets` 获取新题目的组件。
6. 十二道题全部结束后，成绩单写入 `score/`。
7. 调用 `terminal_stop` 结束会话。

`dmi_command` 的超时默认为 15 秒；切换题目或构建期间可能暂时没有应答，
可以稍后重试或增大 `timeout_ms`。

## 直接启动服务

```sh
python3 tools/dmi_mcp/server.py
```

服务从标准输入读取一行一条 JSON-RPC 消息，向标准输出写回一行一条应答；
调试信息全部写入标准错误。

## 安全说明

服务只运行项目内的 `tests/test_set.sh`，不接受任意命令。
只在你信任的本地环境使用。
