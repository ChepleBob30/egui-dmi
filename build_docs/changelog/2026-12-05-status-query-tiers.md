# 2026-12-05 状态查询改为新分层

## 改动范围

本次完成 `build_docs/blueprint/dmi_supplement_phase1.md` 执行顺序的第 5 步：
调整 `check_widget_status` 的三个详细等级输出。
矩阵驱动脚本与文档改写留给后续步骤。

## 修改的文件

- `src/dmi/interface.rs`
  - `status_response` 的 simple 档改为只输出 `widget_id`、`widget_name`、
    `widget_type`、`parent` 四项；编号与上级编号都使用字符串形式。
  - standard 档追加 `widget_text` 与组件类型专属字段
    （`checked`、`selected`、`current`、`options`、`value`、`minimum`、`maximum`）。
  - complex 档追加 `enabled`、`visible`、`clicked`、`focused`、`changed`。
  - `rect` 在上一阶段已经从状态记录与应答中删除，本次不再涉及。
- `src/dmi/observe.rs`
  - 更新状态查询三个等级的测试：simple 不再包含 `widget_text`，
    standard 不再包含 `enabled`，complex 包含五个新增字段。
  - 新增复选框与下拉菜单的类型专属字段测试：
    复选框的 `checked`、下拉菜单的 `current` 与 `options`。

## 验证结果

- `cargo test --workspace`：53 个测试全部正常通过。
- `cargo clippy --workspace --all-targets`：没有任何警告。
- `cargo build --workspace`：两个示例程序都能正常构建。

## 回退方式

本次只改动状态应答的字段组装与对应测试。恢复旧字段顺序即可回退；
`rect` 的删除属于上一阶段，单独恢复本阶段不会带回矩形字段。
