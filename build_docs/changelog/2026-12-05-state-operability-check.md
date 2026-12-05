# 2026-12-05 State 可操作性检查与档位删除

## 改动范围

本次完成 `build_docs/blueprint/dmi_supplement_phase1.md` 执行顺序的第 4 步：
可操作性检查、删除最低档位、组件本帧状态与矩形清理。
状态查询的分层输出还没有调整，留给下一步。

## 修改的文件

- `src/dmi/state.rs`
  - `DMIStateArgument` 删除 `minimum_complexity` 字段，全部参数常量改为
    “名称、类型、写入去处”三项。
  - 删除 `state_denied` 函数与 `STATE_DENIED` 常量；所有可修改参数在三个详细等级下都能写入。
  - 新增 `DMIValueError`（具体原因与可行建议）、`DMIFrameState`（本帧可见与可用）、
    `DMIBlockCause`（六类阻挡原因）与 `operation_block`。
  - `operation_block` 先检查上级链的可见与可用状态，再检查目标自身；
    下拉组头的状态跟随菜单，单选组成员的可见性跟随组父编号。
  - `take_validated` 增加本帧状态参数，先做可操作性检查，再检查参数名与类型。
  - `argument_not_found` 改为带组件名称并列出该组件接受的参数；
    `argument_invalid` 改为带组件名称、参数名与具体类型或取值说明。
  - 等待超时改用 `DMIBlockCause::NotDrawn` 的 `ACTION_FAILED` 文案。
  - 新增 3 个测试：可操作性原因矩阵、隐藏组件拒绝后恢复、
    单选组非法 current 的成员列表；校验矩阵、超时与下拉 current 的测试加强了文案断言。
- `src/ui/widgets.rs`
  - `handle_state` 增加 `DMIFrameState` 参数，预检闭包改为返回
    `Result<(), state::DMIValueError>`。
  - 每个组件在正常绘制与隐藏分支分别提供本帧可见与可用状态；
    下拉子项与组头按本帧是否实际绘制来决定可见性。
  - 隐藏分支不再写入修改，只由可操作性检查返回 `ACTION_FAILED`。
  - 下拉菜单与单选组的非法 `current` 在原因中列出全部候选，
    单选组的候选取成员状态记录里的显示文字。
  - 删除全部 `observe::response_rect` 调用与快照里的矩形字段，
    单选组父记录的包围盒计算一并删除。
- `src/dmi/observe.rs`：删除 `DMIWidgetSnapshot.rect` 与 `response_rect`，
  更新快照测试。
- `src/dmi/interface.rs`：状态应答删除 `rect` 字段；
  其他分层字段暂未调整。

## 验证结果

- `cargo test --workspace`：52 个测试全部正常通过。
- `cargo clippy --workspace --all-targets`：没有任何警告。
- `cargo build --workspace`：两个示例程序都能正常构建。

## 回退方式

本次改动集中在 State 请求流程、七种组件的 `show()` 与本帧状态传递。
建议整组回退；单独回退会破坏 `take_validated` 与 `handle_state` 的签名对应关系。
