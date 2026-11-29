# DMI 接口错误列表

本文件列出 `call_dmi` 函数可能返回的全部错误。每条错误包含四部分：
错误代码、描述、建议、触发条件。表中英文引号内的文字是程序实际返回的
原文（`reason` 与 `suggestion` 字段的内容），括号内是中文说明。

## 错误在应答中的呈现方式

出错时，应答的 `result` 字段为 `FAILED`，其余字段随命令的 `complexity`
等级逐级增加：

- `simple`：只返回 `{"result":"FAILED"}`；
- `standard`：追加 `reason`（本表的"描述"）和 `error_code`（本表的"错误代码"）；
- `complex`：再追加 `suggestion`（本表的"建议"）。

命令字符串本身解析失败时，程序无法得知请求的详细等级，统一按 `standard` 返回。

## 错误列表

| 错误代码 | 描述 | 建议 | 触发条件 |
| --- | --- | --- | --- |
| `COMMAND_JSON_INVALID` | "Command JSON invalid."（命令 JSON 不合法） | "Send a full JSON object with request_type, interface, target_id, complexity."（发送包含全部四个字段的完整 JSON 对象） | 输入不是合法的 JSON；或者不是 JSON 对象；或者缺少 `request_type`、`interface`、`target_id`、`complexity` 四个字段中的任意一个；或者字段的类型不正确，例如 `interface` 不是字符串。 |
| `REQUEST_TYPE_INVALID` | "Request type unknown."（请求类型无法识别） | "Use ACCESS, STATE or OBSERVATION in uppercase."（使用大写的 ACCESS、STATE 或 OBSERVATION） | `request_type` 字段的值不属于 ACCESS、STATE、OBSERVATION 三者之一，包括使用了小写或混用的大小写。 |
| `COMPLEXITY_INVALID` | "Complexity value invalid."（详细等级取值不合法） | "Use simple, standard or complex in lowercase."（使用小写的 simple、standard 或 complex） | `complexity` 字段存在，但取值不属于 simple、standard、complex 三者之一。 |
| `TARGET_ID_INVALID` | "Target id invalid."（目标编号不合法） | "Use an integer or dotted id such as 0 or 1.2."（使用整数或带小数的编号，例如 0 或 1.2） | 三种情况：一，`target_id` 无法解析成编号，例如负数、包含非数字片段、小数段超过 4 层上限，或者两层以上的小数没有写成字符串形式（例如把 `"1.2.5"` 写成了非法数字 1.2.5）；二，`check_widget_status` 请求的编号在注册表中不存在；三，编号在注册表中存在，但对应组件从未被绘制过，查不到状态记录。 |
| `INTERFACE_NOT_FOUND` | "Interface not found."（找不到对应接口） | "Check available interfaces; greet is registered."（核对可用的接口名称；当前 greet 已注册） | `interface` 字段的值没有对应的实现。当前已注册的接口是 `greet` 和 `check_widget_status`，其余名称都会触发本错误。 |
| `REQUEST_TYPE_UNSUPPORTED` | "Interface mode unsupported."（该接口不支持这种请求类型） | "Call greet with request_type OBSERVATION."（用 OBSERVATION 类型调用 greet；对其他接口，把建议里的接口名替换成实际调用的名称） | 接口本身存在，但它不支持请求所用的类型。目前 `greet` 和 `check_widget_status` 都只支持 OBSERVATION，对它们发送 ACCESS 或 STATE 会触发本错误。 |
| `TARGET_ID_MISMATCH` | "Target id not accepted."（该接口不接受这个目标编号） | "System interfaces take target id 0."（系统级接口要使用 0 号） | `greet` 是系统级接口，只接受 `target_id` 为 0；传入其他编号会触发本错误。 |
| `CONSOLE_TIMEOUT` | "Console timeout."（控制台等待超时） | "Check that the app calls DMIConsole::pump each frame."（检查应用是否在每帧绘制结束时调用 DMIConsole::pump） | 仅出现在运行时控制台通道：命令已经进入待处理队列，但界面在 10 秒内没有执行 `pump` 处理它，控制台线程等待结果超时。硬编码调用不会产生本错误。 |

## 补充说明

- 计划文档 `build_docs/plan/dmi.md` 示例中出现的 `PROJECT_NAME_NOT_FOUND`
  目前不会发生：`greet` 的项目名称来自编译期常量，不存在取不到的情况。
  该错误代码的含义保留给将来真正需要动态查询的程序接口使用。
- 错误代码本身（`error_code` 字段的取值）不受详细等级影响，只要应答中
  包含失败信息，`error_code` 与 `reason` 总是同时出现；
  `suggestion` 只在 `complex` 等级出现。
