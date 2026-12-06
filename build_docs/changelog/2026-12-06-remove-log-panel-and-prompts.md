# 2026-12-06 移除题目内日志与未完成提示

## 改动范围

- 移除测试集题目界面内的 DMI 操作日志面板；
- 移除各题状态标签中的“未完成”提示文本。

## 修改的文件

- `demo/dmi_test_set/src/shell.rs`：
  - 删除底部日志面板、缩进 JSON 格式化与相关字段；
  - 保留 `sync_log`，只把终端控制台的新记录追加写入 JSONL 文件；
  - 日志文件创建或写入失败时打印到标准错误，不在界面显示。
- `demo/dmi_test_set/src/main.rs`：
  - 删除 `show_log` 调用；题目内容直接占用窗口剩余区域。
- 八个题目文件：
  - `basic.rs`、`questionnaire.rs`、`log_search.rs`、`account.rs`、
    `settings.rs`、`dialogue.rs`、`community.rs`、`vulnerability.rs`；
  - 状态标签在未完成时返回空字符串，完成时仍显示 `已完成`；
  - 删除所有“未完成：……”提示文本。
- `tests/aim.md`、`README.md`、`README_zh-CN.md`：
  - 说明题目界面不显示操作日志，调用只写入根目录 `logs/`。
- `build_docs/structure.md`：更新外壳说明与变更记录。

## 验证结果

- `cargo build -p dmi-test-set`：通过。
- `cargo test --workspace`：54 个测试全部正常通过。
- `cargo clippy --workspace --all-targets`：没有任何警告。
- 题目界面不再占用底部日志面板；终端单行 JSON 与根目录 JSONL 日志保持不变。

## 回退方式

恢复底部日志面板调用与各题 `status_text` 的“未完成”分支即可。
