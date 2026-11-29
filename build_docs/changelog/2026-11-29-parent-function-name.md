# 2026-11-29 记录字段调整：上级信息改存功能名

- 依据：`build_docs/plan/dmi.md` §3.2 的 Access 设计决定，本轮只完成字段与
  登记接口调整，Access 接口本身留待后续实现。

## 改动

- `src/ui/id.rs`：
  - `DMIRecord.parent` 类型从 `(DMIId, UIEntry)` 改为 `(DMIId, String)`，
    第二个元素记录"触及本条目要执行的上级功能名"，
    DMI 操作时用它到上级记录的 `function` 映射里解析出具体触及方式；
  - 新增常量 `ROOT_FUNCTION: &str = "Direct"`，根组件的上级固定为
    `(0, "Direct")`，表示没有上级、直接可见；
  - `allocate_child` 的 `touch: UIEntry` 参数改为 `parent_function: &str`，
    空功能名会被拒绝登记（返回 `SYSTEM`，不写入条目）；
  - 功能映射校验中原有的"列表不允许包含 Direct"检查随变体移除而删除，
    其余校验（功能名非空、列表非空、功能名不重复）保持不变；
  - `Display` 输出中上级功能名按字符串显示，例如
    `(1.1, "select", (1, "expand"), "theme_selector_浅色", [("pick", [LeftClick])])`。
- `src/ui.rs`：`UIEntry` 枚举移除 `Direct` 变体，其余变体不变。
- `src/ui/components.rs`：三处子项登记改传上级功能名字符串——
  下拉选项与分组组头传 `"expand"`，单选组成员传 `"select"`；
  相应测试断言同步。

## 验证

- `cargo test --workspace`：30/30 全部正常通过；
  拒绝矩阵新增"空上级功能名"用例。
- `cargo clippy --workspace --all-targets`：没有任何警告。

## 后续衔接

Access 接口实现（`build_docs/blueprint/dmi_phase5.md` 定稿）直接消费
本字段的语义：沿路径每一步用上级功能名解析触及方式，
功能映射为空时报 `FUNCTION_NOT_FOUND`。

## 回退方式

- 字段类型与参数改动集中在注册表与三处登记调用，git 回退即可恢复。
