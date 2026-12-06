# 2026-12-06 测试集启动结构收拢

## 改动范围

`tests/test_set.sh` 已经可以独立完成构建、准备运行目录和逐题启动，
因此移除 `demo/dmi_test_set` 下不再使用的每题目启动脚本与构建脚本。

## 修改与删除的文件

- `tests/test_set.sh`：改为唯一启动入口。
  - 直接执行 `cargo build --release -p dmi-test-set`，构建输出写入 `logs/build.log`；
  - 准备只包含 `dmi-test-set` 二进制的 `target/dmi_test_set/run/`；
  - 按 2.1、2.2、2.3、2.4、2.5、2.6、2.9、2.10 的顺序逐题启动；
  - 每题退出后自动启动下一题；
  - 日志写入根目录 `logs/<题号>.jsonl`；
  - 进度提示写到标准错误，标准输出只保留 DMI JSON。
- 删除 `demo/dmi_test_set/build_run.sh`。
- 删除 `demo/dmi_test_set/questions/` 与其中八个 `.sh`。
- `tests/aim.md`：受测模型规则与八题说明，保留在 `tests/` 下。
- `build_docs/plan/test_set.md`：测试任务说明改为引用 `tests/aim.md`。
- `build_docs/blueprint/test_set_phase1.md`：文件结构、源码隔离与执行顺序
  改为单一 `test_set.sh` 入口。
- `build_docs/structure.md`：目录树删除 `build_run.sh` 与 `questions/`，
  把 `aim.md` 放入 `tests/`。

## 验证结果

- `sh -n tests/test_set.sh`：语法通过。
- 运行目录只包含 `dmi-test-set` 二进制。
- 单题启动脚本此前已验证 DMI 应答与根目录日志；
  总脚本使用同一二进制、同一工作目录与同一日志路径。
- `cargo test --workspace` 与 `cargo clippy --workspace --all-targets` 通过。

## 回退方式

恢复删除的 `demo/dmi_test_set/build_run.sh` 与 `questions/` 目录，
并把 `tests/test_set.sh` 改回逐题调用这些脚本即可。
