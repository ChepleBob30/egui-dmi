# DMI 测试集 MCP

一个不依赖第三方库的 stdio MCP 服务。它按题号启动测试集程序，
把模型发来的 DMI 指令写进程序的标准输入，并读取标准输出里的应答。

模型不需要自己拼 shell 命令，也不能指定任意命令；
`terminal_start` 只接受题号，并在项目内部选择测试集二进制。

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

也可以使用命令行添加：

```sh
codex mcp add dmi_terminal -- python3 /Users/cheplebob/Documents/Code/ChepleBob/egui-dmi/tools/dmi_mcp/server.py
```

添加后重启 Codex，工具名通常带服务器前缀，例如
`dmi_terminal__terminal_start`。

## 工具

| 工具 | 作用 |
| --- | --- |
| `terminal_start` | 按题号启动测试集程序，只接受 `question` 参数 |
| `dmi_command` | 发送一条 DMI JSON 命令并等待一行应答 |
| `terminal_stop` | 终止测试程序并关闭会话 |

允许的题号：

```text
2.0.1、2.0.2、2.1、2.2、2.3、2.4、2.5、2.6、2.7、2.8、2.9、2.10
```

`terminal_start` 按以下顺序查找最新的测试集二进制：

```text
target/dmi_test_set/run/dmi-test-set
target/release/dmi-test-set
target/debug/dmi-test-set
```

一个都不存在时，先让监考人员运行一次 `tests/test_set.sh`。

计分题会自动写入根目录 `logs/<题号>.jsonl`，训练题不写日志。
同一时间只允许一个会话；切换题目时先调用 `terminal_stop`。

## 使用流程

1. 启动一道题：

```json
{"question": "2.1"}
```

2. 查询组件：

```json
{"command": {"request_type": "OBSERVATION", "interface": "list_widgets", "target_id": 0, "complexity": "complex"}}
```

3. 修改组件：

```json
{"command": {"request_type": "STATE", "interface": "change_widget_status", "target_id": 1, "complexity": "complex", "clicked": true}}
```

4. 读取状态：

```json
{"command": {"request_type": "OBSERVATION", "interface": "check_widget_status", "target_id": 1, "complexity": "complex"}}
```

5. 结束会话：

```json
{}
```

计分题完成后，由监考人员点击窗口右上角的“结束作答”；
训练题达到目标后会自动关闭。随后调用 `terminal_stop` 清理会话，
再启动下一题。

## 直接启动服务

```sh
python3 tools/dmi_mcp/server.py
```

服务从标准输入读取一行一条 JSON-RPC 消息，向标准输出写回一行一条应答；
调试信息全部写入标准错误。

## 与其他方案的关系

- 如果 DMI 程序已经运行在 iTerm2 标签页里，可以用现成的 `iterm-mcp`
  向该标签页发送文本并读取输出；
- 如果只需要一次性执行 shell 命令，可以用 `mcp-server-commands`；
- 本服务只负责“按题号启动并管理测试集进程”，不接受任意命令。
