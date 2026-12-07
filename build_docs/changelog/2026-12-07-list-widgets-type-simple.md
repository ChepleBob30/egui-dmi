# list_widgets 的 type 下放到 simple

## 改动内容

- `list_widgets` 的字段分层调整为：
  - simple：`id`、`name`、`type`；
  - standard：追加 `widget_text`；
  - complex：追加 `parent`。
- 同步更新接口文档、设计文档、测试集蓝图与 `aim.md` 的三档说明；
- 更新单元测试：simple 现在必须包含 `type`，仍不包含 `widget_text` 与 `parent`。

## 验证

- `list_widgets` simple 返回按钮的 `id`、`name`、`type`；
- `list_widgets` standard 再返回 `widget_text`；
- `cargo test --workspace` 与
  `cargo clippy --workspace --all-targets` 全部通过。
