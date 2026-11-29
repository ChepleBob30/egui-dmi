# 2026-11-29 新增接口错误列表文档

- 新增 `build_docs/interface.md`：汇总 `call_dmi` 函数可能返回的全部八个错误代码
  （`COMMAND_JSON_INVALID`、`REQUEST_TYPE_INVALID`、`COMPLEXITY_INVALID`、
  `TARGET_ID_INVALID`、`INTERFACE_NOT_FOUND`、`REQUEST_TYPE_UNSUPPORTED`、
  `TARGET_ID_MISMATCH`、`CONSOLE_TIMEOUT`）。
- 每个错误列出四项内容：错误代码、描述、建议、触发条件。
  描述与建议使用程序实际返回的英文原文，并在括号内附中文说明。
- 文档同时说明错误信息随 `complexity` 等级逐级出现的规则
  （simple 只有 `result`；standard 追加 `reason` 与 `error_code`；
  complex 再追加 `suggestion`），以及解析失败统一按 standard 返回的约定。
- `build_docs/structure.md` 已同步：目录树新增 `interface.md` 一行，
  变更记录新增对应条目。
