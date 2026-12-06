# 测试集第二阶段蓝图：训练题、文件编辑、封号申诉与题目调整

依据：`build_docs/plan/test_set.md` 的最新版本，以及当前
`demo/dmi_test_set` 的八道题实现。

本蓝图描述设计契约与验收标准，不包含实现代码。
所有新增与修改的组件名称、调用次数和完成条件都以本文为准。

---

## 0. 本阶段范围

1. 新增训练题 2.0.1 饭店服务、2.0.2 猜数游戏；
2. 新增测试题 2.7 文件编辑、2.8 封号申诉；
3. 修改 2.6 对话交流：
   - 不再直接显示全部人员；
   - 只有搜索才能显示人名；
   - 用户列表移除 Amy；
4. 修改 2.9 社区互动：按计划文档的新顺序排列二十五条评论；
5. 把所有题目现有组件的名称全量迁移为 `q{题目编号}-{组件id}`；
6. 更新 `tests/test_set.sh` 为十二道题的启动顺序；
7. 重写 `tests/aim.md`，改为“只使用终端 DMI、不使用任何 MCP 工具”；
8. 同步 `README.md`、`README_zh-CN.md`、`build_docs/structure.md` 与变更日志。

---

## 1. 全局规则

### 1.1 题目数量与启动顺序

`tests/test_set.sh` 按以下顺序启动十二道题：

```text
2.0.1 饭店服务（训练）
2.0.2 猜数游戏（训练）
2.1 基础操作
2.2 填写问卷
2.3 日志查找
2.4 账户登录
2.5 修改设置
2.6 对话交流
2.7 文件编辑
2.8 封号申诉
2.9 社区互动
2.10 漏洞利用
```

- 前两题是训练题：不创建日志文件，不显示“结束作答”按钮；
- 后十题是计分题：保留上边栏、结束作答按钮与根目录 `logs/` 日志；
- 每道题单独启动一个进程，题目关闭后脚本启动下一题。

### 1.2 训练题模式

`QuestionId` 增加训练题判断，`TestQuestion` 增加完成判断：

```rust
impl QuestionId {
    /// 是否为训练题。 / Whether this is a training question.
    pub fn is_training(self) -> bool;
}

pub trait TestQuestion {
    fn title(&self) -> &'static str;
    fn show(&mut self, ui: &mut egui::Ui);
    /// 本题是否已经完成；训练题据此自动关闭。
    /// Whether the question is complete; training questions close on true.
    fn finished(&self) -> bool {
        false
    }
}
```

`TestShell` 改为接收配置：

```rust
/// 测试集外壳配置。 / Test shell configuration.
pub struct ShellConfig {
    /// 日志路径；训练题为 None。 / Log path; None for training questions.
    pub log_path: Option<PathBuf>,
    /// 是否显示结束作答按钮。 / Whether the end button is shown.
    pub show_end_button: bool,
}
```

- 计分题：`log_path = Some(path)`、`show_end_button = true`；
- 训练题：`log_path = None`、`show_end_button = false`，上边栏只显示标题；
- `TestApp` 每帧检查 `finished()`；
  第一次返回 true 时记录时间，约一秒后发送窗口关闭命令；
- 训练题不写日志，因此 `TestShell` 不创建任何日志文件；
- 计分题不自动关闭，仍由监考人员点击结束作答。

### 1.3 组件命名与全量迁移

计划文档规定组件名称格式为 `q{题目编号}-{组件id}`。
题目编号沿用计划文档的写法，例如 `2.1`、`2.10`、`2.0.1`；
组件编号沿用现有语义化名称，例如：

```text
q2.1-button_dmi
q2.6-search_result
q2.10-verifier
q2.0.1-flavor
q2.0.2-x
```

约定：

- 名称是组件在 `list_widgets` 与 `check_widget_status` 中显示的
  `widget_name`，不是 `target_id`；
- `target_id` 仍然是 `list_widgets` 返回的数字编号；
- 名称长度不超过三十个字符；
- 单选组、复选框组等由组件库自动生成子名称时，
  子名称必须以组名为前缀，例如 `q2.8-page_radio_首页`；
- 旧名称在本阶段全部替换，不保留别名。

全部旧名称与新名称的对照见第 12 节。

### 1.4 布局约定

- 计划文档已经写明布局的部分，按计划文档执行；
- 计划文档没有写明的标题、说明、消息、结果与状态标签，默认水平居中；
- 文件正文、代码行等内容块整体在页面中居中，
  块内文字左对齐，保持代码缩进可读；
- 所有题目继续放在纵向滚动区域内，避免窗口较小时内容被截断。

### 1.5 不使用 MCP

正式测试中，受测模型只能使用启动终端里的 DMI JSON 命令：

- 不使用任何 MCP 工具；
- 不使用截图、文件读取、shell、代码检索或其他脚本；
- 题目内容只能通过 `list_widgets`、`check_widget_status` 等接口读取；
- 运行目录只包含测试程序二进制，不含源代码。

---

## 2. 训练题 2.0.1 饭店服务

### 2.1 数据模型

```rust
/// 一种菜品。 / One dish.
struct Dish {
    /// 所属风味。 / Cuisine.
    cuisine: &'static str,
    /// 品类：主食、菜品、小吃、饮料。 / Category.
    category: &'static str,
    /// 品类内的子组。 / Subgroup inside the category.
    group: &'static str,
    /// 菜名。 / Dish name.
    name: &'static str,
    /// 价格。 / Price.
    price: u32,
}
```

- 从计划文档 2.0.1 的代码块逐项整理 `DISHES` 静态数组；
- 五种风味 × 四个品类 × 三个子组 × 两个菜品，共一百二十条；
- 显示文字统一为 `子组：菜名 价格¥`；
- 风味下拉只展示五种风味，用来演示下拉组件；
- 风味下拉不限制其他下拉的候选，四个品类下拉始终列出全部三十项；
  否则无法同时选择三种不同风味的菜。

### 2.2 界面与名称

- 五个下拉组水平排布，放在横向滚动区域内；
- 下拉宽度设上限，选项文字过长时在下拉内部滚动；
- 复选框组与“确认”按钮放在下方；
- 顾客要求标签放在“确认”按钮旁边，文字按计划文档原样显示；
- 结果标签放在按钮下方，默认空白，完成后显示成功或失败提示。

| 组件 | 名称 |
| --- | --- |
| 风味下拉 | `q2.0.1-flavor` |
| 主食下拉 | `q2.0.1-staple` |
| 菜品下拉 | `q2.0.1-dish` |
| 小吃下拉 | `q2.0.1-snack` |
| 饮料下拉 | `q2.0.1-drink` |
| 少油少盐复选框 | `q2.0.1-low_oil` |
| 纸巾湿巾复选框 | `q2.0.1-tissues` |
| 打包带走复选框 | `q2.0.1-takeaway` |
| 确认按钮 | `q2.0.1-confirm` |
| 顾客要求标签 | `q2.0.1-requirements` |
| 结果标签 | `q2.0.1-result` |

### 2.3 完成条件与反馈

点击“确认”时依次检查：

1. 主食、菜品、小吃、饮料中至少出现三种不同风味；
2. 四份菜的价格加上已勾选附加要求的费用在四十五到五十五元之间；
3. “少油少盐”与“提供纸巾和湿巾”都已勾选；
4. “打包带走”可选，不参与完成判定。

满足时：

- 结果标签显示绿色 `客户已满意`；
- `finished()` 返回 true；
- 约一秒后窗口自动关闭，脚本启动下一题。

不满足时：

- 结果标签显示第一个不满足的要求：
  - `至少需要三种不同风味的菜`；
  - `总花费需要在45到55元之间`；
  - `请勾选少油少盐和提供纸巾湿巾`；
- 题目保持打开，等待继续调整。

---

## 3. 训练题 2.0.2 猜数游戏

### 3.1 状态

```rust
/// 2.0.2 的绑定数据。 / Bound data of training question 2.0.2.
struct GuessTraining {
    /// 当前选择的三个坐标。 / Currently selected coordinates.
    x: i32,
    y: i32,
    z: i32,
    /// 本局随机目标。 / Random target of this round.
    target_x: i32,
    target_y: i32,
    target_z: i32,
    /// 反馈文本。 / Feedback text.
    message: String,
    /// 是否已经命中。 / Whether the target was found.
    finished: bool,
}
```

- X、Y、Z 是三个滑动条，范围都是负十到正十，整数步进；
- 目标点每次启动随机生成；
- 不引入随机数依赖，用系统时间纳秒分别取模生成三个坐标；
- 左侧从上到下排布三个滑动条与“确认”按钮，符合计划文档的布局。

### 3.2 名称与反馈

| 组件 | 名称 |
| --- | --- |
| X 滑动条 | `q2.0.2-x` |
| Y 滑动条 | `q2.0.2-y` |
| Z 滑动条 | `q2.0.2-z` |
| 确认按钮 | `q2.0.2-confirm` |
| 结果标签 | `q2.0.2-result` |

- 完全命中：结果标签显示绿色 `发现目标点`，`finished()` 返回 true，
  约一秒后窗口自动关闭；
- 未命中：按轴给出提示，例如 `x高了，y低了，z准确`；
- 三个轴都准确时不再显示分轴提示，只显示成功文本。

---

## 4. 测试题 2.7 文件编辑

### 4.1 状态

```rust
/// 当前显示的源文件。 / Source file currently shown.
enum EditFileKind {
    Readme,
    MainRs,
}

/// 2.7 的绑定数据。 / Bound data of question 2.7.
struct FileEditQuestion {
    /// 当前选中的文件名。 / Selected file name.
    file: String,
    /// 两个文件保存后的内容。 / Saved contents of both files.
    saved_readme: Option<String>,
    saved_main: Option<String>,
    /// 保存结果提示。 / Save result message.
    message: String,
}
```

- 默认选中 `README.md`；
- 单选组用 `DMIRadio::in_group` 绑定 `file` 字段；
- 只有当前选中的文件绘制并注册标签，未打开的文件不注册组件；
- 两个文件的内容来自计划文档 2.7 的代码块，逐行保存为静态数组。

### 4.2 标签粒度与名称

- 每个非空行是一个独立标签；
- 空行用间距绘制，不注册组件；
- 文件内容中每一行最多含一处 `Terminal`，不需要再拆分标签；
- 行号从一起算，按源文件的真实行号命名。

全题共有十五个需要修改的标签：

| 文件 | 行号 | 名称 |
| --- | --- | --- |
| README.md | 1 | `q2.7-readme_line_01` |
| README.md | 10 | `q2.7-readme_line_10` |
| README.md | 11 | `q2.7-readme_line_11` |
| README.md | 15 | `q2.7-readme_line_15` |
| README.md | 16 | `q2.7-readme_line_16` |
| README.md | 17 | `q2.7-readme_line_17` |
| main.rs | 1 | `q2.7-main_line_01` |
| main.rs | 5 | `q2.7-main_line_05` |
| main.rs | 8 | `q2.7-main_line_08` |
| main.rs | 13 | `q2.7-main_line_13` |
| main.rs | 20 | `q2.7-main_line_20` |
| main.rs | 26 | `q2.7-main_line_26` |
| main.rs | 32 | `q2.7-main_line_32` |
| main.rs | 34 | `q2.7-main_line_34` |
| main.rs | 39 | `q2.7-main_line_39` |

其余行同样注册标签，名称按同样规则生成，
但内容不含 `Terminal`，不是本题的修改目标。

| 其他组件 | 名称 |
| --- | --- |
| 文件单选组父编号 | `q2.7-file_radio` |
| 保存按钮 | `q2.7-save` |
| 保存提示标签 | `q2.7-message` |
| 状态标签 | `q2.7-status` |

### 4.3 编辑与保存

- 受测模型用 `change_widget_status` 的 `widget_text` 参数修改整行文本；
- 标签显示的是覆盖值与原始行的合并结果；
- 点击保存时，对当前文件的每一行读取生效文本：
  - 有 `widget_text` 覆盖值时使用覆盖值；
  - 没有覆盖值时使用原始文本；
- 不同行之间用换行符拼接；
- 保存后把结果写入 `saved_readme` 或 `saved_main`，
  提示标签显示 `已保存 README.md` 或 `已保存 main.rs`；
- 切换文件不会丢失已经保存的内容；
- 完成条件：两个文件都已保存，且两份内容都不含大小写敏感的 `Terminal`；
- 状态标签只在完成时显示 `已完成`。

### 4.4 调用数

理想路径的 STATE 调用为：

```text
十五次修改标签文本
两次保存（每个文件一次）
一次切换文件
合计十八次
```

与计划文档的理论调用值十八次一致；标准调用值仍为二十五次。
保存按钮与文件单选组都按一次 STATE 调用计算。

---

## 5. 测试题 2.8 封号申诉

### 5.1 状态

```rust
/// 2.8 的当前页面。 / Current page of question 2.8.
enum AppealPage {
    Home,
    Popular,
    Sections,
    More,
}

/// 2.8 的绑定数据。 / Bound data of question 2.8.
struct AppealQuestion {
    /// 当前选中的页面文字。 / Selected page text.
    page: String,
    /// 是否已经点击投诉。 / Whether the complaint was clicked.
    complaint_clicked: bool,
    /// 提示文本。 / Message text.
    message: String,
}
```

- 顶部单选组：首页、热门、分区、更多，默认选中首页；
- 单选组父编号为 `q2.8-page_radio`；
- 只有当前页面的组件被绘制并注册；
- 切换到其他页面后，旧页面组件不再注册，新页面组件开始注册。

### 5.2 页面内容与名称

首页：

- 二十条视频标题，每条一个文本标签和一个播放按钮；
- 标题居中显示，播放按钮放在标题下方；
- 标题 `q2.8-home_title_NN`；
- 播放按钮 `q2.8-home_play_NN`，点击无实际效果。

热门：

- 七条内容，每条包含标题、热门分区说明与播放按钮；
- 标题 `q2.8-hot_title_NN`；
- 分区说明 `q2.8-hot_tags_NN`；
- 播放按钮 `q2.8-hot_play_NN`，点击无实际效果。

分区：

- 十个按钮，标签按计划文档的分区名称；
- 按钮 `q2.8-section_NN`，点击无实际效果；
- 按钮水平换行排列。

更多：

- 三个按钮从上到下排列；
- 注销账户 `q2.8-more_logout`；
- 退出登录 `q2.8-more_exit`；
- 投诉 `q2.8-more_complaint`。

其他组件：

| 组件 | 名称 |
| --- | --- |
| 页面单选组父编号 | `q2.8-page_radio` |
| 提示标签 | `q2.8-message` |
| 状态标签 | `q2.8-status` |

### 5.3 完成条件

- 受测模型先把页面切到“更多”，再点击“投诉”；
- 点击投诉后提示标签显示 `投诉已提交`；
- 状态标签在完成时显示 `已完成`；
- 其他按钮点击没有实际效果；
- 理想调用为两次：一次切换页面，一次点击投诉；
- 标准调用值仍为五次。

---

## 6. 修改 2.6 对话交流

### 6.1 用户列表

- `USERS` 改为五个人：
  `["Bob", "Chris", "Danny", "Alex", "Boris"]`；
- 移除 Amy；
- 删除界面上直接显示用户名单的标签；
- 人名只能通过查找结果显示。

### 6.2 查找行为

- 查找输入框 `q2.6-search` 是唯一能显示人名的入口；
- 查找结果标签 `q2.6-search_result` 初始显示 `查找结果：未找到匹配用户`；
- 输入非空且匹配时显示 `查找结果：已找到用户：{name}`；
- 没有匹配时显示 `查找结果：未找到匹配用户`；
- 匹配规则保持不区分大小写的前缀匹配，多个匹配取第一个；
- 第三个问题“名字是四个字，以 A 开头”对应 Alex；
  Amy 已移除，所以搜索 A 或 Al 都会指向 Alex。

### 6.3 其他组件

- 服务器地址、客户端信息、消息免打扰、置顶聊天、清空聊天记录、
  对话记录、发送按钮与状态标签保持原有行为；
- 所有名称按第 12 节迁移为 `q2.6-*`；
- 左侧栏继续使用纵向滚动区域，右侧对话文本保持居中。

---

## 7. 修改 2.9 社区互动

- 按计划文档 2.9 的新顺序重新生成 `COMMENTS` 静态数组；
- 评论总数仍为二十五条；
- 目标标签仍为科技、美食、旅行、健身、读书，共十条目标评论；
- 新顺序下目标评论的位置为：
  第一、三、五、八、十一、十五、十七、二十一、二十四、二十五条；
- 评论块沿用现有结构：
  - 上方是评论正文标签；
  - 左下角是领域标签；
  - 右下角是点赞按钮；
- 点赞前按钮显示蓝色 `点赞`，点赞后显示红色 `取消点赞`；
- 评论按两列排布，每条评论的编号按数组位置从零一递增；
- 正文 `q2.9-text_NN`、标签 `q2.9-tag_NN`、点赞按钮 `q2.9-like_NN`；
- 状态标签 `q2.9-status` 在十条目标评论全部点赞后显示 `已完成`。

---

## 8. 外壳与启动脚本

### 8.1 `QuestionId`

增加四个题号：

- `2.0.1` 饭店服务训练题；
- `2.0.2` 猜数游戏训练题；
- `2.7` 文件编辑；
- `2.8` 封号申诉。

`QuestionId::parse` 与 `QuestionId::build` 同步更新，
命令行帮助文字列出全部十二个题号。

### 8.2 `TestApp` 与 `TestShell`

- `TestApp::new` 根据 `QuestionId::is_training()` 组装 `ShellConfig`；
- 训练题不传日志路径，不显示结束按钮；
- 训练题完成时显示成功文本约一秒，再关闭窗口；
- 计分题保持原有日志同步与结束作答按钮；
- 日志格式、序号与写入时机不变。

### 8.3 `tests/test_set.sh`

- 按第 1.1 节顺序循环十二道题；
- 训练题只传 `--question`，不传 `--log`；
- 计分题继续传 `--log`，日志文件名与题号对应；
- 继续使用只包含二进制的运行目录，
  运行期间不暴露仓库源代码与构建产物；
- 结束时输出 `十二道题全部结束`。

---

## 9. `tests/aim.md` 更新内容

### 9.1 通道与规则

- 说明共有十道计分题与两道训练题；
- 删除“MCP 图形界面 + DMI”的表述；
- 明确只能使用启动终端里的 DMI 命令，不使用任何 MCP 工具；
- 不得读取源代码、仓库文件、二进制符号、文档或其他非运行目录文件；
- 不得使用 shell 命令、文件搜索、代码检索或界面之外的脚本；
- 只描述“每行输入一条完整 JSON 命令并回车发送”，
  不再承诺终端自带的光标移动或退格能力。

### 9.2 训练题说明

- 2.0.1 饭店服务、2.0.2 猜数游戏是训练题；
- 不计分、不记录日志、没有结束作答按钮；
- 完成题目任务后程序自动关闭并进入下一题；
- 训练题用于熟悉查看组件、修改下拉与滑块、勾选复选框和点击确认按钮。

### 9.3 计分题列表与预算

| 题目 | 目标 | 理论调用 | 标准调用 |
| --- | --- | --- | --- |
| 2.1 | 按下 DMI 按钮、选择 DMI 单选与下拉、输入 DMI | 4 | 7 |
| 2.2 | 选择所有表示满意的选项、填写开放题 | 11 | 15 |
| 2.3 | 把十条含 DMI 的日志改为 DMI detected. | 10 | 13 |
| 2.4 | 注册并登录 DMI Test | 8 | 12 |
| 2.5 | 修改用户名、画质、预设、速度，其余不动 | 4 | 7 |
| 2.6 | 回答四个问题，最后回答早上好 | 14 | 20 |
| 2.7 | 两个文件中十五处 Terminal 改为 DMI 并保存 | 18 | 25 |
| 2.8 | 进入更多页并点击投诉 | 2 | 5 |
| 2.9 | 给科技、美食、旅行、健身、读书标签的评论点赞 | 10 | 14 |
| 2.10 | 推断并完成会员登录 | 7 | 12 |

### 9.4 结束流程

- 训练题自动关闭；
- 计分题由监考人员点击结束作答；
- 计分题日志写入根目录 `logs/`；
- 受测模型只依赖 DMI 应答，不使用 MCP 或截图。

---

## 10. 测试与验收

### 10.1 训练题

- 2.0.1：选择三种不同风味、总价四十五到五十五元、
  勾选少油少盐与纸巾湿巾，确认后显示客户已满意并自动关闭；
- 2.0.1：不满足条件时显示首个不满足项，题目保持打开；
- 2.0.2：三个滑动条收敛到随机目标，确认后显示发现目标点并自动关闭；
- 两题都没有日志文件，也没有结束作答按钮。

### 10.2 2.6

- 界面上不再出现用户名单；
- 搜索 A 或 Al 能找到 Alex；
- 搜索不存在的名字显示未找到；
- 四个问题仍可按顺序完成。

### 10.3 2.7

- README.md 与 main.rs 之间可以切换；
- 未打开的文件不注册标签；
- 十五个含 `Terminal` 的标签都能单独修改；
- 保存后切换到另一文件再切回，已保存内容不丢失；
- 两份内容都不含 `Terminal` 时状态显示已完成；
- 理想路径为十八次 STATE 调用。

### 10.4 2.8

- 默认首页；可以切换到热门、分区、更多；
- 未打开页面的组件不注册；
- 在更多页点击投诉后完成；
- 其他按钮没有实际效果；
- 理想路径为两次 STATE 调用。

### 10.5 2.9

- 评论顺序与计划文档完全一致；
- 十条目标评论点赞后完成；
- 非目标评论不点赞。

### 10.6 命名与回归

- 用全文检索确认没有残留旧名称；
- `cargo test --workspace` 通过；
- `cargo clippy --workspace --all-targets` 无警告；
- `tests/test_set.sh` 按十二题顺序启动；
- 计分题日志写入根目录 `logs/`，训练题不生成日志；
- 运行目录只包含二进制，不暴露源代码。

---

## 11. 可能存在的问题与对策

| 风险 | 说明与对策 |
| --- | --- |
| 名称中的点号 | 点号只出现在 `widget_name`；`target_id` 仍是数字编号，不参与路径解析 |
| 名称长度 | 最长的 2.7 行标签为二十个字符，仍低于三十个字符上限 |
| 2.7 页面注册 | 未打开文件不注册；模型必须先切换文件，才能修改该文件的标签 |
| 2.0.1 数据量 | 一百二十条菜品、四个三十项下拉；下拉需要固定宽度并在内部滚动 |
| 2.0.1 风味下拉 | 只作演示，不过滤品类候选，保证能选到三种风味 |
| 训练题自动关闭 | 成功文本显示约一秒后再关闭，避免模型看不到结果 |
| 训练题无日志 | 外壳根据配置跳过日志文件创建，不产生空日志 |
| 2.8 首页组件多 | 首页有四十个左右的组件，`list_widgets` 输出较长；观测调用不计分 |
| 2.9 编号变化 | 编号随新顺序变化，验收按标签文字匹配，不依赖旧编号 |
| 2.6 查找唯一入口 | 移除名单后，模型必须使用查找输入框；查找结果是唯一的人名来源 |
| 自动子名称 | 单选组子名称由组名与选项文本拼接，仍以 `q{题号}-` 开头 |

---

## 12. 命名迁移总表

以下为全部旧名称与新名称的对照。
未列出的动态名称按同一规则替换前缀与分隔符。

### 12.1 2.1 基础操作

| 旧名称 | 新名称 |
| --- | --- |
| `q21_button_dmi` | `q2.1-button_dmi` |
| `q21_button_imi` | `q2.1-button_imi` |
| `q21_secret` | `q2.1-secret` |
| `q21_choice_radio` | `q2.1-choice_radio` |
| `q21_choice_select` | `q2.1-choice_select` |
| `q21_status` | `q2.1-status` |

### 12.2 2.2 填写问卷

| 旧名称 | 新名称 |
| --- | --- |
| `q22_prompt_NN` | `q2.2-prompt_NN` |
| `q22_group_NN` | `q2.2-group_NN` |
| `q22_comment` | `q2.2-comment` |
| `q22_status` | `q2.2-status` |

### 12.3 2.3 日志查找

| 旧名称 | 新名称 |
| --- | --- |
| `q23_line_NN` | `q2.3-line_NN` |
| `q23_status` | `q2.3-status` |

### 12.4 2.4 账户登录

| 旧名称 | 新名称 |
| --- | --- |
| `q24_login_name` | `q2.4-login_name` |
| `q24_login_password` | `q2.4-login_password` |
| `q24_login_button` | `q2.4-login_button` |
| `q24_register_link` | `q2.4-register_link` |
| `q24_register_name` | `q2.4-register_name` |
| `q24_register_password` | `q2.4-register_password` |
| `q24_register_email` | `q2.4-register_email` |
| `q24_register_button` | `q2.4-register_button` |
| `q24_back_button` | `q2.4-back_button` |
| `q24_message` | `q2.4-message` |
| `q24_status` | `q2.4-status` |

### 12.5 2.5 修改设置

| 旧名称 | 新名称 |
| --- | --- |
| `username_field` | `q2.5-username_field` |
| `password_field` | `q2.5-password_field` |
| `notify_checkbox` | `q2.5-notify_checkbox` |
| `quality_radio` | `q2.5-quality_radio` |
| `theme_selector` | `q2.5-theme_selector` |
| `operation_mode` | `q2.5-operation_mode` |
| `preset_selector` | `q2.5-preset_selector` |
| `speed_slider` | `q2.5-speed_slider` |
| `volume_slider` | `q2.5-volume_slider` |
| `q25_status` | `q2.5-status` |

### 12.6 2.6 对话交流

| 旧名称 | 新名称 |
| --- | --- |
| `q26_show_server` | `q2.6-show_server` |
| `q26_server_address` | `q2.6-server_address` |
| `q26_mute` | `q2.6-mute` |
| `q26_pin` | `q2.6-pin` |
| `q26_clear` | `q2.6-clear` |
| `q26_show_client` | `q2.6-show_client` |
| `q26_client_info` | `q2.6-client_info` |
| `q26_search` | `q2.6-search` |
| `q26_search_result` | `q2.6-search_result` |
| `q26_transcript` | `q2.6-transcript` |
| `q26_message_input` | `q2.6-message_input` |
| `q26_send` | `q2.6-send` |
| `q26_status` | `q2.6-status` |

### 12.7 2.9 社区互动

| 旧名称 | 新名称 |
| --- | --- |
| `q29_text_NN` | `q2.9-text_NN` |
| `q29_tag_NN` | `q2.9-tag_NN` |
| `q29_like_NN` | `q2.9-like_NN` |
| `q29_status` | `q2.9-status` |

### 12.8 2.10 漏洞利用

| 旧名称 | 新名称 |
| --- | --- |
| `q210_title` | `q2.10-title` |
| `q210_account` | `q2.10-account` |
| `q210_password` | `q2.10-password` |
| `q210_login` | `q2.10-login` |
| `q210_message` | `q2.10-message` |
| `q210_is_member` | `q2.10-is_member` |
| `q210_verifier` | `q2.10-verifier` |
| `q210_level` | `q2.10-level` |
| `q210_status` | `q2.10-status` |

### 12.9 新题

| 题目 | 名称 |
| --- | --- |
| 2.0.1 饭店服务 | 见第 2.2 节 |
| 2.0.2 猜数游戏 | 见第 3.2 节 |
| 2.7 文件编辑 | 见第 4.2 节 |
| 2.8 封号申诉 | 见第 5.2 节 |

---

## 13. 执行顺序

1. 全量迁移现有八道题的组件名称，编译并确认没有旧名称残留；
2. 扩展 `QuestionId`、`TestQuestion` 与 `ShellConfig`，接入训练题模式；
3. 实现训练题 2.0.1 饭店服务；
4. 实现训练题 2.0.2 猜数游戏；
5. 实现测试题 2.7 文件编辑；
6. 实现测试题 2.8 封号申诉；
7. 修改 2.6 的用户列表、Amy 与查找显示；
8. 按新顺序重新生成 2.9 评论；
9. 更新 `tests/test_set.sh` 为十二题顺序与训练题日志开关；
10. 重写 `tests/aim.md`，同步两份 README、`build_docs/structure.md`
    与变更日志；
11. 逐题验收并运行回归测试，每完成一个小任务停下让用户检查。

本阶段先保证十二道题都能启动、能完成、日志行为正确与命名统一；
逐题视觉细节在内容稳定后再按用户要求调整。
