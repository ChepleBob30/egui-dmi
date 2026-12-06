# 移除题目内的“已完成”状态标签

## 改动内容

- 删除十道计分题中的状态标签组件：
  - `q2.1-status`、`q2.2-status`、`q2.3-status`、`q2.4-status`；
  - `q2.5-status`、`q2.6-status`、`q2.7-status`、`q2.8-status`；
  - `q2.9-status`、`q2.10-status`。
- 删除只服务于状态标签的辅助方法与常量：
  - 各题的 `status_text`；
  - 2.2 中不再使用的“满意选项下标”；
  - 2.3 与 2.9 中不再使用的目标计数方法；
  - 2.9 中不再使用的目标标签列表。
- 训练题的成功提示（“客户已满意”“发现目标点”）保留。
- 各题的业务消息标签保留，例如登录提示、保存提示与投诉提示。

## 改动原因

状态标签会把完成情况直接显示在界面上，减少了受测模型通过
DMI 查询和判断状态的空间。移除后，完成条件只由题目要求与
界面上的业务反馈决定。

## 影响范围

- `demo/dmi_test_set/src/questions` 下的各题目文件；
- `tests/aim.md` 中关于完成条件的描述；
- `build_docs/blueprint/test_set_phase2.md` 中关于状态标签的设计段落。

## 验证

- 全文检索确认题目源码中不再出现“已完成”；
- `cargo test --workspace`：全部通过；
- `cargo clippy --workspace --all-targets`：无警告。
