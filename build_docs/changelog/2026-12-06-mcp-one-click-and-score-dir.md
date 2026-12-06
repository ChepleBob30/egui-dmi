# MCP 一键启动测试集与 score 目录

## 改动内容

- `terminal_start` 改为无参数工具：
  - 直接运行项目根目录的 `tests/test_set.sh`；
  - 构建、逐题启动与切题全部由脚本和启动器负责；
  - 传入任何参数都会被拒绝。
- 模型名改为从 `DMI_MODEL_NAME` 环境变量读取；
  没有设置且标准输入不是终端时使用 `mcp-agent`。
- 成绩单改为写入项目根目录的 `score/`：
  - `tests/test_set.sh` 创建并导出 `DMI_SCORE_DIR`；
  - 启动器从该环境变量读取成绩目录；
  - 文件名为 `score/<模型名>_score.md`。
- `tests/aim.md` 与 MCP README 同步新的使用流程：
  一次启动整套测试，题目切换由程序负责，整场结束后再调用 `terminal_stop`。

## Codex 跨对话记忆检查

- `codex features list` 显示 `memories` 为 `false`；
- `external_agent_memory_import` 也为 `false`；
- 再次执行 `codex features disable memories`，确认保持关闭。

## 验证

- `terminal_start` 带参数时返回错误；
- 无参数启动后，`dmi_command` 成功查询到首道训练题 2.0.1 的组件；
- `terminal_stop` 正常结束整个进程组；
- `cargo test --workspace` 与 `cargo clippy --workspace --all-targets` 全部通过。
