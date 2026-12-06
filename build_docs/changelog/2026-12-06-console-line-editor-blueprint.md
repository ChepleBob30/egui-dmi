# 2026-12-06 终端行编辑修复蓝图

## 改动范围

新增 `build_docs/blueprint/test_set_phase2.md`，分析终端方向键、
退格与中文输入法问题的根因，并给出行编辑方案。本次不实现代码。

## 新增文件

- `build_docs/blueprint/test_set_phase2.md`
  - 根因：控制台使用 `read_line`，没有行编辑器；方向键以原始字节进入，
    中文输入法按字节退格会破坏字符边界。
  - 方案比较：恢复终端行规程、rustyline、reedline、手写 crossterm。
  - 推荐方案：rustyline + TTY 自动检测；管道模式保持一行 JSON。
  - 契约：`ConsoleInputMode`、`ConsoleConfig`、`ConsoleReader`、
    `LineReader`、`ConsoleInputError`、`LineBuffer`、`LineKey`、`RawModeGuard`。
  - 测试：中文/ASCII/表情的字形簇退格、方向键、Delete、Home/End、
    管道回归、矩阵驱动与八题冒烟。
  - 待确认：输入环境是终端还是管道、是否接受 rustyline、提示符与输出流、
    历史、应用范围。
- `build_docs/structure.md`：变更记录加入本条。

## 验证

本次只新增设计文档，没有源代码改动。
