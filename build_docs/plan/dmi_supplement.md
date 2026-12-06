# DMI补充

# 摘要

本计划主要改进DMI的设计思路，以确保达成实验目的。

# 1 报错机制改进

当发生接口调用失败时，simple档返回`result`和`error_code`，standard档在此基础上额外返回`reason`，complex档进一步返回`suggestion`。

对于因格式错误或其他原因而导致的报错，只回复笼统的原因和解决方案；对于因修改值失败而导致的报错，明确在原因中写清是什么组件的什么原因导致调用失败，建议中要明确给出一个可行的解决方案。

现在，对于`visible`不为true的组件，DMI一律不允许操作并返回`ACTION_FAILED`，同时，这个报错对应的报错原因和建议应跟随具体报错原因而变化，以更好诊断问题。

移除`STATE_DENIED`，允许DMI在任何复杂度下对任何可修改参数进行操作。

# 2 复杂度机制重构

使用DMI查看组件状态时，simple只返回`DMIRecord`中记录的内容，standard在此基础上添加各个组件独有的状态，complex额外添加`enabled`和`visible`。

移除`rect`。

# 3 接口修改

## 3.1 旧接口修改

`change_widget_status`现在不支持修改`visible`和`enabled`中存在false值的组件。

`check_widget_status`见§2所述。

移除Access类型接口。

`list_widgets`适应复杂度机制，simple档仅返回组件与组件id，standard档额外返回组件类型，complex档额外返回父组件。

## 3.2 新接口添加

`switch_widget_visibility`，State接口，用于切换目标组件的`visible`参数。
只需输入接口的基本信息即可，输出同`change_widget_status`。

# 4 文档改善

完善`interface.md`的内容。

编写`README.md`和`README_zh-CN.md`。
