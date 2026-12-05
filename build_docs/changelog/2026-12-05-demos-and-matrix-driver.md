# 2026-12-05 门禁示例与矩阵驱动升级

## 改动范围

本次完成 `build_docs/blueprint/dmi_supplement_phase1.md` 执行顺序的第 6 步：
新增门禁示例，升级矩阵示例与驱动脚本。文档改写留给下一步。

## 修改的文件

- `Cargo.toml`：工作区加入 `demo/dmi_gate`。
- `demo/dmi_gate/Cargo.toml`、`demo/dmi_gate/src/main.rs`：新增门禁示例。
  - 普通按钮 `gate_button`、可切换可见性的按钮 `gate_toggle`、
    禁用按钮 `gate_disabled`、独立编号下拉 `gate_select`、
    布局隐藏按钮 `gate_scoped`。
  - 接入运行时控制台，持续重绘，便于观察隐藏、禁用与菜单状态。
- `demo/dmi_matrix/src/main.rs`：新增可丢弃的探测按钮 `matrix_probe`，
  用于可见性切换与禁用后的失败测试。
- `demo/dmi_matrix/drive.py`：按新规则重写。
  - 失败应答按 simple、standard、complex 三级核对字段；
    删除最低档位与 `STATE_DENIED`。
  - 状态查询按新分层核对：simple 的注册表四元组、standard 的文本与类型字段、
    complex 的可用、可见与交互标志。
  - 下拉子项与组头先断言收起状态下的 `ACTION_FAILED`，
    再展开菜单逐目标测试，最后收起。
  - 增加 `switch_widget_visibility` 的隐藏、拒绝、恢复流程；
    对单选组成员与下拉组头断言指向上级的建议；
    对探测按钮最后写入 `enabled: false`，断言后续修改被拒绝。
  - 删除 ACCESS 相关用例，保留空参数、未知编号、类型反例与已删参数检查。
- `build_docs/structure.md`：目录树加入 `dmi_gate`，更新矩阵示例与驱动说明。

## 验证结果

- `python3 demo/dmi_matrix/drive.py`：
  矩阵全部通过，24 个目标 × 17 个参数 × 3 个详细等级。
- `cargo test --workspace`：53 个测试全部正常通过。
- `cargo clippy --workspace --all-targets`：没有任何警告。
- `cargo build --workspace`：三个示例程序都能正常构建。
- 门禁示例冒烟测试：发送 `list_widgets`，正常返回五个根目标与三个下拉子项。

## 回退方式

删除 `demo/dmi_gate` 并从工作区成员中移除，恢复矩阵示例与驱动脚本的旧版本即可。
本轮没有改动库代码。
