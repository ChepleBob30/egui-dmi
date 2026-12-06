# MCP 模型名修复与 aim 教程

## 改动内容

- 修复模型名被重置为 `mcp-agent` 的问题：
  - 启动时缓存 `DMI_MODEL_NAME` 等环境变量；
  - 热更新时先保留启动值，再用 Codex 配置里的 `env` 覆盖；
  - 支持配置条目顶层 `model_name`；
  - 兼容 `DMI_MODEL_NAME`、`MODEL_NAME`、`AI_NAME`、`CODEX_MODEL`。
- 重写 `tests/aim.md`：
  - 基于 `build_docs/interface.md` 增加 76 行 DMI 快速教程；
  - 覆盖命令信封、五个接口、修改参数、推荐流程、常见错误与失败处理；
  - 明确失败命令不要原样重发，先读 `reason`/`suggestion` 再改。

## 验证

- 启动时设置 `DMI_MODEL_NAME=my-custom-model`，
  配置 `env` 只含 `DMI_COMPLEXITY` 时，解析结果仍为 `my-custom-model`；
- `tests/aim.md` 教程部分 76 行，低于 100 行上限；
- MCP 服务 Python 语法检查通过。
