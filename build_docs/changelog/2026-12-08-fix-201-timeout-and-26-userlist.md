# 修复 2.0.1 启动超时与 2.6 用户名单

## 改动内容

- MCP 启动与超时：
  - `tests/test_set.sh` 在构建和运行目录准备完成后写入
    `logs/test_set_ready` 就绪标记；
  - `terminal_start` 等待该标记后再返回；
  - `dmi_command` 默认超时从 15 秒提高到 60 秒。
- 2.6 对话交流：
  - 删除搜索框旁直接列出全部人名的文本标签；
  - 用户列表移除 Amy，搜索 A 返回 Alex。

## 验证

- `terminal_start` 约 2 秒后返回，随后 `list_widgets` 立即成功；
- 2.6 搜索 A 的结果为“已找到用户：Alex”；
- 题目中不再显示全部人名。
