# list_widgets 改为按复杂度分层

## 改动内容

`list_widgets` 现在和 `check_widget_status` 一样使用三个详细等级：

- simple：每个组件只返回 `id` 与 `name`；
- standard：在 simple 基础上追加 `type`；
- complex：在 standard 基础上追加 `parent`。

三个等级都返回 `widgets` 数组，顺序与注册顺序一致。
以前的 simple 档只返回 `count`，这个字段已经删除；
需要组件总数时直接读取 `widgets` 数组长度。

## 改动原因

`build_docs/plan/dmi_supplement.md` 第 3.1 节要求接口适应复杂度机制。
旧实现中 standard 与 complex 的输出完全相同，simple 又只给数量，
无法体现“信息随详细等级增加”的设计目标。

## 影响范围

- `src/dmi/interface.rs`：重写 `list_widgets` 的字段组装；
- `demo/dmi_matrix/drive.py`：枚举组件时改用 complex 档；
- `build_docs/interface.md`、`tests/aim.md`、两份 README、
  `docs/design-system.md` 与 `build_docs/structure.md`：同步接口说明；
- 新增五个单元测试：三档正常输出、请求类型错误、目标编号错误。

## 验证

- `cargo test --workspace`：全部通过；
- `cargo clippy --workspace --all-targets`：无警告；
- `python3 demo/dmi_matrix/drive.py`：使用 complex 档通过。
