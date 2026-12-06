# egui-dmi

`egui-dmi` 是一个实验性的 Rust 项目：让大语言模型通过 JSON 命令观察和操作
[egui](https://github.com/emilk/egui) 界面。这套 JSON 接口叫做 DMI
（声明式模型接口，Declarative Model Interface）。

模型不需要截图，也不需要模拟鼠标；它发送一条简短的 JSON 命令，
库会返回组件当前状态、应用状态修改，或者切换可见性。
程序启动后还会打开一个运行时控制台，人和模型都可以在终端里逐行输入 JSON 命令。

## 项目结构

```text
src/ui/            设计参数、七种封装组件、组件编号注册表
src/dmi/           命令解析、接口实现、State 请求、状态记录、
                   运行时控制台、状态覆盖表
demo/dmi_gallery/  完整组件画廊，含编号面板与调用测试台
demo/dmi_matrix/   纯组件陈列，外加自动参数驱动脚本
demo/dmi_gate/     隐藏、禁用与收起菜单的门禁示例
build_docs/        接口说明、计划、蓝图、变更日志
docs/              编号系统与设计系统说明
```

## 快速开始

```sh
cargo test --workspace
cargo run -p dmi-gallery
cargo run -p dmi-matrix
cargo run -p dmi-gate
```

依次运行十二题测试集（两道训练题加十道计分题；日志写入 `logs/`，
启动时询问模型名）：

```sh
./tests/test_set.sh
```

示例程序会同时打开图形窗口与运行时控制台。在启动程序的终端里每行输入一条
JSON 命令；每条应答打印成一行 JSON，终端没有提示符。
测试集会把每一次调用写入根目录 `logs/` 下的 JSONL 日志。
全部题目结束后，在 `score/` 目录生成 `<模型名>_score.md` 成绩单。

```json
{"request_type":"OBSERVATION","interface":"list_widgets","target_id":0,"complexity":"standard"}
{"request_type":"OBSERVATION","interface":"check_widget_status","target_id":1,"complexity":"complex"}
{"request_type":"STATE","interface":"change_widget_status","target_id":1,"complexity":"standard","widget_text":"新文本"}
{"request_type":"STATE","interface":"switch_widget_visibility","target_id":1,"complexity":"simple"}
```

## 接口摘要

- 请求类型：`STATE` 与 `OBSERVATION`，大写。
- `greet`：系统 0 号上的自检问候。
- `list_widgets`：按三个详细等级列出组件；simple 给编号与名称，standard 加类型，complex 加上级编号。
- `check_widget_status`：按三个详细等级读取组件状态。
- `change_widget_status`：修改组件状态；它要等组件在下一次绘制时消费请求，
  因此必须通过运行时控制台发送。
- `switch_widget_visibility`：切换目标自身的可见参数；它当帧完成，
  也可以直接用同步入口 `call_dmi` 调用。

失败应答随详细等级增加字段：

| 详细等级 | 字段 |
| --- | --- |
| `simple` | `result`、`error_code` |
| `standard` | 再加 `reason` |
| `complex` | 再加 `suggestion` |

隐藏或禁用的组件会拒绝 `change_widget_status`，返回 `ACTION_FAILED`。
`switch_widget_visibility` 可以恢复可见性；可用性没有对应的 DMI 接口，
只能由应用重新启用组件。

完整说明见 [build_docs/interface.md](build_docs/interface.md)。

## 测试

```sh
cargo test --workspace
python3 demo/dmi_matrix/drive.py
```

矩阵驱动脚本会启动 `target/debug/dmi-matrix`，枚举全部组件，
对每个参数在三个详细等级下执行查询、修改与复查。
当前矩阵覆盖 24 个目标、17 个参数与 3 个详细等级。

## 文档

- [build_docs/interface.md](build_docs/interface.md)：接口、错误码、
  命令与应答示例。
- [docs/id-system.md](docs/id-system.md)：组件编号分配与复用机制。
- [docs/design-system.md](docs/design-system.md)：设计参数、组件与 DMI 入口。
- [build_docs/structure.md](build_docs/structure.md)：项目结构与文件职责。
- [build_docs/plan](build_docs/plan) 与
  [build_docs/blueprint](build_docs/blueprint)：任务计划与已批准的蓝图。
