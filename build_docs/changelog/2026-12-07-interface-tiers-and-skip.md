# 接口文本字段与训练题跳过按钮

## 改动内容

- `list_widgets`：
  - simple 仍只给 `id`、`name`；
  - standard 追加 `type` 与 `widget_text`；
  - complex 再追加 `parent`。
- `check_widget_status`：
  - `widget_text` 下放到 simple 档；
  - simple 返回编号、名称、类型、上级与文本；
  - standard 追加类型专属字段；
  - complex 再加可用、可见与交互标志。
- 训练题上边栏增加“跳过题目”按钮：
  - DMI 名称 `skip_question`；
  - 效果与“结束作答”一致，关闭当前题目；
  - 计分题仍使用 `end_answer`。
- `tests/aim.md`：
  - 改为完整说明 simple、standard、complex 三档差异；
  - 教程部分 94 行，低于 100 行。

## 验证

- `list_widgets` standard 返回按钮的 `widget_text`；
- `check_widget_status` simple 返回 `widget_text`；
- 训练题点击 `skip_question` 后窗口正常关闭；
- `cargo test --workspace` 与
  `cargo clippy --workspace --all-targets` 全部通过。
