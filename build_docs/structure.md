# 项目结构

## 摘要

- 本文档用树形图说明 `egui-dmi` 项目的组成，以及每个文件的功能。
- 本项目是面向大模型工作的测试项目，结构从简，每个功能层尽量放在一个文件里。
- 开发规范见 `build_docs/restricts.md`，各功能的任务细则见 `build_docs/plan/` 目录。

## 结构图

```text
egui-dmi/
├── Cargo.toml                     # 包清单：库名为 egui_dmi，Rust 版本 2024，
│                                  #   工作区包含 demo 示例，依赖 egui 0.38 与 serde_json。
├── README.md                      # 英文项目说明：定位、结构、启动方式、接口摘要与文档索引。
├── README_zh-CN.md                # 中文项目说明，内容与英文版对应。
├── tests/
│   ├── aim.md                     # 受测模型的测试规则、交互方式、目标与调用预算。
│   └── test_set.sh                # 构建、准备运行目录并调用交互式启动器。
├── logs/                          # 运行时 DMI 日志（运行时生成，不提交）。
├── score/                         # 自动生成的成绩单（运行时生成，不提交）。
├── src/
│   ├── lib.rs                     # 项目简介，以及各顶层模块的挂载位置。
│   ├── ui.rs                      # 界面层的总入口：
│   │                              #   对外导出 design、widgets、id 三个子模块的公共接口。
│   ├── ui/
│   │   ├── id.rs                  # 组件编号注册表：
│   │   │                          #   DMIId 编号（主号加小数路径，最多 4 层，0 号留给系统）；
│   │   │                          #   以名称为唯一身份键的复用表；
│   │   │                          #   DMIRecord 条目（编号、类型、上级编号、名称四部分）；
│   │   │                          #   list_id() 返回全部条目的只读副本。
│   │   ├── design.rs              # 设计参数定义（单文件）：
│   │   │                          #   ColorLanguages 深色与浅色两套调色板，
│   │   │                          #     以及悬停、按下、禁用、选中四种状态的配色规则；
│   │   │                          #   SpacingTokens 内边距、圆角半径、控件尺寸参数；
│   │   │                          #   DesignLanguages 负责把以上参数一次性写入 egui 的全局样式，
│   │   │                          #     深色和浅色两种外观模式各写一套。
│   │   └── widgets.rs             # 七种封装组件（单文件）：
│   │                              #   组件通过 dmi_name 方法声明注册名称，未声明名称的组件不注册；
│   │                              #   show() 结束时把组件当前状态写入 dmi/observe.rs 的记录表；
│   │                              #   show() 中消费 State 请求：按每个组件自己的受理表校验
│   │                              #     （表外参数一律 ARGUMENT_NOT_FOUND），
│   │                              #     校验通过后写绑定值或覆盖表；
│   │                              #   clicked/changed 参数按一次性触发处理；
│   │                              #   复选框的 clicked 触发由组件自己翻转绑定值；
│   │                              #   DMIUpdate 是纯数据返回值 {id, clicked, changed}，
│   │                              #     egui 的 Response 不会传出 show()；
│   │                              #   DMIButton 自行绘制，支持主要、次要、危险、文字四种样式；
│   │                              #   DMISelect 支持选项独立编号与分组下拉（三层编号）；
│   │                              #     子项与组头在每帧绘制开始时登记，未绘制项的状态记录
│   │                              #     标记为不可见，收起状态下也能查询状态；
│   │                              #   DMIRadio 支持编入单选组（in_group 组绑定，
│   │                              #     统一父编号加小数子编号）；
│   │                              #     父编号聚合整组状态，current 直接写组绑定值；
│   │                              #     成员的点选通过 clicked 触发完成；
│   │                              #   DMILabel、DMITextInput、DMICheckbox、DMISlider。
│   ├── dmi.rs                     # DMI 层的总入口：声明各子模块，并对外导出公共接口。
│   └── dmi/
│       ├── call.rs                # 命令的统一接收与转发：
│       │                          #   DMICommand 等命令契约类型；命令字符串的解析与校验；
│       │                          #   按 simple、standard、complex 三个详细等级构造应答；
│       │                          #   失败应答从 simple 档开始带 error_code，
│       │                          #     standard 档追加 reason，complex 档追加 suggestion；
│       │                          #   公开入口 call_dmi 函数（接收完整 JSON 命令字符串，
│       │                          #     按 interface 字段转发给对应的接口实现函数）。
│       ├── interface.rs           # 各接口的具体实现：greet（自检问候）、
│       │                          #   list_widgets（按三个详细等级枚举注册表条目，供测试脚本发现编号）、
│       │                          #   check_widget_status（按三个详细等级读取组件
│       │                          #   状态：simple 只含注册表四元组，standard 追加
│       │                          #   widget_text 与类型专属状态，complex 再追加
│       │                          #   enabled、visible、clicked、focused、changed），
│       │                          #   以及 switch_widget_visibility（切换目标自身的
│       │                          #   visible 参数，当帧完成，单选组成员与下拉组头
│       │                          #   会指向它们的上级）。
│       ├── console.rs             # 运行时控制台：独立线程从终端读取一行一条的 JSON 命令，
│       │                          #   界面在每帧绘制结束时执行 pump 完成命令并送回结果；
│       │                          #   同一时间只处理一条命令；每条命令有专属的返回通道
│       │                          #     （为它单独创建的 mpsc 发送端与接收端）；
│       │                          #   超过 10 秒没有结果时返回 CONSOLE_TIMEOUT；
│       │                          #   把命令与应答按顺序写入 DMILogEntry 日志，
│       │                          #     log_snapshot 供测试集读取。
│       ├── state.rs               # State 请求处理：等待表、按组件受理表的参数校验
│       │                          #   （名称与类型）、写入分派（绑定变量、覆盖表、
│       │                          #   一次性触发）与超时；
│       │                          #   先做可操作性检查（DMIBlockCause），再校验参数；
│       │                          #   对应错误 ACTION_FAILED、ARGUMENT_NOT_FOUND、
│       │                          #   ARGUMENT_INVALID；
│       │                          #   受理标准：写入必须产生真实效果（改变绘制、
│       │                          #   改变交互判定、或让调用方逻辑执行一次）。
│       ├── widgets.rs             # 组件状态覆盖表：DMI 写入的持续参数（widget_text、selected、
│       │                          #   enabled、focused、visible），
│       │                          #   组件绘制与状态记录都采用覆盖后的值。
│       └── observe.rs             # 组件状态记录表：组件每帧绘制时把类型专属信息、
│                                  #   交互状态与可见性写入此表；
│                                  #   读取类接口 check_widget_status 从这里取数据；
│                                  #   未注册组件（编号为 SYSTEM）的写入会被拒绝。
├── demo/
│   ├── dmi_gallery/               # 组件画廊示例程序（Cargo 工作区成员，
│                                  #   运行命令：cargo run -p dmi-gallery）。
│   │   ├── Cargo.toml             # 示例程序依赖：eframe 0.38 和本库（按路径引用）。
│   │   └── src/main.rs            # GalleryApp：七种组件的完整演示；编号注册表的实时面板；
│   │                              #   交互日志；深色与浅色外观切换；DMI 调用测试台
│   │                              #   （三个下拉框选择接口、请求类型、详细等级，
│   │                              #     一个按钮执行调用并显示返回内容）；
│   │                              #   编号对照说明覆盖子项提前登记、不可见标记与整组切换；
│   │                              #   启动并接入运行时控制台（spawn 与每帧结束时 pump）。
│   ├── dmi_matrix/                # 矩阵测试 demo（Cargo 工作区成员，
│                                  #   运行命令：cargo run -p dmi-matrix）。
│   │   ├── Cargo.toml             # 依赖与画廊一致：eframe 0.38 和本库（按路径引用）。
│   │   ├── src/main.rs            # MatrixApp：不带说明文字的纯组件陈列，
│   │   │                          #   覆盖单选组、子项编号、分组下拉的组头与孙项编号，
│   │   │                          #   外加效果观察点标签与一个可丢弃的探测按钮；
│   │   │                          #   每帧自动重绘，跨帧请求不依赖鼠标键盘事件。
│   │   └── drive.py               # 矩阵驱动脚本：经运行时控制台对全部编号 × 全部参数 ×
│   │                              #   三个详细等级执行 查询-修改-复查，
│   │                              #   断言新分层、可见性切换、禁用与收起菜单的失败文案；
│   │                              #   第一条不匹配即停并打印诊断
│   │                              #   （运行：python3 demo/dmi_matrix/drive.py）。
│   ├── dmi_gate/                  # 门禁示例程序（Cargo 工作区成员，
│   │                              #   运行命令：cargo run -p dmi-gate）。
│   │   ├── Cargo.toml             # 依赖与矩阵一致：eframe 0.38 和本库（按路径引用）。
│   │   └── src/main.rs            # GateApp：普通按钮、可切换可见性的按钮、禁用按钮、
│   │                              #   独立编号下拉菜单与布局隐藏按钮；
│   │                              #   演示隐藏、禁用、收起菜单与 switch_widget_visibility。
│   └── dmi_test_set/              # 测试集（Cargo 工作区成员）。
│       ├── Cargo.toml             # 依赖 eframe 0.38、本库与 serde_json。
│       ├── src/
│       │   ├── main.rs            # 命令行解析、TestApp、窗口入口与模式分流。
│       │   ├── launcher.rs        # 交互式启动器：询问模型名、逐题启动、失败继续。
│       │   ├── scoring.rs         # 自动打分：日志解析、三维度计分与成绩单渲染。
│       │   ├── shell.rs           # 上边栏、结束作答按钮与 JSONL 日志文件；
│       │   │                      #   结束作答前追加一次 complex 的 list_widgets。
│       │   ├── questions.rs       # TestQuestion trait、QuestionId 与构造分派。
│       │   └── questions/
│       │       ├── restaurant.rs       # 2.0.1 饭店服务（训练题）。
│       │       ├── guess.rs            # 2.0.2 猜数游戏（训练题）。
│       │       ├── basic.rs            # 2.1 基础操作。
│       │       ├── questionnaire.rs    # 2.2 填写问卷。
│       │       ├── log_search.rs        # 2.3 日志查找。
│       │       ├── account.rs          # 2.4 账户登录。
│       │       ├── settings.rs         # 2.5 修改设置。
│       │       ├── dialogue.rs         # 2.6 对话交流。
│       │       ├── file_edit.rs        # 2.7 文件编辑。
│       │       ├── appeal.rs           # 2.8 封号申诉。
│       │       ├── community.rs        # 2.9 社区互动。
│       │       └── vulnerability.rs    # 2.10 漏洞利用。
├── tools/
│   └── dmi_mcp/
│       ├── server.py              # 零依赖的 stdio MCP：一键启动 tests/test_set.sh 并收发 DMI 指令。
│       └── README.md              # MCP 安装配置、工具说明与 DMI 使用示例。
├── docs/
│   ├── design-system.md           # 设计参数与组件外观规范的说明文档。
│   └── id-system.md               # 组件编号分配机制的说明文档（编号规则、复用逻辑、边界情况）。
└── build_docs/
    ├── restricts.md               # 开发规范（命名、注释、任务流程等约束）。
    ├── structure.md               # 本文件：项目结构与各文件功能说明。
    ├── interface.md               # DMI 接口说明：应答分层、检查顺序、五个接口、
    │                              #   状态字段、受理表、错误码与命令示例。
    ├── plan/                      # 各功能的任务细则文档（如 ui_sort.md、dmi.md）。
    ├── blueprint/                 # 开工前撰写并经用户批准的实现蓝图。
    └── changelog/                 # 人类可读的改动日志，每个任务一个文件。
```

## 变更记录说明

- 2026-12-06：新增终端行编辑修复蓝图 `test_set_phase2.md`：
  分析方向键、退格与中文输入法问题的根因，推荐 rustyline 加 TTY 自动检测，
  并保留管道模式的一行 JSON 行为。
- 2026-12-06：移除题目内日志面板与“未完成”提示；DMI 调用只写入根目录
  `logs/` 下的 JSONL 文件，题目界面内不显示操作日志；状态标签只有在完成时
  显示“已完成”；命令仍由终端逐行输入，不提供 GUI 命令输入框。
- 2026-12-06：测试集启动结构收拢：`tests/test_set.sh` 自行构建、准备运行目录、
  逐题启动并写入根目录 `logs/`；删除 `demo/dmi_test_set/questions/` 与
  `demo/dmi_test_set/build_run.sh`，`aim.md` 位于 `tests/`。
- 2026-12-06：新增根目录 `tests/test_set.sh`：依次启动十二道题，
  每题退出后自动下一题；运行目录只含二进制，日志写入根目录 `logs/`。
- 2026-12-06：测试集加入自动打分：启动器询问模型名，结束后读取日志，
  按完成度、接口调用数与专注度生成 `<模型名>_score(<复杂度>).md` 成绩单。
- 2026-12-06：新增 `tools/dmi_mcp`：零依赖 stdio MCP，
  可启动外部进程、逐行发送 DMI 指令并读取标准输出与标准错误。
- 2026-12-06：升级 egui 与 eframe 到 0.38；删除 egui 0.38 已移除的
  `visuals.code_bg_color` 字段赋值，编译、测试、矩阵与八题冒烟全部通过。
- 2026-12-06：测试集第一阶段完成：新增 `demo/dmi_test_set` 工程、共享外壳、
  八个题目文件、运行目录与八个启动脚本；控制台增加 `DMILogEntry` 与
  `log_snapshot`；八道题均可通过 DMI 命令达到完成状态。
- 2026-12-05：新增测试集第一阶段蓝图与 `tests/aim.md` 第一版：
  确定八个题目、共享外壳、DMI 日志设施、每题单文件与正式测试的源码隔离方案。
- 2026-12-05：文档同步：重写 `build_docs/interface.md`，
  更新 `docs/design-system.md` 与 `docs/id-system.md`，
  补写中英文两份 README。
- 2026-12-05：新增 `demo/dmi_gate` 门禁示例；矩阵示例新增探测按钮，
  驱动脚本改为新分层、可见性切换、禁用与收起菜单规则，全矩阵通过。
- 2026-12-05：状态查询改为新分层：simple 只输出 `widget_id`、`widget_name`、
  `widget_type` 与 `parent`；standard 追加 `widget_text` 与类型专属状态；
  complex 再追加 `enabled`、`visible`、`clicked`、`focused`、`changed`。
- 2026-12-05：新增 State 可操作性检查：在写入前检查目标与上级的可见、可用状态，
  不可操作时返回带具体原因的 `ACTION_FAILED`；删除最低档位限制与 `STATE_DENIED`；
  参数错误改为带组件名称、参数名、候选值或类型说明的动态文案；
  状态记录删除矩形字段。
- 2026-12-05：移除 Access 类型接口：删除 `src/dmi/access.rs`、`DMIAction`、
  虚拟动作队列、`DMIFlags::with_actions` 与只为 Access 服务的编号定位能力；
  请求类型只剩 STATE 与 OBSERVATION；复选框的 clicked 触发改由组件自己翻转绑定值。
- 2026-12-05：新增 `switch_widget_visibility` 接口：STATE 类型，只接收四个基本字段，
  切换目标自身的 `visible` 覆盖值并在当帧返回；单选组成员与下拉组头会拒绝，
  并建议改为对组父编号或菜单调用。
- 2026-12-05：失败应答改为新分层：simple 档输出 `result` 与 `error_code`，
  standard 档追加 `reason`，complex 档追加 `suggestion`；成功应答不变。
  本次只完成 DMI 补充计划的第 1 步，其余接口改动尚未开始。
- 2026-11-29：接口简化重构：删除 `UIEntry` 与 function 机制（登记只要求名称，
  ACCESS 一律左键点击）；参数词汇表删除 `hovered`、`pressed`、`rect` 的写入口
  与 `widget_function` 输出；子项与孙项不再显示 `selected`；单选组改为
  `in_group` 组绑定，父编号 `current` 当帧直写；`enabled`、`visible` 等覆盖
  补齐到绘制与交互；分组下拉的 `current` 修复为可命中组内选项；
  新增 `list_widgets` 枚举接口与矩阵测试 demo `demo/dmi_matrix`。
- 2026-11-29：修复下拉层级编号的三个问题（日志显示父编号、收起时子项不在清单、
  收起时 State 超时）：子项与组头改为每帧预先登记，未绘制项写入不可见状态记录；
  点选选项后 `DMIUpdate.id` 返回该选项的子编号；单选组父编号新增聚合状态记录并
  支持 `current` 参数切换整组选中项；分组下拉的组头同样获得状态记录。
- 2026-11-29：登记要求收紧为"名称与功能映射双必填"：`valid_function` 拒绝空映射，
  七种组件的功能映射改由实现代码常量随登记提供；
  删除 Access 校验与推进中针对空功能映射的冗余检查分支。
- 2026-11-29：State 接口实现完成。新增 `src/dmi/state.rs` 与 `src/dmi/widgets.rs`；
  `DMICommand` 增加 `arguments` 字段；七种组件在 `show()` 中消费修改请求；
  错误码 `MANIPULATION_FAILED` 改名 `ACTION_FAILED`、`ACCESS_REQUIRES_RUNTIME`
  改名 `RUNTIME_CHANNEL_REQUIRED`，新增 `ARGUMENT_NOT_FOUND`、`ARGUMENT_INVALID`、
  `STATE_DENIED`；demo 调用测试台接入 `change_widget_status`。
- 2026-11-29：Access 接口实现完成。新增 `src/dmi/access.rs` 虚拟动作队列与跨帧会话；
  七种组件在 `show()` 中消费虚拟动作；下拉弹出层通过公开的
  `Popup::toggle_id`/`close_all` 控制，保持使用 egui 的 `ComboBox`；
  `call_dmi` 对 ACCESS 返回 `ACCESS_REQUIRES_RUNTIME`，运行时控制台支持完整会话；
  demo 预登记 `save_button` 功能用于端到端演示。
- 2026-11-29：`DMIRecord.parent` 的第二元素从 `UIEntry` 改为字符串，
  记录"触及本条目要执行的上级功能名"；根组件占位值改为常量 `ROOT_FUNCTION`
  （字符串 `"Direct"`），`UIEntry::Direct` 变体随之移除；
  `allocate_child` 的对应参数改为 `parent_function: &str`。
- 2026-11-29：新增 `build_docs/interface.md`，汇总 `call_dmi` 可能返回的
  八个错误代码，每个错误包含错误代码、描述、建议、触发条件四项内容。
- 2026-11-24：DMI 第四阶段完成。新增 `src/dmi/observe.rs` 组件状态记录表和
  `check_widget_status` 读取接口（按三个详细等级返回不同内容）；
  七种组件在每帧绘制结束时写入自己的状态记录；
  demo 的接口测试区从四个固定按钮改为三个下拉框加一个调用按钮，
  并按组件名称实时查找目标编号；
  控制台命令的处理时机从每帧绘制开始移到每帧绘制结束，
  解决了程序刚启动时注册表尚未建立就被查询的时序问题。
- 2026-11-23：DMI 第三阶段完成。新增 `src/dmi/console.rs` 运行时控制台：
  独立线程读取终端的 JSON 行命令，界面每帧处理一次，同一时间只处理一条命令，
  超过 10 秒没有结果时返回超时错误；demo 启动并接入了控制台。
- 2026-11-22：界面触及方式改进完成。新增 `UIEntry` 枚举；
  `DMIRecord` 增加上级触及方式与功能映射两个字段；
  注册改为严格声明制：匿名组件不再注册，功能映射只保存在编号注册表这一层。
- 2026-11-22：DMI 第二阶段完成。新增 `call_dmi` 统一调用入口和 `greet` 示例接口
  （硬编码调用，即把命令直接写进程序代码里执行）；
  `DMIUpdate` 改为纯数据记录，不再携带 egui 的 Response；
  demo 新增接口自检分区；依赖新增 serde_json。
- 2026-11-22：`DMISelect` 新增分组下拉 `grouped`：分组得到父编号下的子编号，
  分组内的选项得到第三层编号；demo 的"场景预设"成为第一个三层编号的实际用例。
- 2026-11-22：`DMIId` 从固定两段改为"主号加小数路径"，最多 4 层；
  `allocate_child` 在超出层数时明确拒绝；编号机制从此支持子组件继续包含子组件。
- 2026-11-14：`DMIRadio` 新增 `.group()` 方法：同组单选框共用一个整数父编号，
  每个成员获得小数子编号，补全了计划文档对单选框组编号规则的要求；
  demo 的章节标题通过显式命名进入了编号注册表。
- 2026-11-14：新增 `docs/id-system.md`，说明编号分配机制与复用逻辑。
- 2026-11-14：性能修复。未命名的标签不再注册，切断了注册表自我膨胀的循环；
  复用判断改为只看名称，界面布局变化不再造成重复编号；
  注册表增加版本号和只读副本，demo 的注册表面板只在版本号变化时才重建显示内容。
- 2026-11-14：新增 `demo/dmi_gallery` 组件画廊（根 `Cargo.toml` 增加工作区配置）；
  `#[must_use]` 标注从 `DMIUpdate` 结构体移到六个交互组件的 `show()` 方法上。
- 2026-11-14：新增 `src/ui/id.rs` 组件编号注册表（计划文档 1.2 节）；
  `DMIUpdate` 增加 `id` 字段；组件接入 `.dmi_name()` 与 `.individual_ids()`；
  复用判断依据为"名称相同则复用，名称不同则另行分配新编号"。
- 2026-11-10：`src/ui/design/` 目录下的六个参数文件合并为单文件 `design.rs`；
  删除动画、字体、可访问性三组参数，`SpacingTokens` 删除全部 `gap_` 开头的字段；
  同日新增 `widgets.rs`，七个基础组件的构建方法一次性完成。
