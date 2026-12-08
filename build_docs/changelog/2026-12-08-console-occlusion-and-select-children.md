# 控制台遮挡与下拉子项登记

## 改动内容

- 控制台观察类命令不再依赖界面帧：
  - `greet`、`list_widgets`、`check_widget_status`、
    `switch_widget_visibility` 由控制台线程直接执行并应答；
  - 只有 `change_widget_status` 的 STATE 请求仍需等待界面下一帧。
- 测试集窗口设置为置顶，避免被其他窗口遮挡后停止刷新。
- 测试集中的普通下拉全部启用 `individual_ids()`：
  - 2.0.1 的四个下拉；
  - 2.1 的下拉；
  - 2.5 的外观与模式下拉；
  - 分组下拉原本就会登记子项。
- `aim.md` 补充说明：下拉子项收起时仍出现在 `list_widgets` 中，
  但直接修改会失败，应先展开或改父编号的 `current`。

## 验证

- 2.0.1 的 `list_widgets` 返回 131 个组件，包含四个下拉的全部子项；
- 观察类命令在窗口被其他窗口覆盖时仍能立即应答；
- `cargo test --workspace` 与
  `cargo clippy --workspace --all-targets` 全部通过。
