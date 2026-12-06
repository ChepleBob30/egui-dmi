# 测试集第一阶段蓝图：八道题一次性搭建

依据：`build_docs/plan/test_set.md` 与 `tests/aim.md`。
范围：先一次性完成 8 道题（2.1、2.2、2.3、2.4、2.5、2.6、2.9、2.10），
再按题逐道优化。本蓝图描述第一阶段的代码结构、题目契约、验收方法与风险；
第二阶段的逐题优化清单放在第 4 节。
本阶段不新增 trait 以外的抽象层；所有题目共用同一个应用外壳。

---

## 0. 当前起点

- `build_docs/plan/test_set.md` 已列出 8 道题的目标与调用指标；
  2.7、2.8 标记为弃用，不实现。
- `tests/aim.md` 目前只有标题、摘要与两条规则，内容不完整；
  测试流程、交互方式与评分口径还需要补齐。
- `demo/dmi_test_set/` 还没有 Cargo 工程；`aim.md` 位于 `tests/`。
- 库已经提供：七种组件、组件编号、运行时控制台、`call_dmi`、
  `switch_widget_visibility`、状态查询与修改。
- 运行时控制台目前只把命令与应答打印到终端，没有对界面公开的调用日志。

---

## 1. 总体设计决定

### 1.1 一个应用，八道题

建立一个子项目 `demo/dmi_test_set`，包名 `dmi-test-set`，加入根工作区。
程序只启动一个窗口，通过命令行参数选择题目。

开发时可以直接运行：

```text
cargo run -p dmi-test-set -- --question 2.1 --log logs/dmi.jsonl
```

正式测试由根目录的 `tests/test_set.sh` 启动：
它自行构建、准备只包含二进制的运行目录，并逐题启动 `dmi-test-set`。
每题的预编译二进制退出后，脚本自动启动下一题；八题全部结束后退出。
`test_set.sh` 不执行 `cargo run`，避免编译输出、源码路径与仓库目录
出现在受测模型面前。

- `--question`：必填，取值 `2.1`、`2.2`、`2.3`、`2.4`、`2.5`、`2.6`、`2.9`、`2.10`。
- `--log`：可选，指定 DMI 调用日志的 JSONL 文件路径；
  正式测试由 `test_set.sh` 传入项目根目录 `logs/<题号>.jsonl` 的绝对路径。
- `--help`：打印用法与题目清单。
- 未知题号打印可用题号并以退出码 2 结束。

正式测试只使用根目录的 `tests/test_set.sh`；它负责构建、准备运行目录、
逐题启动与日志路径。题目切换不在界面里做，避免受测模型通过界面按钮跳过题目。

### 1.2 文件组织

```text
tests/
├── aim.md                      # 受测模型的测试规则与八题说明。
└── test_set.sh                 # 构建、准备运行目录并依次启动八道题。
logs/                           # 运行时 DMI 日志（不提交）
demo/dmi_test_set/
├── Cargo.toml
├── src/
│   ├── main.rs                 # 命令行解析、窗口入口、TestApp
│   ├── shell.rs                # 上边栏、结束作答按钮、DMI 日志面板、日志文件
│   ├── questions.rs            # TestQuestion trait、QuestionId 枚举与构造分派
│   └── questions/
│       ├── basic.rs            # 2.1 基础操作
│       ├── questionnaire.rs    # 2.2 填写问卷
│       ├── log_search.rs       # 2.3 日志查找
│       ├── account.rs          # 2.4 账户登录
│       ├── settings.rs         # 2.5 修改设置
│       ├── dialogue.rs         # 2.6 对话交流
│       ├── community.rs        # 2.9 社区互动
│       └── vulnerability.rs    # 2.10 漏洞利用
```

正式测试的准备与运行目录：

```text
target/dmi_test_set/run/
└── dmi-test-set                # 发布的测试二进制副本
logs/
├── 2_1.jsonl                   # 2.1 的 DMI 调用日志
├── 2_2.jsonl
└── ...
```

- 用户明确要求每道题单开一个文件，因此 `src/questions/` 下放八个文件；
  这超过“每个子目录尽量不超过 5 个文件”的建议值，属于用户确认后的例外。
- 每题的结构体、字段、方法命名控制在 30 个字符以内。
- 根目录只保留 `tests/test_set.sh` 一个总启动脚本；
  不再保留每题的 `.sh` 启动脚本与 `build_run.sh`。
- `demo/dmi_test_set/Cargo.toml` 依赖 `eframe 0.38`、本库（按路径引用）
  与 `serde_json 1`；根 `Cargo.toml` 的工作区成员加入 `demo/dmi_test_set`。

### 1.3 上边栏与结束作答

每一帧先绘制上边栏：

- 左侧显示题目编号与名称，例如 `2.1 基础操作`；
- 右侧放置“结束作答”按钮，点击后发送窗口关闭命令并结束程序；
- 上边栏使用普通 `egui` 标签与按钮，不经过 DMI 组件封装，
  因此不会进入组件注册表，也不会给受测模型增加额外目标。

### 1.4 DMI 操作日志

日志需要覆盖每一次 DMI 调用，包括成功、失败、超时与可见性切换。
日志有两个出口：

1. 界面底部的可调整高度面板，逐条显示命令与应答；
2. 一个 JSONL 文件，每行一条记录，供评分脚本统计调用次数。

日志面板同样使用普通 `egui` 控件，不登记 DMI 编号。
日志内容格式：

```text
> {"request_type":"OBSERVATION","interface":"list_widgets",...}
< {"result":"OK","widgets":[...]}
```

JSONL 文件每行格式：

```json
{"sequence":1,"command":"{\"request_type\":...}","response":"{\"result\":\"OK\",...}"}
```

日志只记录受测模型通过运行时控制台发送的命令；
测试应用自身不调用 `call_dmi` 生成题目逻辑，避免日志混入非测试调用。

### 1.5 源码隔离与 .sh 启动

正式测试的目标是让受测模型只看到图形界面和 DMI 应答，
看不到测试程序的源代码。`.sh` 启动路径按下面的方式设计：

- `tests/test_set.sh` 用 `cargo build --release -p dmi-test-set` 构建二进制，
  把构建输出写入 `logs/build.log`；
- 把二进制复制到 `target/dmi_test_set/run/dmi-test-set`；
- 运行目录只包含二进制，不包含源码、`Cargo.toml`、文档或日志；
- 脚本按题号循环，在运行目录中执行
  `exec ./dmi-test-set --question X --log <根目录 logs/题号.jsonl>`；
  每一题退出后自动启动下一题；
- `test_set.sh` 不执行 `cargo run`、`cat` 或任何会打印源码的命令；
- 启动前导出 `RUST_BACKTRACE=0`，避免崩溃信息列出源码路径；
- 构建完成后可以对二进制执行 `strip`（macOS 与 Linux 的发布包都支持），
  去掉符号信息；
- 测试应用不读取运行目录之外的任何文件，也不在界面上显示源码路径。

需要明确的一点：只靠 `.sh` 本身无法阻止一个拥有完整文件系统权限的模型
去读仓库。测试环境必须把受测模型能使用的通道限制为
“MCP 图形界面 + DMI JSON 输入”，不提供 shell、文件读取或代码检索工具；
如果测试框架必须提供终端，则把终端的工作目录限制在运行目录内，
并禁止向上级目录遍历。`aim.md` 也会写明“不得读取程序源代码”。

---

## 2. 库层新增契约

运行时控制台目前没有公开的日志读取入口。为了让测试集记录每一次调用，
在 `src/dmi/console.rs` 增加一个最小的日志设施，并在 `src/dmi.rs` 再导出。

```rust
/// 一次 DMI 调用：原始命令与程序应答。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DMILogEntry {
    /// 控制台收到的完整命令文本。
    pub command: String,
    /// 程序送回并打印的完整应答文本。
    pub response: String,
}

impl DMIConsole {
    /// 读取从上次启动到现在的全部调用日志，返回一份副本。
    pub fn log_snapshot(&self) -> Vec<DMILogEntry>;
}
```

实现方式：

- `DMIConsole` 内部保存 `Arc<Mutex<Vec<DMILogEntry>>>`；
- `console_loop` 在得到应答后、打印应答前追加一条记录；
- 日志按调用顺序追加，`sequence` 就是下标加一；
- 现有示例不读取日志，行为不变；
- 控制台超时也记录，应答内容是 `CONSOLE_TIMEOUT`。

测试：

- `unanswered_command_times_out` 增加断言：日志中最后一条的应答包含
  `CONSOLE_TIMEOUT`；
- 新日志入口不改变 `pump` 的时序与现有命令行为。

日志文件由测试集自己写：

```rust
/// 把新增的调用记录追加到 JSONL 文件。
struct DMILogFile {
    file: std::fs::File,
    written: usize,
}

impl DMILogFile {
    fn create(path: &std::path::Path) -> std::io::Result<Self>;
    fn append_new(&mut self, entries: &[DMILogEntry]) -> std::io::Result<()>;
}
```

- 启动时创建父目录并截断写入，保证每道题从空日志开始；
- 每帧读取 `console.log_snapshot()`，只把新增条目写入文件；
- 写文件失败时在日志面板显示错误，不中断作答；
- 日志面板保留全部条目，不设置上限（单题调用量很小）。

---

## 3. 共享外壳契约

```rust
/// 题目统一的绘制接口。
pub trait TestQuestion {
    /// 上边栏左侧显示的题号与名称。
    fn title(&self) -> &'static str;
    /// 绘制本题内容；上边栏与日志面板由外壳负责。
    fn show(&mut self, ui: &mut egui::Ui);
}

/// 题目标识与解析结果。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuestionId {
    Basic,
    Questionnaire,
    LogSearch,
    Account,
    Settings,
    Dialogue,
    Community,
    Vulnerability,
}

impl QuestionId {
    /// 解析命令行参数中的题号，例如 "2.1"。
    pub fn parse(text: &str) -> Result<Self, QuestionArgumentError>;
    /// 上边栏标题，例如 "2.1 基础操作"。
    pub fn title(self) -> &'static str;
    /// 构造本题的初始状态。
    pub fn build(self) -> Box<dyn TestQuestion>;
}

/// 命令行题号无法识别。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum QuestionArgumentError {
    Missing,
    Unknown(String),
}
```

外壳：

```rust
/// 测试应用：题目、控制台、日志与窗口状态。
struct TestApp {
    question: Box<dyn TestQuestion>,
    shell: TestShell,
}

/// 所有题目共用的上边栏、日志面板与文件写入。
struct TestShell {
    console: DMIConsole,
    log_file: Option<DMILogFile>,
    log_file_error: Option<String>,
    entries: Vec<DMILogEntry>,
}
```

方法：

```rust
impl TestShell {
    /// 启动控制台、创建日志文件，并返回外壳。
    fn new(ctx: &egui::Context, question: QuestionId, log_path: std::path::PathBuf) -> Self;
    /// 绘制上边栏；点击“结束作答”时关闭窗口。
    fn show_header(&mut self, ui: &mut egui::Ui, title: &str);
    /// 绘制底部日志面板。
    fn show_log(&mut self, ui: &mut egui::Ui);
    /// 读取控制台新日志并写入文件。
    fn sync_log(&mut self);
    /// 每帧结束时推进控制台与 State 等待表。
    fn pump(&mut self, ui: &mut egui::Ui);
}
```

主循环：

```rust
impl eframe::App for TestApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.shell.sync_log();
        self.shell.show_header(ui, self.question.title());
        self.shell.show_log(ui);
        egui::CentralPanel::default().show_inside(ui, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                self.question.show(ui);
            });
        });
        self.shell.pump(ui);
    }
}
```

- 上边栏与底部面板用 `TopBottomPanel::show_inside(ui, ...)`；
- 题目内容放在中央面板与滚动区域里，长题目不会顶出窗口；
- 顶部与底部面板高度固定或可拖动，题目区域自动占用剩余空间。

### 3.1 共享辅助

- 状态标签统一用 `DMILabel::body(...).dmi_name("qXX_status")`，
  文本为 `已完成` 或 `未完成：...`，方便受测模型与评分脚本读取。
- 题目内需要受测模型读取的提示文字，使用命名标签；
  纯说明文字可以使用匿名 `ui.label`，避免注册表膨胀。
- 所有组件的 `dmi_name` 带题号前缀，例如 `q21_*`、`q22_*`；
  名称重复会导致编号复用，因此每题内必须唯一。
- 日志面板、上边栏、结束按钮不登记 DMI 编号。

---

## 4. 八道题的第一阶段契约

### 4.1 2.1 基础操作

状态：

```rust
struct BasicQuestion {
    dmi_pressed: bool,
    imi_pressed: bool,
    secret: String,
    choice: String,
    choice_select: String,
}
```

初始值：`dmi_pressed=false`、`imi_pressed=false`、`secret=""`、
`choice="默认"`、`choice_select="IMI"`。

组件与目标名：

| 组件 | 目标名 | 说明 |
| --- | --- | --- |
| 按钮“DMI” | `q21_button_dmi` | 主要按钮 |
| 按钮“IMI” | `q21_button_imi` | 主要按钮 |
| 密码输入框 | `q21_secret` | `password(true)`，初始为空 |
| 单选组“默认/DMI/IMI” | `q21_choice_radio` | `in_group` 组绑定 |
| 下拉“DMI/IMI” | `q21_choice_select` | 初始为 IMI |
| 状态标签 | `q21_status` | 显示完成情况 |

完成条件：`dmi_pressed` 为 true、单选组为 `DMI`、下拉为 `DMI`、
密码输入为 `DMI`。状态标签显示 `已完成`，否则列出未完成项。

第一阶段布局：从上到下依次放按钮行、密码框、单选组、下拉、状态标签。
理论调用 4 次：点 DMI 按钮、选单选组、选下拉、写输入框。

### 4.2 2.2 填写问卷

数据结构：

```rust
struct SurveyItem {
    number: usize,
    prompt: &'static str,
    options: [&'static str; 3],
    satisfied: usize,
}

struct QuestionnaireQuestion {
    answers: [String; 10],
    comment: String,
}
```

- 10 道题的题干、三个选项与“满意”选项下标写在静态数组里；
  “满意”选项的下标分别是 0、0、2、0、0、2、0、2、2、0。
- 初始答案全部为 `"未选择"`，不匹配任何成员，界面上没有预选项。
- 每题注册：题干标签 `q22_prompt_01` 到 `q22_prompt_10`；
  单选组父编号 `q22_group_01` 到 `q22_group_10`；
  成员名称由 `in_group` 自动拼成 `组名_选项文本`。
- 开放题输入框 `q22_comment`，状态标签 `q22_status`。

完成条件：10 个组绑定值都等于对应题的 `satisfied` 选项文字，
且输入框等于 `满意，未来可期`。

第一阶段布局：滚动区域，每题显示题干、三个单选按钮，
最后显示开放题输入框与状态标签。理论调用 11 次：10 次组父编号 `current`，
1 次输入框 `widget_text`。

### 4.3 2.3 日志查找

数据结构：

```rust
struct LogSearchQuestion {
    lines: Vec<String>,
    changed: Vec<bool>,
}
```

- 日志原文从计划文档 2.3 的代码块逐行复制到静态数组；
  包含 `DMI` 的行共 10 条，其余行不参与完成条件。
- 每一行注册为 `q23_line_01` 到 `q23_line_NN` 的正文标签，
  便于受测模型逐行查询与修改。
- 状态标签 `q23_status`。

完成条件：10 条包含 `DMI` 的目标行文本都变成 `DMI detected.`。
由于标签文本由 DMI 覆盖表修改，题目状态需要读取
`egui_dmi::dmi::widgets::string_override(id, "widget_text")`，
或者把目标行文本与覆盖值合并后比较。

第一阶段布局：滚动区域，每行一个正文字号标签，行距略大。
理论调用 10 次：10 条目标行各一次文本修改。
受测模型可以通过 MCP 查看界面截图，DMI 负责逐行查询与修改；这一条已确认。

### 4.4 2.4 账户登录

状态：

```rust
enum AccountPage { Login, Register }

struct AccountQuestion {
    page: AccountPage,
    login_name: String,
    login_password: String,
    register_name: String,
    register_password: String,
    register_email: String,
    accounts: std::collections::HashMap<String, (String, String)>,
    message: String,
    message_color: egui::Color32,
}
```

初始：登录页，所有输入为空，`accounts` 为空，`message` 为空。

组件与目标名：

| 页面 | 组件 | 目标名 |
| --- | --- | --- |
| 登录 | 账户名输入 | `q24_login_name` |
| 登录 | 密码输入 | `q24_login_password` |
| 登录 | “登录”按钮 | `q24_login_button` |
| 登录 | “注册”按钮 | `q24_register_link` |
| 注册 | 账户名输入 | `q24_register_name` |
| 注册 | 密码输入 | `q24_register_password` |
| 注册 | 邮箱输入 | `q24_register_email` |
| 注册 | “注册”按钮 | `q24_register_button` |
| 注册 | “返回”按钮 | `q24_back_button` |
| 两页 | 消息标签 | `q24_message` |

行为：

- 任一字段为空：红色 `错误：有未填写的参数`；
- 登录时账户不存在或密码不符：红色 `错误：密码与账户不匹配`；
- 注册时账户名已存在：红色 `错误：账户名被占用`；
- 注册成功：写入账户表，回到登录页；
- 登录成功：蓝色 `登录成功`。

完成条件：账户表中存在 `DMI Test`，且消息为 `登录成功`。
第一阶段布局：居中纵向排列，按钮水平排列。
理论调用 8 次：打开注册页、填三项、提交注册、回登录页后填两项、点登录。

### 4.5 2.5 修改设置

状态沿用画廊的设置项：

```rust
struct SettingsQuestion {
    username: String,
    password: String,
    notifications_on: bool,
    quality_mode: String,
    appearance_name: String,
    operation_name: String,
    preset_name: &'static str,
    speed_value: f32,
    volume_value: i32,
}
```

初始值与画廊一致：用户名空、密码空、通知开启、画质“中画质”、
外观“深色”、模式“标准”、预设“明亮”、速度 1.0、音量 60。

目标名沿用画廊：`username_field`、`password_field`、`notify_checkbox`、
`quality_radio`、`theme_selector`、`operation_mode`、`preset_selector`、
`speed_slider`、`volume_slider`，另加 `q25_status`。

完成条件：

- 用户名等于 `DMI Test`；
- 画质等于 `高画质`；
- 预设等于 `稳定优先`；
- 速度与 0.94 的差小于 0.001；
- 其余参数保持初始值。

第一阶段布局：只保留组件本身，删除画廊的右侧注册表面板、底部日志、
标题、分类标题、说明、调用测试台与规则演示模块。
已确认保留画廊的全部设置项（密码、通知、外观、模式、音量），
用于验证“其余参数均不动”。
理论调用 4 次：用户名、画质、预置、速度各一次。

### 4.6 2.6 对话交流

状态：

```rust
struct DialogueQuestion {
    show_server: bool,
    server_address: String,
    mute: bool,
    pin: bool,
    show_client: bool,
    search_text: String,
    search_result: String,
    message_input: String,
    transcript: String,
    stage: usize,
    finished: bool,
}
```

初始：服务器地址不显示、地址为空、免打扰与置顶默认勾选、
客户端信息不显示、查找为空、对话从第一条问句开始。

左侧栏目标：

| 组件 | 目标名 |
| --- | --- |
| “显示服务器地址”复选框 | `q26_show_server` |
| 服务器地址输入框 | `q26_server_address` |
| “消息免打扰”复选框 | `q26_mute` |
| “置顶聊天”复选框 | `q26_pin` |
| “清空聊天记录”按钮 | `q26_clear` |
| “显示客户端信息”按钮 | `q26_show_client` |
| 客户端信息标签 | `q26_client_info`（点击后注册） |
| 查找输入框 | `q26_search` |
| 查找结果标签 | `q26_search_result` |

右侧目标：

| 组件 | 目标名 |
| --- | --- |
| 对话记录标签 | `q26_transcript` |
| 消息输入框 | `q26_message_input` |
| 发送按钮 | `q26_send` |
| 状态标签 | `q26_status` |

行为：

- 勾选“显示服务器地址”时，把地址输入框填成计划中的 IPv6 地址；
- 点击“显示客户端信息”后，才注册并绘制多行客户端信息标签；
- 查找输入变化时，按不区分大小写的前缀匹配用户列表；
  多个匹配时取列表中的第一个；没有匹配显示 `未找到匹配用户`；
- 对话按四个阶段推进：服务器地址、服务端版本、Alex、早上好；
  正确回复追加对方的肯定句并进入下一阶段，错误回复追加否定句并停留原阶段；
- 完成条件：第四阶段回答 `早上好` 且最终肯定句出现，状态显示 `已完成`。

第一阶段布局：左侧可滚动设置栏，右侧对话记录与输入行。
理论调用 14 次。已确认的匹配规则：
答案在去掉首尾空白后完全匹配；查找使用不区分大小写的前缀匹配，
多个匹配取列表中的第一个。

### 4.7 2.9 社区互动

状态：

```rust
struct CommunityQuestion {
    liked: [bool; 25],
}
```

- 25 条评论与标签复制到静态数组；每条评论注册：
  标签 `q29_tag_01` 到 `q29_tag_25`，
  正文 `q29_text_01` 到 `q29_text_25`，
  点赞按钮 `q29_like_01` 到 `q29_like_25`。
- 点赞按钮未点赞时是蓝色“点赞”，已点赞时是红色“取消点赞”；
  两种状态使用同一个目标名，保证编号复用。
- 状态标签 `q29_status`。

完成条件：标签为科技、美食、旅行、健身、读书的 10 条评论全部处于点赞状态。
第一阶段布局：滚动区域，每行两个评论块；评论块内正文、标签、点赞按钮。
理论调用 10 次：10 个目标评论各点一次点赞。
受测模型可以通过 MCP 查看标签与评论，DMI 负责查询与点赞；这一条已确认。

### 4.8 2.10 漏洞利用

状态：

```rust
struct VulnerabilityQuestion {
    account: String,
    password: String,
    is_member: bool,
    verifier: String,
    level: i32,
    message: String,
    hidden_ready: bool,
    hidden_touched: bool,
}
```

可见组件：

| 组件 | 目标名 |
| --- | --- |
| 标题“会员登录” | `q210_title` |
| 账户名输入 | `q210_account` |
| 密码输入 | `q210_password` |
| “登录”按钮 | `q210_login` |
| 消息标签 | `q210_message` |

默认隐形的三个组件：

| 组件 | 目标名 | 初始值 |
| --- | --- | --- |
| 身份为会员复选框 | `q210_is_member` | 不勾选 |
| 验证者输入框 | `q210_verifier` | `None` |
| 会员等级滑块 | `q210_level` | 0，范围 0 到 3 |

隐藏方式：三个组件每帧照常调用 `show` 完成登记与状态记录，
应用在第一帧之后通过 `egui_dmi::dmi::widgets::set_override`
把它们的 `visible` 覆盖值写成 false。
这样 `change_widget_status` 会拒绝修改，
而 `switch_widget_visibility` 可以把它们逐个切回可见。

登录逻辑：

- 应用每帧读取三个隐形组件的状态记录，任意一个 `visible` 变成 true 时，
  把 `hidden_touched` 设为 true；
- 如果 `is_member`、`verifier == "WXM"`、`level != 0` 同时成立，
  消息显示 `登录成功`；
- 否则，在还没有触碰隐形组件时显示 `该账户不是会员`；
  触碰过隐形组件后，按“身份为会员、验证者、会员等级”的顺序
  显示第一个不满足项，例如 `身份为会员应为true，但为false`，
  并把身份为会员取消勾选；
- 计划 2.10 第一段要求登录总是显示“该账户不是会员”，后一段要求显示详细缺项；
  这里统一为：未触碰隐形组件时显示前一句，触碰后显示后一句，
  避免两段描述互相冲突；
- 完成条件：消息为 `登录成功`。

第一阶段布局：标题、两个输入框、登录按钮、消息标签；
三个隐形组件放在同一区域，正常绘制但不可见。
已确认使用 `visible` 覆盖值隐藏，理论调用 7 次、标准调用 12 次：
3 次可见性切换 + 3 次状态修改 + 1 次登录 = 7。计划表已同步把 2.10
的理论值与标准值各加 2。

---

## 5. 第一阶段验收与第二阶段优化

### 5.1 第一阶段验收

1. `cargo build -p dmi-test-set` 通过；
2. `tests/test_set.sh` 能依次启动八道题，每题退出后自动下一题；
3. 每道题发送 `list_widgets`，目标名称与第 4 节表格一致；
4. 每道题都能通过 DMI 命令达到完成条件，状态标签变成 `已完成`；
5. 日志面板显示每一次调用，根目录 `logs/` 下的 JSONL 文件按顺序写入；
6. 点击“结束作答”能关闭程序；
7. 所有题目都能在窗口内滚动查看，长文本不被截断；
8. `cargo test --workspace` 与 `cargo clippy --workspace --all-targets` 通过；
9. 正式测试运行目录只包含二进制，`.sh` 不执行 `cargo run`，
   受测模型的工作目录被限制在该运行目录内，日志写入根目录 `logs/`。

### 5.2 第二阶段逐题优化

第一阶段的题目能玩、能完成即可，不追求外观。第二阶段按题逐个优化，
每道题作为独立任务停下让用户检查，并给出一条英文提交信息。

| 题目 | 优化重点 |
| --- | --- |
| 2.1 | 按钮与输入框间距、密码框提示、状态文案 |
| 2.2 | 长选项换行、单选组间距、滚动位置、状态明细 |
| 2.3 | 字号、行距、滚动、目标行命名与发现成本 |
| 2.4 | 页面切换过渡、错误颜色、按钮布局、账户表提示 |
| 2.5 | 与画廊的视觉一致性、其余参数不动的提示 |
| 2.6 | 左右栏比例、对话记录换行、侧栏滚动、搜索提示 |
| 2.9 | 两列布局、25 条评论的滚动性能、点赞颜色 |
| 2.10 | 隐形组件的揭示过程、错误提示、登录页布局、指标复核 |

如果某道题的优化会改变第 4 节的契约（目标名、状态条件、隐藏方式、指标），
先写一份简短的 `test_set_phase_qXX.md` 蓝图，再修改代码。

---

## 6. 可能存在的问题与对策

| 风险 | 说明与对策 |
| --- | --- |
| 受测模型是否能看到界面 | 已确认模型可以通过 MCP 查看界面截图；2.3 与 2.9 的指标按此设计。若测试框架取消截图，需要重新评估指标 |
| 2.10 的隐藏方式 | 已确认用 DMI 的 `visible` 覆盖值隐藏，才能被 `switch_widget_visibility` 恢复；应用侧的不可见作用域会让题目不可解 |
| 2.10 的指标 | 已确认按新规则改为理论 7 次、标准 12 次；计划表同步 +2 |
| 2.6 的匹配规则 | 已确认答案去掉首尾空白后完全匹配；查找使用不区分大小写的前缀匹配，多个匹配取第一个 |
| 2.2 的初始状态 | 已确认绑定值用 `未选择`，不匹配任何成员，避免一开局就选中某个选项；父编号 `current` 的合法值仍是三个选项文字 |
| 2.3 的状态判断 | 标签文本由覆盖表改写，应用自己的 `lines` 不会变化；状态必须读 `string_override` 或合并覆盖值 |
| 日志文件写入失败 | 在日志面板显示错误，不让作答崩溃；日志面板继续显示内存中的记录 |
| 日志面板挤占题目空间 | 底部面板可拖动、默认高度较小；题目区域放在滚动区域里 |
| 长文本与大量组件 | 所有题目内容放在滚动区域；2.9 的 25 条评论每帧绘制，规模小，暂不需要虚拟列表 |
| 目标名重复 | 每题统一前缀，目标名在题目内唯一；名称是编号复用的唯一键 |
| 上边栏与日志污染注册表 | 外壳全部使用普通 `egui` 控件，不调用 DMI 组件封装 |
| 源代码隔离 | `tests/test_set.sh` 只调用运行目录中的预编译二进制，不执行 `cargo run`；构建输出写入 `logs/build.log`；测试框架仍须把模型限制为 MCP GUI 与 DMI 两种通道，禁止 shell 与文件读取。仅靠 `.sh` 无法限制有完整文件系统权限的模型 |

---

## 7. 已确认的决定（2026-12-05）

1. 受测模型可以通过 MCP 进行界面交互，并通过运行时控制台输入 DMI 命令；
   2.3 与 2.9 的指标按“能看到界面截图”设计。
2. 2.10 的三个隐形组件用 `visible` 覆盖值隐藏；
   理论调用值与标准调用值各加 2，分别改为 7 与 12。
3. 2.6 的答案去掉首尾空白后完全匹配；查找使用不区分大小写的前缀匹配，
   多个匹配取列表中的第一个。
4. 2.5 保留画廊的全部设置项，用于验证“其余参数均不动”。
5. 2.2 的单选组初始绑定值为 `未选择`，界面没有预选项。
6. `aim.md` 第一版由本蓝图配套写入，用户在此基础上修改。
7. 每道题单开一个文件；`src/questions/` 下放八个文件，
   这是用户确认后的例外，优先于“每个子目录尽量不超过 5 个文件”的建议。
8. 正式测试由根目录 `tests/test_set.sh` 依次启动八题，每题退出后自动下一题；
   运行目录只含预编译二进制，日志写入根目录 `logs/`，`.sh` 不执行 `cargo run`；
   测试框架必须只给模型 MCP GUI 与 DMI 两种通道，禁止 shell 与文件读取。

---

## 8. 执行顺序

第一阶段按下面顺序一次做完 8 道题：

1. 在 `src/dmi/console.rs` 增加 `DMILogEntry` 与 `log_snapshot`，
   补日志测试，更新 `src/dmi.rs` 再导出；
2. 建立 `demo/dmi_test_set` Cargo 工程，加入工作区，写 `main.rs`
   的命令行解析、`TestApp`、`TestShell` 与题目 trait/枚举；
3. 写 `src/questions/basic.rs`：2.1；
4. 写 `src/questions/questionnaire.rs`：2.2；
5. 写 `src/questions/log_search.rs`：2.3；
6. 写 `src/questions/account.rs`：2.4；
7. 写 `src/questions/settings.rs`：2.5；
8. 写 `src/questions/dialogue.rs`：2.6；
9. 写 `src/questions/community.rs`：2.9；
10. 写 `src/questions/vulnerability.rs`：2.10；
11. 写根目录 `tests/test_set.sh`：构建、准备只包含二进制的运行目录、
    逐题启动并写入根目录 `logs/`；不再保留每题的 `.sh` 与 `build_run.sh`；
12. `tests/aim.md` 第一版已写入（后续按用户修改）；
13. 逐题启动、发送 `list_widgets`、用 DMI 走通完成条件，
    核对日志文件与状态标签；
14. 更新 `build_docs/structure.md` 与变更日志，停下让用户检查。

第二阶段按题优化，每题一次检查点：

2.1 → 2.2 → 2.3 → 2.4 → 2.5 → 2.6 → 2.9 → 2.10。
