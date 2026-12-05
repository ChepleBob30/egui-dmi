# 2026-12-05 新增可见性切换接口

## 改动范围

本次只完成 `build_docs/blueprint/dmi_supplement_phase1.md` 执行顺序的第 2 步：
新增 `switch_widget_visibility` 接口并接通当帧分派。
Access 移除、状态查询分层与可操作性检查还没有开始。

## 修改的文件

- `src/dmi/interface.rs`
  - 新增 `switch_widget_visibility`：只接受 STATE 请求，只要求四个基本字段；
    读取目标自身的 `visible` 覆盖值，没有覆盖值时按 true 处理，
    然后把相反的值写回覆盖表，最后返回 `{"result":"OK"}`。
  - 新增私有函数 `visibility_parent`：单选组成员返回组父编号，
    下拉组头返回最上层菜单编号；这两种组件没有独立可见性。
  - 携带附加参数时返回 `ARGUMENT_NOT_FOUND`，原因与建议写明只发送四个基本字段。
  - 目标没有独立可见性时返回 `ACTION_FAILED`，建议改为对组父编号或菜单调用。
  - 新增 6 个单元测试，覆盖连续切换、附加参数、未知编号、错误请求类型、
    单选组成员与下拉组头。
- `src/dmi/call.rs`
  - `respond` 增加 `switch_widget_visibility` 分支，直接转给接口实现。
  - 该接口不进入跨帧等待表，`call_dmi` 与控制台都能当帧得到结果。

## 验证结果

- `cargo test --workspace`：52 个测试全部正常通过。
- `cargo clippy --workspace --all-targets`：没有任何警告。

## 回退方式

删除 `src/dmi/interface.rs` 中新增的接口、辅助函数与测试模块，
再删除 `src/dmi/call.rs` 中对应的一行分派，即可恢复原状。
本次没有改动注册表、覆盖表与组件绘制代码。
