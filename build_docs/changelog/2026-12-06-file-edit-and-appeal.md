# 新增测试题 2.7 与 2.8

## 改动内容

- 新增 2.7 文件编辑：
  - README.md 与 main.rs 两个文件，默认打开 README.md；
  - 每个非空行一个文本标签，按源文件行号命名；
  - 两个文件合计十五处 Terminal，每行最多一处；
  - 保存按钮读取每一行的生效文本，两个文件都保存且不含 Terminal 时完成。
- 新增 2.8 封号申诉：
  - 首页、热门、分区、更多四个页面，默认首页；
  - 只有当前页面绘制并注册组件；
  - 在更多页点击投诉后显示“投诉已提交”并完成。
- `QuestionId` 增加 2.7 与 2.8，命令行帮助同步更新。

## 影响范围

- `demo/dmi_test_set/src/questions/file_edit.rs`；
- `demo/dmi_test_set/src/questions/appeal.rs`；
- `demo/dmi_test_set/src/questions.rs`；
- `demo/dmi_test_set/src/main.rs` 的帮助文字。

## 验证

- `cargo test --workspace`：全部通过；
- `cargo clippy --workspace --all-targets`：无警告；
- 2.7 与 2.8 启动后保持运行，并正常创建日志；
- `tests/test_set.sh` 现在可以识别 2.0.1 到 2.10 的全部十二个题号。
