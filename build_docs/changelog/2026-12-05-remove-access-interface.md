# 2026-12-05 移除 Access 类型接口

## 改动范围

本次完成 `build_docs/blueprint/dmi_supplement_phase1.md` 执行顺序的第 3 步：
移除 Access 类型接口及其全部依赖。状态查询分层、可操作性检查与新示例程序
还没有开始。

## 修改的文件

- `src/dmi/access.rs`：整份文件删除。
- `src/dmi.rs`：删除 `pub mod access;` 与 `pub use access::DMIAction;`。
- `src/dmi/call.rs`：
  - 删除 `access` 模块引用；
  - `DMIRequestType` 只剩 `State` 与 `Observation`，解析不再接受 `ACCESS`；
  - `check_widget_status` 不再有 Access 专用分支；
  - `execute` 的跨帧判断只剩 `change_widget_status` 的 State 请求；
  - `REQUEST_TYPE_INVALID` 建议改为“使用大写的 STATE 或 OBSERVATION”；
  - `INTERFACE_NOT_FOUND` 建议列出五个已注册接口；
  - `REQUEST_TYPE_UNSUPPORTED` 建议改为通用表述；
  - 测试改为检查 ACCESS 返回 `REQUEST_TYPE_INVALID`，
    同步入口拒绝 `change_widget_status` 并返回 `RUNTIME_CHANNEL_REQUIRED`。
- `src/dmi/console.rs`：删除 Access 会话推进；一批命令执行完后，
  如果命令列表非空，请求一次下一帧重绘。
- `src/dmi/observe.rs`：删除 `access` 引用与 `DMIFlags::with_actions`。
- `src/ui/widgets.rs`：
  - 删除全部 `access::take_actions` 与 `clicked_by_actions` 调用；
  - 状态记录改用 `DMIFlags::from_response`；
  - 按钮、单选框、下拉与滑块的点击判断改为真实点击或 `clicked` 触发；
  - 复选框的 `clicked` 触发改由组件自己翻转绑定值，
    并用 `response.changed()` 避免真实点击同帧翻转两次。
- `src/ui/id.rs`：删除 `located` 表与 `locate` 函数；
  `allocate` 与 `allocate_child` 的 egui 身份参数保留但不再保存，
  以维持现有调用形状。
- `src/dmi/state.rs`：测试中删除 7 处 Access 会话推进调用；
  新增“复选框 clicked 只翻转一次”的测试。
- `src/dmi/interface.rs`：状态应答注释改为只服务 OBSERVATION。
- `demo/dmi_gallery/src/main.rs`：请求类型下拉删除 ACCESS。
- `demo/dmi_matrix/drive.py`：删除末尾的 ACCESS 抽查；
  脚本说明改为指向新的补充蓝图。

## 验证结果

- `cargo test --workspace`：49 个测试全部正常通过。
- `cargo clippy --workspace --all-targets`：没有任何警告。
- `cargo build --workspace`：两个示例程序都能正常构建。

## 回退方式

本次改动覆盖多个文件，最直接的回退方式是撤回本轮提交；
如果只想恢复 Access，需要同时恢复 `src/dmi/access.rs`、请求类型、
控制台推进、`DMIFlags::with_actions`、组件虚拟动作调用与编号定位表。
这些改动彼此依赖，建议整组回退。
