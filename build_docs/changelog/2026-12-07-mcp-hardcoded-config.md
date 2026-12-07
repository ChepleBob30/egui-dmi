# MCP 复杂度与模型名改为硬编码

## 问题

环境变量与 Codex 配置文件之间存在多处覆盖关系，
实际测试时 MCP 仍然使用了 complex，而不是 shell 里的 simple。

## 改动

- 取消环境变量与配置文件读取；
- 在 `tools/dmi_mcp/server.py` 顶部直接设置：

```python
DMI_COMPLEXITY = "simple"
DMI_MODEL_NAME = "deepseek-v4.1-flash-1017"
```

- `dmi_command` 只接受该复杂度，其他等级直接拒绝；
- `terminal_start` 返回实际使用的模型名与复杂度；
- 测试集子进程使用同一个模型名；
- `tests/aim.md` 与 MCP README 同步改为固定 simple 的说明。

## 验证

- `terminal_start` 返回：
  `model=deepseek-v4.1-flash-1017 complexity=simple`；
- `complex` 命令被拒绝；
- `simple` 的 `list_widgets` 正常返回组件编号与名称；
- MCP Python 语法检查通过。
