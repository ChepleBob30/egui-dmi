# 2026-11-29 DMI Phase 7：接口简化重构与矩阵测试

- 依据：`build_docs/plan/dmi.md` 与已批准的蓝图
  `build_docs/blueprint/dmi_phase7.md`。

## 接口简化（结构性改动）

- 删除 `UIEntry` 枚举与整套 function 机制：
  `DMIRecord` 缩减为编号、类型、上级编号、名称四部分，
  根条目的上级是系统 0 号；登记只要求声明名称；
  ACCESS 会话改为沿上级编号链从根到叶逐层投递左键点击；
  应答不再输出 `widget_function`，`FUNCTION_NOT_FOUND` 错误随之取消；
- 参数词汇表删除 `hovered` 与 `pressed`（枚举、状态记录、覆盖表、
  应答输出全链路同步删除）；交互状态字段剩 `clicked`、`focused`、
  `changed` 三个；
- State 受理的统一标准：写入必须产生真实效果
  （改变绘制、改变交互判定、或让调用方逻辑执行一次），
  做不到就返回 `ARGUMENT_NOT_FOUND`。落到矩阵上：
  `rect` 只读不写；标签与下拉组头不接受 `clicked`、`changed`；
  下拉子项与孙项不接受 `focused`、`selected`；
  单选组成员不接受 `enabled`、`visible`（跟随组父编号）；
  单选组父编号与按钮不接受 `changed`；
- 子项与孙项不再显示 `selected`，选中情况通过父编号的
  `current`、`options` 观察；`DMIBasics::OptionItem` 删除 `selected` 字段。

## 单选组改造

- 新构造方法 `DMIRadio::in_group(组名, &mut 组绑定值, 选项文本)`：
  整组成员共用一个绑定值，选中状态即"绑定值等于成员文本"；
  旧 `DMIRadio::new(bool, text).group(名称)` 用法删除；
- 父编号的 `current` 直接写组绑定值，当帧生效、当帧可复查；
  成员编号通过 `clicked` 触发完成点选（同帧写绑定值）；
- 父编号聚合快照（`observe_group_parent`）：候选来自成员登记顺序，
  当前选中直接读组绑定值，状态位取成员并集，矩形取可见成员外接矩形。

## 覆盖值与绘制对齐（缺陷修复）

- 滑块补上 `enabled` 支持与 `.enabled()` 构建方法：
  之前 `enabled` 覆盖只改上报数字，鼠标依旧可以拖动（缺陷）；
- 复选框的 `widget_text` 覆盖现在同步进绘制：
  之前只改上报文本、窗口里标签不变（用户在 demo 窗口观察到）；
  回归测试 `checkbox_text_override_reaches_canvas`
  直接扫描本帧绘制图元里的文字，证明绘制层与上报层一致；
- 标签的 `enabled` 覆盖现在会灰显绘制文字；
- 下拉弹出层内的每一行选项按自身覆盖值绘制：
  `widget_text` 改显示文本、`enabled` 禁用该行、
  `visible` 为 false 时保留占位但不绘制；
  收起状态的子项快照同样采用覆盖后的文本与可用性；
- 分组下拉的 `current` 修复：之前校验与写回只看扁平选项列表，
  组内选项永远返回 `ARGUMENT_INVALID`；现在统一从
  扁平选项与各组选项中查找（新增自由函数 `find_option_value` 与
  方法 `DMISelect::option_texts`），`options` 输出也包含组内候选。

## 新增接口 `list_widgets`

- OBSERVATION 类型、系统 0 号；simple 档返回条目数量，
  standard 及以上返回每条的编号、名称、类型、上级编号；
  矩阵测试脚本用它枚举全部目标。

## 矩阵测试 demo（`demo/dmi_matrix`）

- 纯组件窗口（无任何说明文字）：标签、按钮、输入框、复选框、
  独立单选框、单选组（3 成员）、扁平下拉（子项独立编号，3 选项）、
  无子编号下拉、分组下拉（2 组 ×2 选项，覆盖组头与孙项编号）、滑块；
  效果观察点标签 `matrix_effect` 由调用方在触发类参数生效后写入；
- 每帧自动重绘，跨帧请求不依赖输入事件；
- 驱动脚本 `drive.py`：23 个编号 × 16 个参数 × 3 个详细等级，
  每步执行 查询-修改-复查 并核对应答形状，
  附加空参数、未登记编号 999、类型反例、已删除参数、
  无子编号验证、ACCESS 从收起状态逐层触及孙项并点选；
- 首轮矩阵发现并修复的问题：触发当帧复查仍见 true（脚本等待帧）、
  覆盖生效延迟一帧的复查时机（脚本等待帧）、
  分组下拉 `current` 校验缺失（库缺陷，见上）；
  另有用户在窗口里直接观察到的复选框绘制缺陷（见上一节）。
  矩阵的应答断言只能核对上报层，绘制层由图元扫描测试
  与人工观察补位——这正是蓝图第 6 节预留的核对方式。
- 脚本在 `widget_text` 步骤结束后把显示文本恢复为声明值，
  矩阵跑完时 demo 窗口回到初始外观，便于人工复核。
  最终 23 × 16 × 3 全矩阵通过。

## 文档同步

- `docs/id-system.md`：条目结构、登记步骤、单选组、流程实例
  全部按四元组与新接口改写；
- `docs/design-system.md`：登记条件、组件调用写法（含 `in_group`）、
  接口清单（含 `list_widgets`）、输出字段与修改规则改写；
- `build_docs/interface.md`：删除 `FUNCTION_NOT_FOUND`，
  重写 `ARGUMENT_NOT_FOUND`、`ACTION_FAILED` 的触发条件；
- `build_docs/structure.md`：文件说明与变更记录同步；
- 历史 changelog 保留当时的说法，不追改。
