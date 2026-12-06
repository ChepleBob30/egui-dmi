# DMI MCP 锁定单一复杂度

## 改动内容

- MCP 服务读取环境变量 `DMI_COMPLEXITY`：
  - 允许 `simple`、`standard`、`complex`；
  - 默认 `complex`；
  - 非法值回退到 `complex`。
- 一个 MCP 进程只接受这一种复杂度：
  - `dmi_command` 会先解析命令并检查 `complexity`；
  - 缺少复杂度或与配置不一致时直接返回错误；
  - 被拒绝的命令不会写入测试程序。
- `terminal_start` 与 `terminal_stop` 行为不变。
- Codex 配置中显式加入：

```toml
[mcp_servers.dmi_terminal.env]
DMI_COMPLEXITY = "complex"
```

- `aim.md` 与 MCP README 补充复杂度锁定说明。

## 验证

- `DMI_COMPLEXITY=standard` 时，`complex` 命令被拒绝，`standard` 命令通过；
- `DMI_COMPLEXITY=complex` 时，`simple` 命令被拒绝，
  `complex` 的 `list_widgets` 正常返回组件；
- 被拒绝的命令没有发送给测试程序。
