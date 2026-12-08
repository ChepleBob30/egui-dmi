# DMI 测试集 MCP

一个不依赖第三方库的 stdio MCP 服务。调用 `terminal_start` 会运行
项目根目录的 `tests/test_set.sh`，由脚本和启动器负责构建、启动与切题。

模型不能指定 shell 命令、二进制路径或题号；每题之间也不需要重新启动会话。

## 安装

不需要安装依赖，只需要 Python 3。

Codex 配置示例（`~/.codex/config.toml`）：

```toml
[mcp_servers.dmi_terminal]
command = "python3"
args = ["/Users/cheplebob/Documents/Code/ChepleBob/egui-dmi/tools/dmi_mcp/server.py"]
startup_timeout_sec = 20
tool_timeout_sec = 120
```

也可以用命令行添加：

```sh
codex mcp add dmi_terminal -- python3 /Users/cheplebob/Documents/Code/ChepleBob/egui-dmi/tools/dmi_mcp/server.py
```

添加后重启 Codex，工具名通常带服务器前缀，例如
`dmi_terminal__terminal_start`。

## 配置

复杂度和模型名直接写在 `server.py` 顶部：

```python
DMI_COMPLEXITY = "simple"
DMI_MODEL_NAME = "deepseek-v4.1-flash-1017"
```

修改后重启 Codex 即可生效。
服务不再读取环境变量或 Codex 配置里的 `env` 表，避免多处配置互相覆盖。

- 一个 MCP 进程只接受 `DMI_COMPLEXITY` 这一种复杂度；
- `dmi_command` 的 `complexity` 必须与它完全一致，否则直接报错，
  命令不会发送给测试程序；
- 测试集启动时会把 `DMI_MODEL_NAME` 传给启动器，
  成绩单写入 `score/<模型名>_score(<复杂度>).md`。

## 工具

| 工具 | 作用 |
| --- | --- |
| `terminal_start` | 无参数启动 `tests/test_set.sh` |
| `dmi_command` | 发送一条 DMI JSON 命令并等待一行应答；只接受固定复杂度 |
| `terminal_stop` | 终止整个测试流程并关闭会话 |

## 使用流程

1. 调用 `terminal_start`，不传参数。
2. 等待脚本构建并启动第一道训练题。
3. 用 `dmi_command` 操作当前题目：

```json
{"command": {"request_type": "OBSERVATION", "interface": "list_widgets", "target_id": 0, "complexity": "simple"}}
```

4. 训练题完成后自动切换到下一题；计分题完成后，用 `dmi_command`
   对名称为 `end_answer` 的按钮发送 `clicked: true`，脚本再启动下一题。
   这次结束调用不计入调用次数与统计数据。
5. 当题目切换后，重新调用 `list_widgets` 获取新题目的组件。
6. 十二道题全部结束后，成绩单写入 `score/`。
7. 调用 `terminal_stop` 结束会话。

`dmi_command` 的超时默认为 60 秒。
`terminal_start` 会等待 `tests/test_set.sh` 完成构建、写入就绪标记，
并收到首题对 `greet` 的应答后才返回，因此启动后可以立即发送第一条命令。
如果首题在 60 秒内没有应答，工具会返回最近的标准错误，便于定位问题。

## 直接启动服务

```sh
python3 tools/dmi_mcp/server.py
```

服务从标准输入读取一行一条 JSON-RPC 消息，向标准输出写回一行一条应答；
调试信息全部写入标准错误。

## 安全说明

服务只运行项目内的 `tests/test_set.sh`，不接受任意命令。
只在你信任的本地环境使用。
