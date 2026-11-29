# DMI Phase 7 蓝图：接口简化重构与矩阵测试 demo

依据：`build_docs/plan/dmi.md` §2.2 至 §3.3，以及本轮确认的设计决定。
本蓝图描述目标契约、检查方法与执行顺序，经用户批准后开工。

---

## 1. 设计决定（汇总）

1. 删除 `UIEntry`，同时删除 function 机制本身：
   注册表不再保存功能名列表，不保留任何功能说明；
   DMI 执行 Access 操作时一律使用左键点击作为触及方式；
2. 交互参数只保留 `clicked` 与 `focused`，删除 `hovered`、`pressed`；
3. 标签类组件（标签、下拉组头）不提供鼠标操作相关参数；
4. 参数受理的统一标准：**写入后没有真实效果的参数一律拒绝**。
   真实效果指以下三种之一：改变绘制、改变交互判定、
   让调用方逻辑照常执行一次；只改上报数字的写入不接受；
5. 复选框、单选（含组成员）、滑块、下拉子项与组头支持修改描述文本；
6. `enabled`、`visible` 与 egui 实际行为对齐：
   覆盖值同时作用于绘制、交互判定与上报三处；
7. 有层级关系的修改：父编号直接写绑定值，
   子编号与孙编号通过模拟点击完成；
8. 子组件与孙组件不再显示 `selected`，
   只有显示选中状态的父级组件才能修改绑定值；
9. 单选组采用真正的组绑定（新构造方法，见 §5）；
10. 失败应答字段裁剪统一按计划 §2.4：simple 档只有 `result`，
    standard 档加 `reason` 与 `error_code`，complex 档再加 `suggestion`。

## 2. 注册表契约（`src/ui/id.rs`、`src/ui.rs`）

- 删除 `UIEntry` 枚举（`src/ui.rs`）及其全部引用；
- `DMIRecord` 缩减为四个字段：`id`、`kind`、`parent`、`name`；
  `function` 字段删除；`parent` 从二元组改为单个 `DMIId`，
  根记录的上级为系统编号 0；
- `allocate(egui_id, kind, name)` 与
  `allocate_child(egui_id, kind, name, parent)`：
  不再接收功能映射参数；
- 登记条件只剩名称：无名称的组件仍返回 `DMIId::SYSTEM` 且不登记；
  `valid_function`、`ROOT_FUNCTION` 及功能名相关的校验、拒绝路径删除；
- 相关的 `revision`、快照、复用逻辑不变。

## 3. Access 改动（`src/dmi/access.rs`、`src/dmi/interface.rs`）

- 虚拟动作 `DMIAction` 只保留 `Click`（右键、双击、悬停、聚焦动作删除）；
- 会话推进改为：目标编号不在场时，按注册表的 parent 链从根到叶
  依次对祖先投递左键点击，逐帧等待目标出现，出现后执行本步动作；
  对组头的点击在 egui 里无副作用（不可选中），对下拉父编号的点击
  即展开或收起弹出层，投递前先检查目标是否已在场，避免误收起；
- `FUNCTION_NOT_FOUND` 错误码随 function 机制一并废弃，
  `build_docs/interface.md` 错误列表同步删除该条目，
  其余错误码与触发条件不变；
- `check_widget_status` 的 ACCESS 类型行为不变（触及后回同一份状态应答）。

## 4. 参数词汇表与受理矩阵

### 4.1 OBSERVATION 输出

| 详细等级 | 输出字段 |
| --- | --- |
| simple | `widget_name`、`widget_type`、`widget_text` |
| standard | 加 `enabled` 与类型专属字段（见下表），不再有 `widget_function` |
| complex | 再加 `clicked`、`focused`、`changed`、`rect`、`visible`（不再有 `hovered`、`pressed`） |

类型专属字段：复选框 `checked`；独立单选框 `selected`；
单选组父与下拉父 `current`、`options`；滑块 `value`、`minimum`、`maximum`；
子组件与孙组件、组头、标签、按钮、输入框没有额外字段
（子项的 `selected` 不再显示，选中情况通过父编号的 `current` 观察）。

### 4.2 State 受理矩阵

"拒绝"= 返回 `ARGUMENT_NOT_FOUND`（simple 档为裸 `FAILED`）。
每格都是"写入有真实效果"才保留：

| 参数 | 按钮 | 标签 | 输入框 | 复选框 | 独立单选 | 组成员 | 单选组父 | 下拉父 | 下拉子/孙 | 组头 | 滑块 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `widget_text`(simple) | 覆盖 | 覆盖 | 绑定 | 覆盖 | 覆盖 | 覆盖 | 拒绝 | 拒绝 | 覆盖 | 覆盖 | 覆盖 |
| `checked`(std) | 拒绝 | 拒绝 | 拒绝 | 绑定 | 拒绝 | 拒绝 | 拒绝 | 拒绝 | 拒绝 | 拒绝 | 拒绝 |
| `selected`(std) | 拒绝 | 拒绝 | 拒绝 | 拒绝 | 覆盖 | 拒绝 | 拒绝 | 拒绝 | 拒绝 | 拒绝 | 拒绝 |
| `current`(std) | 拒绝 | 拒绝 | 拒绝 | 拒绝 | 拒绝 | 拒绝 | 绑定 | 绑定 | 拒绝 | 拒绝 | 拒绝 |
| `value`(std) | 拒绝 | 拒绝 | 拒绝 | 拒绝 | 拒绝 | 拒绝 | 拒绝 | 拒绝 | 拒绝 | 拒绝 | 绑定 |
| `enabled`(std) | 覆盖 | 覆盖 | 覆盖 | 覆盖 | 覆盖 | 随组 | 覆盖 | 覆盖 | 覆盖 | 随组 | 覆盖 |
| `clicked`(cpx) | 触发 | 拒绝 | 触发 | 触发 | 触发 | 触发 | 拒绝 | 触发 | 触发 | 拒绝 | 触发 |
| `focused`(cpx) | 覆盖 | 拒绝 | 覆盖 | 覆盖 | 覆盖 | 覆盖 | 拒绝 | 覆盖 | 拒绝 | 拒绝 | 覆盖 |
| `changed`(cpx) | 拒绝 | 拒绝 | 触发 | 触发 | 触发 | 触发 | 拒绝 | 触发 | 触发 | 拒绝 | 触发 |
| `visible`(cpx) | 覆盖 | 覆盖 | 覆盖 | 覆盖 | 覆盖 | 随组 | 覆盖 | 覆盖 | 覆盖 | 随组 | 覆盖 |
| `rect`(cpx) | 拒绝 | 拒绝 | 拒绝 | 拒绝 | 拒绝 | 拒绝 | 拒绝 | 拒绝 | 拒绝 | 拒绝 | 拒绝 |

矩阵要点：

- `rect` 只能观察不能修改：真实位置由布局决定，
  写入只改上报数字，按统一标准删除（观察输出保留）；
- `clicked`：按钮按下、输入框/滑块聚焦、复选框切换、单选成员选中、
  下拉父展开收起、子项点选——全部有真实效果；
  标签、组头没有点击语义，单选组父不是可点击控件，三者拒绝；
- `focused`：只对可获得键盘焦点的形态开放（标签、组头、
  逻辑父编号、弹出层内的子项与孙项拒绝）；
- `changed`：只对有绑定数据的组件开放；
  按钮没有数据可变，标签、组头、逻辑父编号同理，均拒绝；
- 组成员、组头的 `enabled`、`visible` 跟随单选组父或下拉父的覆盖值
  （见 §6），自身不再单独受理，避免与组内实际行为脱节。

## 5. 绑定值与模拟点击的统一

- **下拉父编号 `current`**：直接写绑定值（现状保持），当帧生效；
- **单选组改为真正的组绑定**：新构造方法
  `DMIRadio::in_group(&mut 组值, 选项文本)`，
  成员选中态 = 绑定值等于本成员文本；同一绑定值加相同组名的成员
  共享一个父编号。父编号的 `current` 当帧直写绑定值，
  不再投递虚拟点击；调用方读取同一个变量，天然同步；
  旧的 `DMIRadio::new(bool, text).group(name)` 组用法删除；
- **子编号与孙编号的 `clicked`**：模拟一次左键点击。
  下拉子项、孙项点选后写回父绑定值并收起弹出层；
  单选组成员点选后本轮上报 `clicked=true` 且组绑定值当帧写入
  （与鼠标点击同效，调用方逻辑照常执行）；
- **单选组父编号聚合快照**：`current` 从组绑定值推导，
  `options` 从成员登记顺序收集；不再读取成员上报，
  删除 `DMIBasics::OptionItem` 的 `selected` 字段
  （子项不再显示，内部点选判断用的是绑定值与文本比较，不依赖它）。

## 6. 覆盖值生效核对表

| 组件 | enabled 绘制/交互 | visible 跳过绘制 | 现状 | 改动 |
| --- | --- | --- | --- | --- |
| 按钮 | 自绘分支 | 早退路径 | 已生效 | 复查 |
| 标签 | 灰显绘制 | 早退路径 | 部分 | 补灰显 |
| 输入框 | `interactive` | 早退路径 | 已生效 | 复查 |
| 复选框 | `add_enabled` | 早退路径 | 已生效 | 复查 |
| 独立单选 | `add_enabled` | 早退路径 | 已生效 | 复查 |
| 组成员 | 跟随组父覆盖 | 跟随组父，整组跳过 | 未实现 | 新增 |
| 单选组父 | 写入并作用于成员 | 同左 | 未实现 | 新增 |
| 下拉父 | `add_enabled_ui` | 早退路径 | 已生效 | 复查 |
| 下拉子/孙 | 跟随父覆盖，逐行禁用 | 跟随父覆盖，逐行 `set_invisible` | 未实现 | 新增 |
| 组头 | 同上 | 同上 | 未实现 | 新增 |
| 滑块 | 无（缺陷） | 早退路径 | **缺陷** | 补 `.enabled()` 与门控 |

`widget_text` 覆盖同步进绘制：输入框写绑定文本；
按钮、标签、复选框、单选（含成员）、滑块标签、下拉子项与组头
显示文本按覆盖值绘制；下拉父编号不接受该参数。

## 7. 矩阵测试 demo `demo/dmi_matrix`

### 7.1 程序

eframe 窗口，只放七种组件，不加任何说明文字：

| 组件 | 名称 | 编号形态 |
| --- | --- | --- |
| 标签 | `matrix_label` | 父 |
| 按钮 | `matrix_button` | 父 |
| 输入框 | `matrix_field` | 父 |
| 复选框 | `matrix_check` | 父 |
| 独立单选框 | `matrix_radio` | 父 |
| 单选组 ×3 成员（组绑定） | `matrix_group` | 父 + .1/.2/.3 |
| 扁平下拉（子项独立编号）×3 选项 | `matrix_flat` | 父 + .1/.2/.3 |
| 扁平下拉（不启用子编号）×3 选项 | `matrix_plain` | 仅父 |
| 分组下拉（2 组 ×2 选项） | `matrix_grouped` | 父 + .1/.2 组头 + .n.m 孙项 |
| 滑块 | `matrix_slider` | 父 |

- 每个交互组件的调用方写回逻辑照常存在
  （按钮把点击次数写进观察点标签，见下）；
- **效果观察点**：`matrix_label` 文本绑定调用方变量，
  触发类参数生效后由调用方写入标记文字，
  用于断言"触发确实执行了调用方逻辑"；
- 接入运行时控制台（`DMIConsole::spawn` + 每帧绘制结束时 `pump`）；
- 每帧 `request_repaint_after(16ms)` 持续重绘，
  排除"没有输入事件所以会话不推进"的干扰。

### 7.2 驱动脚本 `demo/dmi_matrix/drive.py`

- 目标全集 = 从注册表应答枚举出的全部编号
  （`matrix_plain` 同时验证不存在子编号）；
- 参数全集 = 16 项：`widget_name`、`widget_type`、`widget_text`、
  `enabled`、`checked`、`selected`、`current`、`options`、`value`、
  `minimum`、`maximum`、`clicked`、`focused`、`changed`、`rect`、
  `visible`；
- 轮次 = 固定详细等级，simple → standard → complex，一轮一档；
- 每步三连：`check_widget_status` → 单参数 `change_widget_status` →
  `check_widget_status`；
- 附加抽查：空参数 STATE、未登记编号 999、每参数一次类型反例、
  ACCESS 逐层左键触及收起弹出层里的孙项、
  单选组父 `current` 当帧复查、观察点标签文本断言。

### 7.3 预期规则

按 §4.2 矩阵逐格生成：受理→OK 且复查体现真实效果；
拒绝→`ARGUMENT_NOT_FOUND`（simple 档裸 `FAILED`）且全部字段不变；
等级不足→`STATE_DENIED`；类型不符→`ARGUMENT_INVALID`；
失败应答形状按 §1.10 裁剪。
脚本第一条不匹配即停止并打印步骤、命令、实际、预期、依据；
我修复后从断点续跑，直到全矩阵通过。

## 8. 执行顺序

1. **重构**：§2 至 §6 的全部代码改动，含既有测试迁移
   （`id.rs` 严格登记测试、`access.rs` 触及测试、`interface.rs`
   字段断言、`observe.rs`/`state.rs` 测试、gallery 的预登记块与
   单选组用法）；`cargo test --workspace` 与
   `cargo clippy --workspace --all-targets` 全绿；
2. **demo**：新建 `demo/dmi_matrix` 与 `drive.py`；
3. **矩阵执行**：跑通全部轮次，发现 bug 即停、即修、续跑；
4. **文档**：`docs/id-system.md`、`docs/design-system.md`、
   `build_docs/interface.md`、`build_docs/structure.md`
   按新契约重写相关段落；
   写 `build_docs/changelog/2026-11-29-dmi-simplification.md`。

## 9. 影响文件清单

| 文件 | 改动 |
| --- | --- |
| `src/ui.rs` | 删除 `UIEntry` 与再导出 |
| `src/ui/id.rs` | `DMIRecord` 四字段化、登记函数简化、功能校验删除、测试迁移 |
| `src/ui/widgets.rs` | 功能常量全删、登记调用改签名、`in_group` 新构造、覆盖生效补齐、`OptionItem` 去掉 `selected` |
| `src/dmi/observe.rs` | `DMIFlags` 删除 `hovered`、`pressed`；动作判定函数简化 |
| `src/dmi/widgets.rs` | `merge_into` 删除对应分支 |
| `src/dmi/state.rs` | `COMMON_ARGS` 缩减、参数常量按新矩阵调整、测试迁移 |
| `src/dmi/access.rs` | 动作枚举缩减、按 parent 链逐层左键揭示、FUNCTION 校验删除 |
| `src/dmi/interface.rs` | 输出字段调整（删 `widget_function`、子项 `selected` 等） |
| `src/dmi/call.rs` | `FUNCTION_NOT_FOUND` 常量删除 |
| `build_docs/interface.md` | 错误列表更新 |
| `demo/dmi_gallery` | 适配新签名与新语义 |
| `demo/dmi_matrix` | 新建 |

## 10. 可能存在的问题与对策

| 风险 | 说明与对策 |
| --- | --- |
| 单选组旧 API 删除影响 gallery 与测试 | `in_group` 一次迁移到位，旧组用法不留兼容层（本项目只服务测试，保留最简路径） |
| 弹出层内逐行 `set_invisible` 后仍能点选隐藏项 | 隐藏行同时禁用交互判定，与 egui 行为一致 |
| ACCESS 逐层点击对已展开下拉造成收起 | 投递前检查目标在场；已在场不再点击 |
| 触发族复查值回到 false 被误判失败 | 脚本对触发族的断言放在观察点与绑定字段，复查交互位预期即 false |
| 子项 `selected` 删除后旧脚本或文档引用残留 | 第 8.4 步统一清理，历史 changelog 保留原文不追改 |

## 11. 本阶段不做

覆盖表清空接口对外暴露；批量修改；网络通道；
Access 超时策略调整；greet 接口改动；计划文档自身修改
（其示例中残留的 `UIEntry` 字样由用户决定去留）。

## 12. 判定确认

`rect` 的修改能力与 `changed` 在按钮、标签、组头、单选组父上的
受理已按用户确认取消；矩阵中所有"拒绝"条目一律返回
`ARGUMENT_NOT_FOUND`（simple 档为裸 `{"result":"FAILED"}`）。
无其他待决问题。
