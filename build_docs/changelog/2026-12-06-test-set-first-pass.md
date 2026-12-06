# 2026-12-06 测试集第一阶段：八道题一次性搭建

## 改动范围

按 `build_docs/blueprint/test_set_phase1.md` 完成第一阶段的代码实现：
八道题都能启动，并能通过 DMI 命令达到完成状态。逐题视觉优化尚未开始。

## 修改与新增的文件

- `Cargo.toml`：工作区加入 `demo/dmi_test_set`。
- `src/dmi/console.rs`：新增 `DMILogEntry` 与 `DMIConsole::log_snapshot`；
  控制台线程按顺序记录命令与应答，超时也会记录。
- `src/dmi.rs`：再导出 `DMILogEntry`。
- `demo/dmi_test_set/Cargo.toml`：依赖 eframe 0.37、本库与 serde_json。
- `demo/dmi_test_set/src/main.rs`：命令行题号解析、`TestApp`、窗口入口。
- `demo/dmi_test_set/src/shell.rs`：上边栏、结束作答按钮、日志面板与 JSONL 文件。
- `demo/dmi_test_set/src/questions.rs`：`TestQuestion` trait、`QuestionId` 与构造分派。
- `demo/dmi_test_set/src/questions/`：八个题目文件。
  - `basic.rs`：2.1 基础操作。
  - `questionnaire.rs`：2.2 填写问卷。
  - `log_search.rs`：2.3 日志查找（日志原文从计划文档复制）。
  - `account.rs`：2.4 账户登录。
  - `settings.rs`：2.5 修改设置。
  - `dialogue.rs`：2.6 对话交流。
  - `community.rs`：2.9 社区互动（25 条评论）。
  - `vulnerability.rs`：2.10 漏洞利用（三个隐形组件用 visible 覆盖值隐藏）。
- `demo/dmi_test_set/build_run.sh`：构建发布二进制并准备八个运行目录，
  每个运行目录只包含二进制与 `logs/`。
- `demo/dmi_test_set/questions/2_*.sh`：八个启动脚本；只执行运行目录中的
  预编译二进制，不执行 `cargo run`。
- `demo/dmi_test_set/aim.md`：第一版规则与题目说明。
- `build_docs/structure.md`：更新目录树、控制台说明与变更记录。

## 验收结果

- `cargo test --workspace`：54 个测试全部正常通过。
- `cargo clippy --workspace --all-targets`：没有任何警告。
- `./demo/dmi_test_set/build_run.sh`：发布版构建并准备八个运行目录成功。
- 八个 `.sh` 启动后发送 `list_widgets`：全部正常返回目标组件。
- 临时冒烟脚本逐题发送 DMI 命令：八道题全部达到 `已完成`，
  2.10 返回 `登录成功`；控制台日志与 JSONL 文件同步记录。

## 说明

- 2.2 第十题的“满意”下标在实现时修正为第 1 个选项（原写入为第 3 个）。
- 第一版以功能和 DMI 可完成性为主，颜色、间距、滚动位置、状态文案等
  统一放到第二阶段逐题优化。
- 正式测试的运行目录不含源码；源码隔离同时依赖测试框架只提供
  MCP GUI 与 DMI 两种通道。
