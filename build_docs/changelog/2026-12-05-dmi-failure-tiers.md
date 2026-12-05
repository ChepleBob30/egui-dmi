# 2026-12-05 失败应答改为新分层

## 改动范围

本次只完成 `build_docs/blueprint/dmi_supplement_phase1.md` 执行顺序的第 1 步：
调整失败应答的字段分层。Access 移除、状态查询分层、可见性检查与新接口
还没有开始，留给后续步骤。

## 修改的文件

- `src/dmi/call.rs`
  - `fail_response` 与 `fail_response_dynamic` 改为新分层：
    simple 档输出 `result` 与 `error_code`；
    standard 档追加 `reason`；
    complex 档再追加 `suggestion`。
  - 字段顺序固定为 `result`、`error_code`、`reason`、`suggestion`。
  - 解析失败仍然统一按 standard 档返回，因此至少包含
    `result`、`error_code`、`reason`。
  - `failure_tiers_are_truncated_by_complexity` 测试改为核对三个等级的完整字符串。
- `src/dmi/state.rs`
  - 只更新 `validation_matrix` 测试里 simple 档失败应答的断言：
    现在必须包含 `error_code`，取值为 `STATE_DENIED`。

## 验证结果

- `cargo test --workspace`：46 个测试全部正常通过。
- `cargo clippy --workspace --all-targets`：没有任何警告。

## 回退方式

本次只改了两个文件，并且改动集中在两个应答组装函数与两处测试断言。
用 `git checkout -- src/dmi/call.rs src/dmi/state.rs` 即可恢复原状；
两个函数之外的代码没有受到影响。
