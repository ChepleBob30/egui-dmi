# 2026-11-29 登记要求收紧：功能映射与名称同为必填项

- 依据：与名称必填同级的登记要求，功能映射在注册时同样必须提供且非空。

## 改动

- `src/ui/id.rs`：
  - `valid_function` 对空功能映射返回校验失败，登记入口
    （`allocate` / `allocate_child`）在源头拒绝，返回 `DMIId::SYSTEM`，
    不写入条目、不递增版本；
  - 相应公开接口文档与拒绝矩阵测试同步：空功能映射的用例从
    "合法注册"改为"应当被拒绝"。
- `src/ui/widgets.rs`：
  - 七种组件的功能映射改由实现代码常量随登记提供：
    按钮 `press`、标签 `hover`、输入框 `focus`、复选框 `toggle`、
    单选框 `select`、滑块 `focus`、下拉 `expand`（子项沿用既有的
    `pick` / `select` / 组头 `hover`）；
  - `register()` 的说明改为"名称与功能映射缺一即不登记"。
- `src/dmi/access.rs`：
  - 删除针对空功能映射的冗余检查：`validate` 与 `advance_one` 中
    "功能映射为空报 `FUNCTION_NOT_FOUND`"的分支移除，
    该不变式由登记内核保证；路径功能名解析与不支持触及方式的检查保留；
  - 测试同步：空功能映射的用例改为断言"登记即被拒绝"。

## 验证

- `cargo test --workspace`：35/35 全部正常通过；
- `cargo clippy --workspace --all-targets`：没有任何警告；
- 端到端复验：通过运行时控制台发送 ACCESS 请求，
  应答中的 `widget_function` 正确显示实现侧声明的功能映射
  （例如标签返回 `{"hover":["Hover"]}`）。

## 语义说明

- `FUNCTION_NOT_FOUND` 的触发条件随之收窄：只剩"上级功能名在上级组件的
  功能映射里解析不到"一种情况；`build_docs/interface.md` 已同步；
- 使用方如需为某个命名组件定制功能映射，可在首帧前用相同名称调用
  `id::allocate()` 预登记，首声明优先生效。
