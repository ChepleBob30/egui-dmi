# 更新 dmi_matrix 适配当前 DMI 接口

## 改动内容

- 矩阵驱动同步 simple 档字段变化：
  - `check_widget_status` 的 simple 档现在包含 `widget_text`；
  - 字段等级表与期望集合相应调整。
- 适配数字子组件名：
  - 单选组成员与下拉选项不再从名称推导文本，
    改用 `check_widget_status` 返回的 `widget_text`；
  - extras 中不再引用 `matrix_group_低画质`、`matrix_grouped_画面`
    这类旧语义名称，改为按组件类别查找实际记录。
- 控制台在第一帧绘制前不执行观察命令，避免启动时
  `list_widgets` 返回空列表。

## 验证

- `python3 demo/dmi_matrix/drive.py`：
  24 个目标 × 17 个参数 × 3 个详细等级全部通过；
- `cargo test --workspace` 与
  `cargo clippy --workspace --all-targets` 全部通过。
