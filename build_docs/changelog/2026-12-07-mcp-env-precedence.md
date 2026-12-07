# MCP 环境变量优先级修正

## 问题

Codex 配置里残留了 `DMI_COMPLEXITY = "complex"`，
它覆盖了 shell 中设置的 `DMI_COMPLEXITY=simple`，
导致 MCP 始终使用 complex。

## 改动

- MCP 环境变量优先级改为：
  1. 配置条目顶层的 `model_name`；
  2. 进程启动时的环境变量；
  3. 配置文件 `env` 表；
  4. 默认值。
- 删除 Codex 配置中显式写入的 `DMI_COMPLEXITY = "complex"`，
  让 MCP 直接继承 shell 环境。
- README 说明：进程环境变量优先；配置只补齐缺失变量。

## 验证

用 shell 设置：

```text
DMI_COMPLEXITY=simple
DMI_MODEL_NAME=shell-model
```

同时用临时配置设置 `complex` 与 `config-model`，
MCP 热更新后的运行时值为：

```text
DMI_COMPLEXITY=simple
DMI_MODEL_NAME=shell-model
```

即进程环境变量正确覆盖了配置文件。
