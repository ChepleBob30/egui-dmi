# MCP 环境变量热更新

## 改动内容

- MCP 服务不再只在启动时读取一次环境变量；
- 每次 `tools/list`、`terminal_start` 与 `dmi_command` 前，
  重新读取 Codex 配置中本服务的 `env` 表：
  - 修改 `DMI_COMPLEXITY` 后，下一次调用立即按新值校验；
  - 修改 `DMI_MODEL_NAME` 后，下一次启动测试集时生效；
  - `dmi_command` 的工具描述也会同步更新。
- 配置路径默认 `~/.codex/config.toml`，可用 `DMI_MCP_CONFIG` 覆盖；
- 通过 `args` 中的服务文件路径或 `DMI_MCP_SERVER_NAME` 定位本服务的配置段。

## 验证

用临时配置启动服务：

1. 初始 `DMI_COMPLEXITY=complex`，`complex` 命令返回组件列表；
2. 运行中把配置改为 `standard`；
3. 再次调用 `tools/list`，描述变为 `standard`；
4. 原来的 `complex` 命令被拒绝，`standard` 命令正常返回组件。

全程没有重启 MCP 服务或 Codex。
