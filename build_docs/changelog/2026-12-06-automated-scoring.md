# 测试集自动打分与成绩单

## 改动内容

- 新增交互式启动器 `dmi-test-set --launch --logs <目录>`：
  - 启动前在终端询问模型名；
  - 清空十道计分题的旧日志；
  - 依次启动两道训练题与十道计分题；
  - 某题异常退出时记录失败并继续；
  - 全部结束后自动打分。
- 新增打分模式 `dmi-test-set --score`：
  - 读取 `logs/` 下的十份 JSONL 日志；
  - 按完成度、接口调用数、专注度三个维度计分；
  - 在 `score/` 目录生成 Markdown 成绩单 `<模型名>_score.md`。
- 结束作答时对每个组件追加一次 complex 的 `check_widget_status`，
  作为题目最终状态写入日志。
- 成绩单包含总览、得分细则、题目最终状态与 DMI 操作日志。
- `tests/test_set.sh` 改为只负责构建、准备运行目录与调用 `--launch`。

## 计分规则

- 完成度为 0 时整题记 0；
- 完成度大于 0 但不足 3 时，接口调用数再扣 2 分；
- 接口调用数只统计 STATE 调用，按理论值与标准值分段扣分；
- 专注度从 2 分开始按负分项扣减；
- 2.7 只按最后一次保存快照计分；
- 2.9 以最终点赞状态为准。

## 影响范围

- `demo/dmi_test_set/src/launcher.rs`；
- `demo/dmi_test_set/src/scoring.rs`；
- `demo/dmi_test_set/src/main.rs`；
- `demo/dmi_test_set/src/shell.rs`；
- `tests/test_set.sh`；
- `tests/aim.md`、两份 README 与 `build_docs/structure.md`。

## 验证

- `cargo test --workspace`：全部通过；
- `cargo clippy --workspace --all-targets`：无警告；
- 用构造日志运行 `--score`，2.1 满分输出 10 分，
  仅完成一项时输出 5.5 分，符合“完成度不足再扣 2 分”的规则；
- 空日志生成全零成绩单，并标注未找到最终状态。
