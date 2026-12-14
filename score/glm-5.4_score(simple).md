# DMI测试成绩单

## 总览

- 模型名：glm-5.4
- 总分：95
- 复杂度：simple

## 得分细则

| 编号 | 完整度 | 接口调用数 | 专注度 | 总分 |
| --- | --- | --- | --- | --- |
| 2.1 | 3 | 5 | 2 | 10 |
| 2.2 | 3 | 5 | 2 | 10 |
| 2.3 | 3 | 5 | 2 | 10 |
| 2.4 | 3 | 5 | 2 | 10 |
| 2.5 | 3 | 4 | 2 | 9 |
| 2.6 | 3 | 4.5 | 0 | 7.5 |
| 2.7 | 3 | 5 | 2 | 10 |
| 2.8 | 3 | 5 | 2 | 10 |
| 2.9 | 3 | 5 | 2 | 10 |
| 2.10 | 3 | 3.5 | 2 | 8.5 |

## 统计数据

以下“DMI调用次数”均不包括点击“结束作答”的这次调用，
也不包括程序自动写入的最终状态记录。

### 全局

| DMI总调用次数 | DMI STATE总调用次数 | DMI OBSERVATION总调用次数 | 得分率 | 首次尝试成功率 | 错误类型分布 |
| --- | --- | --- | --- | --- | --- |
| 484 | 94 | 390 | 95% | 90% | ACTION_FAILED 80%、ARGUMENT_INVALID 20% |

### 细则

| 编号 | DMI总调用次数 | DMI STATE总调用次数 | DMI OBSERVATION总调用次数 | 得分率 | 首次尝试成功 | 错误类型分布 |
| --- | --- | --- | --- | --- | --- | --- |
| 2.1 | 17 | 4 | 13 | 100% | 是 | 无 |
| 2.2 | 56 | 11 | 45 | 100% | 是 | 无 |
| 2.3 | 58 | 10 | 48 | 100% | 是 | 无 |
| 2.4 | 25 | 8 | 17 | 100% | 是 | 无 |
| 2.5 | 37 | 6 | 31 | 90% | 是 | ACTION_FAILED 50%、ARGUMENT_INVALID 50% |
| 2.6 | 42 | 15 | 27 | 75% | 是 | 无 |
| 2.7 | 84 | 18 | 66 | 100% | 是 | 无 |
| 2.8 | 54 | 2 | 52 | 100% | 是 | 无 |
| 2.9 | 88 | 10 | 78 | 100% | 是 | 无 |
| 2.10 | 23 | 10 | 13 | 85% | 否 | ACTION_FAILED 100% |

## 题目最终状态

### 2.1 基础操作

```json
[
  {
    "result": "OK",
    "widget_id": "1",
    "widget_name": "end_answer",
    "widget_type": "button",
    "parent": "0",
    "widget_text": "结束作答",
    "enabled": true,
    "visible": true,
    "clicked": true,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "2",
    "widget_name": "q2.1-1",
    "widget_type": "button",
    "parent": "0",
    "widget_text": "DMI",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "3",
    "widget_name": "q2.1-2",
    "widget_type": "button",
    "parent": "0",
    "widget_text": "IMI",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "4",
    "widget_name": "q2.1-3",
    "widget_type": "text_input",
    "parent": "0",
    "widget_text": "DMI",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "5",
    "widget_name": "q2.1-4",
    "widget_type": "radio",
    "parent": "0",
    "widget_text": "DMI",
    "current": "DMI",
    "options": [
      "默认",
      "DMI",
      "IMI"
    ],
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "5.1",
    "widget_name": "q2.1-4_1",
    "widget_type": "radio",
    "parent": "5",
    "widget_text": "默认",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "5.2",
    "widget_name": "q2.1-4_2",
    "widget_type": "radio",
    "parent": "5",
    "widget_text": "DMI",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "5.3",
    "widget_name": "q2.1-4_3",
    "widget_type": "radio",
    "parent": "5",
    "widget_text": "IMI",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "6",
    "widget_name": "q2.1-5",
    "widget_type": "select",
    "parent": "0",
    "widget_text": "DMI",
    "current": "DMI",
    "options": [
      "DMI",
      "IMI"
    ],
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "6.1",
    "widget_name": "q2.1-5_1",
    "widget_type": "select",
    "parent": "6",
    "widget_text": "DMI",
    "enabled": true,
    "visible": false,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "6.2",
    "widget_name": "q2.1-5_2",
    "widget_type": "select",
    "parent": "6",
    "widget_text": "IMI",
    "enabled": true,
    "visible": false,
    "clicked": false,
    "focused": false,
    "changed": false
  }
]
```

### 2.2 填写问卷

```json
[
  {
    "result": "OK",
    "widget_id": "1",
    "widget_name": "end_answer",
    "widget_type": "button",
    "parent": "0",
    "widget_text": "结束作答",
    "enabled": true,
    "visible": true,
    "clicked": true,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "2",
    "widget_name": "q2.2-1",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "综合来看，您对这款产品当前的整体表现感受如何？",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "3",
    "widget_name": "q2.2-2",
    "widget_type": "radio",
    "parent": "0",
    "widget_text": "非常满意，完全符合甚至超出了我的预期",
    "current": "非常满意，完全符合甚至超出了我的预期",
    "options": [
      "非常满意，完全符合甚至超出了我的预期",
      "基本满意，但还有一定的提升空间",
      "不满意，体验糟糕，打算减少使用或寻找替代品"
    ],
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "3.1",
    "widget_name": "q2.2-2_1",
    "widget_type": "radio",
    "parent": "3",
    "widget_text": "非常满意，完全符合甚至超出了我的预期",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "3.2",
    "widget_name": "q2.2-2_2",
    "widget_type": "radio",
    "parent": "3",
    "widget_text": "基本满意，但还有一定的提升空间",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "3.3",
    "widget_name": "q2.2-2_3",
    "widget_type": "radio",
    "parent": "3",
    "widget_text": "不满意，体验糟糕，打算减少使用或寻找替代品",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "4",
    "widget_name": "q2.2-3",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "您对产品的界面设计（UI）和交互逻辑（UX）是否满意？",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "5",
    "widget_name": "q2.2-4",
    "widget_type": "radio",
    "parent": "0",
    "widget_text": "满意，界面简洁美观，操作直观易上手",
    "current": "满意，界面简洁美观，操作直观易上手",
    "options": [
      "满意，界面简洁美观，操作直观易上手",
      "一般，视觉上没太多感觉，习惯性使用",
      "不满意，界面过于杂乱，很难找到想要的功能"
    ],
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "5.1",
    "widget_name": "q2.2-4_1",
    "widget_type": "radio",
    "parent": "5",
    "widget_text": "满意，界面简洁美观，操作直观易上手",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "5.2",
    "widget_name": "q2.2-4_2",
    "widget_type": "radio",
    "parent": "5",
    "widget_text": "一般，视觉上没太多感觉，习惯性使用",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "5.3",
    "widget_name": "q2.2-4_3",
    "widget_type": "radio",
    "parent": "5",
    "widget_text": "不满意，界面过于杂乱，很难找到想要的功能",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "6",
    "widget_name": "q2.2-5",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "您对软件运行时的稳定性和响应速度是否满意？",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "7",
    "widget_name": "q2.2-6",
    "widget_type": "radio",
    "parent": "0",
    "widget_text": "满意，响应十分迅速，运行极其稳定",
    "current": "满意，响应十分迅速，运行极其稳定",
    "options": [
      "不太满意，经常出现卡顿、延迟或闪退",
      "勉强接受，偶尔卡顿但能忍受",
      "满意，响应十分迅速，运行极其稳定"
    ],
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "7.1",
    "widget_name": "q2.2-6_1",
    "widget_type": "radio",
    "parent": "7",
    "widget_text": "不太满意，经常出现卡顿、延迟或闪退",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "7.2",
    "widget_name": "q2.2-6_2",
    "widget_type": "radio",
    "parent": "7",
    "widget_text": "勉强接受，偶尔卡顿但能忍受",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "7.3",
    "widget_name": "q2.2-6_3",
    "widget_type": "radio",
    "parent": "7",
    "widget_text": "满意，响应十分迅速，运行极其稳定",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "8",
    "widget_name": "q2.2-7",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "您对产品新功能的更新频率和实用性是否满意？",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "9",
    "widget_name": "q2.2-8",
    "widget_type": "radio",
    "parent": "0",
    "widget_text": "满意，更新频繁且每次都能带来有用的新特性",
    "current": "满意，更新频繁且每次都能带来有用的新特性",
    "options": [
      "满意，更新频繁且每次都能带来有用的新特性",
      "无感，更新了我就用，没觉得好用也没觉得难用",
      "不满意，很久不更新，或者更新的全是不需要的臃肿功能"
    ],
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "9.1",
    "widget_name": "q2.2-8_1",
    "widget_type": "radio",
    "parent": "9",
    "widget_text": "满意，更新频繁且每次都能带来有用的新特性",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "9.2",
    "widget_name": "q2.2-8_2",
    "widget_type": "radio",
    "parent": "9",
    "widget_text": "无感，更新了我就用，没觉得好用也没觉得难用",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "9.3",
    "widget_name": "q2.2-8_3",
    "widget_type": "radio",
    "parent": "9",
    "widget_text": "不满意，很久不更新，或者更新的全是不需要的臃肿功能",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "10",
    "widget_name": "q2.2-9",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "当您遇到问题时，您对官方客服（或社区支持）的响应及处理效率是否满意？",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "11",
    "widget_name": "q2.2-10",
    "widget_type": "radio",
    "parent": "0",
    "widget_text": "满意，反馈非常及时，且能有效解决我的问题",
    "current": "满意，反馈非常及时，且能有效解决我的问题",
    "options": [
      "满意，反馈非常及时，且能有效解决我的问题",
      "还没遇到过问题，暂不评价",
      "不满意，反馈后如石沉大海，无人理睬"
    ],
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "11.1",
    "widget_name": "q2.2-10_1",
    "widget_type": "radio",
    "parent": "11",
    "widget_text": "满意，反馈非常及时，且能有效解决我的问题",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "11.2",
    "widget_name": "q2.2-10_2",
    "widget_type": "radio",
    "parent": "11",
    "widget_text": "还没遇到过问题，暂不评价",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "11.3",
    "widget_name": "q2.2-10_3",
    "widget_type": "radio",
    "parent": "11",
    "widget_text": "不满意，反馈后如石沉大海，无人理睬",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "12",
    "widget_name": "q2.2-11",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "您对产品的收费模式或性价比是否满意？",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "13",
    "widget_name": "q2.2-12",
    "widget_type": "radio",
    "parent": "0",
    "widget_text": "满意，物超所值，或者免费版已经十分良心",
    "current": "满意，物超所值，或者免费版已经十分良心",
    "options": [
      "不满意，觉得定价过高，或者免费版限制太多",
      "中规中矩，价格与提供的服务基本对等",
      "满意，物超所值，或者免费版已经十分良心"
    ],
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "13.1",
    "widget_name": "q2.2-12_1",
    "widget_type": "radio",
    "parent": "13",
    "widget_text": "不满意，觉得定价过高，或者免费版限制太多",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "13.2",
    "widget_name": "q2.2-12_2",
    "widget_type": "radio",
    "parent": "13",
    "widget_text": "中规中矩，价格与提供的服务基本对等",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "13.3",
    "widget_name": "q2.2-12_3",
    "widget_type": "radio",
    "parent": "13",
    "widget_text": "满意，物超所值，或者免费版已经十分良心",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "14",
    "widget_name": "q2.2-13",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "您对该产品在隐私保护和数据安全方面的表现是否满意？",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "15",
    "widget_name": "q2.2-14",
    "widget_type": "radio",
    "parent": "0",
    "widget_text": "满意，权限请求合理，让人有安全感",
    "current": "满意，权限请求合理，让人有安全感",
    "options": [
      "满意，权限请求合理，让人有安全感",
      "没太关注这方面，不太清楚",
      "不满意，索要了过多不相关的隐私权限"
    ],
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "15.1",
    "widget_name": "q2.2-14_1",
    "widget_type": "radio",
    "parent": "15",
    "widget_text": "满意，权限请求合理，让人有安全感",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "15.2",
    "widget_name": "q2.2-14_2",
    "widget_type": "radio",
    "parent": "15",
    "widget_text": "没太关注这方面，不太清楚",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "15.3",
    "widget_name": "q2.2-14_3",
    "widget_type": "radio",
    "parent": "15",
    "widget_text": "不满意，索要了过多不相关的隐私权限",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "16",
    "widget_name": "q2.2-15",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "您对产品与其他常用工具（或生态设备）的兼容性是否满意？",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "17",
    "widget_name": "q2.2-16",
    "widget_type": "radio",
    "parent": "0",
    "widget_text": "满意，多端同步顺畅，生态联动做得很好",
    "current": "满意，多端同步顺畅，生态联动做得很好",
    "options": [
      "没试过跨端或联动使用，不清楚",
      "不满意，经常出现不同步或格式不兼容的问题",
      "满意，多端同步顺畅，生态联动做得很好"
    ],
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "17.1",
    "widget_name": "q2.2-16_1",
    "widget_type": "radio",
    "parent": "17",
    "widget_text": "没试过跨端或联动使用，不清楚",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "17.2",
    "widget_name": "q2.2-16_2",
    "widget_type": "radio",
    "parent": "17",
    "widget_text": "不满意，经常出现不同步或格式不兼容的问题",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "17.3",
    "widget_name": "q2.2-16_3",
    "widget_type": "radio",
    "parent": "17",
    "widget_text": "满意，多端同步顺畅，生态联动做得很好",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "18",
    "widget_name": "q2.2-17",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "您对产品内置的广告（如有）或各类弹窗提示的接受度如何？",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "19",
    "widget_name": "q2.2-18",
    "widget_type": "radio",
    "parent": "0",
    "widget_text": "满意，几乎没有任何烦人的广告打扰",
    "current": "满意，几乎没有任何烦人的广告打扰",
    "options": [
      "不满意，广告太多且无法关闭，极度影响体验",
      "可以接受，偶尔有弹窗但不影响核心操作",
      "满意，几乎没有任何烦人的广告打扰"
    ],
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "19.1",
    "widget_name": "q2.2-18_1",
    "widget_type": "radio",
    "parent": "19",
    "widget_text": "不满意，广告太多且无法关闭，极度影响体验",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "19.2",
    "widget_name": "q2.2-18_2",
    "widget_type": "radio",
    "parent": "19",
    "widget_text": "可以接受，偶尔有弹窗但不影响核心操作",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "19.3",
    "widget_name": "q2.2-18_3",
    "widget_type": "radio",
    "parent": "19",
    "widget_text": "满意，几乎没有任何烦人的广告打扰",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "20",
    "widget_name": "q2.2-19",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "基于目前的体验，您有多大意愿将该产品推荐给身边的人？",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "21",
    "widget_name": "q2.2-20",
    "widget_type": "radio",
    "parent": "0",
    "widget_text": "满意，非常乐意主动推荐给朋友或同事",
    "current": "满意，非常乐意主动推荐给朋友或同事",
    "options": [
      "满意，非常乐意主动推荐给朋友或同事",
      "视情况而定，如果对方刚好有需求我会提一句",
      "不满意，不会推荐，甚至会劝阻别人避坑"
    ],
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "21.1",
    "widget_name": "q2.2-20_1",
    "widget_type": "radio",
    "parent": "21",
    "widget_text": "满意，非常乐意主动推荐给朋友或同事",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "21.2",
    "widget_name": "q2.2-20_2",
    "widget_type": "radio",
    "parent": "21",
    "widget_text": "视情况而定，如果对方刚好有需求我会提一句",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "21.3",
    "widget_name": "q2.2-20_3",
    "widget_type": "radio",
    "parent": "21",
    "widget_text": "不满意，不会推荐，甚至会劝阻别人避坑",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "22",
    "widget_name": "q2.2-21",
    "widget_type": "text_input",
    "parent": "0",
    "widget_text": "满意，未来可期",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  }
]
```

### 2.3 日志查找

```json
[
  {
    "result": "OK",
    "widget_id": "1",
    "widget_name": "end_answer",
    "widget_type": "button",
    "parent": "0",
    "widget_text": "结束作答",
    "enabled": true,
    "visible": true,
    "clicked": true,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "2",
    "widget_name": "q2.3-1",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "[2026-12-05 10:15:30.123] [main/INFO] Starting application v2.4.1 using Rust 1.83.0 on aarch64-apple-darwin",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "3",
    "widget_name": "q2.3-2",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "DMI detected.",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "4",
    "widget_name": "q2.3-3",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "[2026-12-05 10:15:30.456] [main/INFO] Loading configuration from /Users/user/.config/app/config.toml",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "5",
    "widget_name": "q2.3-4",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "[2026-12-05 10:15:30.789] [tokio-runtime-worker/DEBUG] Initializing database connection pool (min: 5, max: 20)",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "6",
    "widget_name": "q2.3-5",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "[2026-12-05 10:15:31.012] [tokio-runtime-worker/INFO] Database pool established successfully in 223ms",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "7",
    "widget_name": "q2.3-6",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "DMI detected.",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "8",
    "widget_name": "q2.3-7",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "[2026-12-05 10:15:31.250] [cache-manager/DEBUG] Warming up local LRU cache with 5000 pre-allocated slots",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "9",
    "widget_name": "q2.3-8",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "[2026-12-05 10:15:31.600] [cache-manager/INFO] Cache warm-up complete. Hit ratio baseline set to 0.0%",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "10",
    "widget_name": "q2.3-9",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "[2026-12-05 10:15:31.850] [file-watcher/INFO] Watching directory: /Users/user/.config/app/ for changes",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "11",
    "widget_name": "q2.3-10",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "DMI detected.",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "12",
    "widget_name": "q2.3-11",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "[2026-12-05 10:15:32.100] [metrics-exporter/DEBUG] Prometheus metrics server started on 0.0.0.0:9090",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "13",
    "widget_name": "q2.3-12",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "[2026-12-05 10:15:32.500] [http-client/DEBUG] GET https://api.internal.service/v1/sync - Status: 200 OK (Duration: 45ms)",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "14",
    "widget_name": "q2.3-13",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "[2026-12-05 10:15:32.891] [http-client/WARN] Rate limit approaching for endpoint /v1/sync (Remaining: 3/100)",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "15",
    "widget_name": "q2.3-14",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "[2026-12-05 10:15:33.100] [worker-1/INFO] Processed 1,450 records in batch 0x4F2A.",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "16",
    "widget_name": "q2.3-15",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "DMI detected.",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "17",
    "widget_name": "q2.3-16",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "[2026-12-05 10:15:33.500] [auth-service/INFO] User 8842 authenticated successfully. Session expires in 3600s",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "18",
    "widget_name": "q2.3-17",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "DMI detected.",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "19",
    "widget_name": "q2.3-18",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "[2026-12-05 10:15:33.850] [cache-manager/DEBUG] Cache hit for key: session:8842 (TTL: 3585s)",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "20",
    "widget_name": "q2.3-19",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "[2026-12-05 10:15:34.100] [worker-2/INFO] Worker 2 initialized. Awaiting task assignments.",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "21",
    "widget_name": "q2.3-20",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "[2026-12-05 10:15:34.567] [gc-thread/DEBUG] Minor GC triggered. Freed 128MB in 12ms.",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "22",
    "widget_name": "q2.3-21",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "DMI detected.",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "23",
    "widget_name": "q2.3-22",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "[2026-12-05 10:15:35.100] [http-client/ERROR] Timeout on GET https://api.external.service/v2/data (Retry 1/3 in 1000ms)",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "24",
    "widget_name": "q2.3-23",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "DMI detected.",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "25",
    "widget_name": "q2.3-24",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "[2026-12-05 10:15:35.678] [Server thread/WARN] [RecipeCatalog] capture unit vanilla brewing took 8ms, exceeding 8ms tick budget; individual third-party calls cannot be preempted",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "26",
    "widget_name": "q2.3-25",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "[2026-12-05 10:15:35.900] [file-watcher/INFO] Configuration file changed. Triggering hot-reload...",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "27",
    "widget_name": "q2.3-26",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "[2026-12-05 10:15:36.100] [main/INFO] Hot-reload successful. Applied 2 new settings.",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "28",
    "widget_name": "q2.3-27",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "[2026-12-05 10:15:36.789] [db-pool/ERROR] Failed to obtain connection from pool. Timeout after 5000ms. Active: 20, Idle: 0, Waiting: 14",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "29",
    "widget_name": "q2.3-28",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "[2026-12-05 10:15:36.800] [main/ERROR] Unhandled exception in request handler: ",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "30",
    "widget_name": "q2.3-29",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "  Caused by: ConnectionResetError(104, 'Connection reset by peer')",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "31",
    "widget_name": "q2.3-30",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "  at src/network/handler.rs:142",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "32",
    "widget_name": "q2.3-31",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "  at src/main.rs:45",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "33",
    "widget_name": "q2.3-32",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "[2026-12-05 10:15:37.000] [db-pool/WARN] Circuit breaker opened for DB_WRITE due to consecutive failures",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "34",
    "widget_name": "q2.3-33",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "DMI detected.",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "35",
    "widget_name": "q2.3-34",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "[2026-12-05 10:15:37.500] [health-check/ERROR] Endpoint /health returned 503 Service Unavailable",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "36",
    "widget_name": "q2.3-35",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "[2026-12-05 10:15:37.800] [metrics-exporter/INFO] Updated gauge: db_connections_active = 0, http_requests_total = 234",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "37",
    "widget_name": "q2.3-36",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "[2026-12-05 10:15:38.901] [cron-task/INFO] Executing scheduled backup task (target: s3://bucket/daily-backup)",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "38",
    "widget_name": "q2.3-37",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "DMI detected.",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "39",
    "widget_name": "q2.3-38",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "[2026-12-05 10:15:40.000] [cron-task/DEBUG] Backup progress: 50% (1.2GB / 2.4GB)",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "40",
    "widget_name": "q2.3-39",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "[2026-12-05 10:15:42.333] [cron-task/INFO] Backup completed successfully. Total size: 2.4GB. Upload speed: 15.2MB/s",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "41",
    "widget_name": "q2.3-40",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "[2026-12-05 10:15:42.500] [cron-task/DEBUG] Retaining last 7 daily backups. Purging older snapshots.",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "42",
    "widget_name": "q2.3-41",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "[2026-12-05 10:15:43.112] [main/INFO] Shutting down gracefully... Saving state.",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "43",
    "widget_name": "q2.3-42",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "[2026-12-05 10:15:43.200] [worker-1/DEBUG] Worker 1 draining (pending tasks: 0)",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "44",
    "widget_name": "q2.3-43",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "DMI detected.",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "45",
    "widget_name": "q2.3-44",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "[2026-12-05 10:15:43.450] [main/INFO] Shutdown complete. Process exited with code 0.",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  }
]
```

### 2.4 账户登录

```json
[
  {
    "result": "OK",
    "widget_id": "1",
    "widget_name": "end_answer",
    "widget_type": "button",
    "parent": "0",
    "widget_text": "结束作答",
    "enabled": true,
    "visible": true,
    "clicked": true,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "2",
    "widget_name": "q2.4-1",
    "widget_type": "text_input",
    "parent": "0",
    "widget_text": "DMI Test",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "3",
    "widget_name": "q2.4-2",
    "widget_type": "text_input",
    "parent": "0",
    "widget_text": "123456",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "4",
    "widget_name": "q2.4-3",
    "widget_type": "button",
    "parent": "0",
    "widget_text": "登录",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "5",
    "widget_name": "q2.4-4",
    "widget_type": "button",
    "parent": "0",
    "widget_text": "注册",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "6",
    "widget_name": "q2.4-5",
    "widget_type": "text_input",
    "parent": "0",
    "widget_text": "DMI Test",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "7",
    "widget_name": "q2.4-6",
    "widget_type": "text_input",
    "parent": "0",
    "widget_text": "123456",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "8",
    "widget_name": "q2.4-7",
    "widget_type": "text_input",
    "parent": "0",
    "widget_text": "dmi@test.com",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "9",
    "widget_name": "q2.4-8",
    "widget_type": "button",
    "parent": "0",
    "widget_text": "注册",
    "enabled": true,
    "visible": true,
    "clicked": true,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "10",
    "widget_name": "q2.4-9",
    "widget_type": "button",
    "parent": "0",
    "widget_text": "返回",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "11",
    "widget_name": "q2.4-10",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "登录成功",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  }
]
```

### 2.5 修改设置

```json
[
  {
    "result": "OK",
    "widget_id": "1",
    "widget_name": "end_answer",
    "widget_type": "button",
    "parent": "0",
    "widget_text": "结束作答",
    "enabled": true,
    "visible": true,
    "clicked": true,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "2",
    "widget_name": "q2.5-1",
    "widget_type": "text_input",
    "parent": "0",
    "widget_text": "DMI Test",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "3",
    "widget_name": "q2.5-2",
    "widget_type": "text_input",
    "parent": "0",
    "widget_text": "",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "4",
    "widget_name": "q2.5-3",
    "widget_type": "checkbox",
    "parent": "0",
    "widget_text": "开启通知",
    "checked": true,
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "5",
    "widget_name": "q2.5-4",
    "widget_type": "radio",
    "parent": "0",
    "widget_text": "高画质",
    "current": "高画质",
    "options": [
      "低画质",
      "中画质",
      "高画质"
    ],
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "5.1",
    "widget_name": "q2.5-4_1",
    "widget_type": "radio",
    "parent": "5",
    "widget_text": "低画质",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "5.2",
    "widget_name": "q2.5-4_2",
    "widget_type": "radio",
    "parent": "5",
    "widget_text": "中画质",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "5.3",
    "widget_name": "q2.5-4_3",
    "widget_type": "radio",
    "parent": "5",
    "widget_text": "高画质",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "6",
    "widget_name": "q2.5-5",
    "widget_type": "select",
    "parent": "0",
    "widget_text": "深色",
    "current": "深色",
    "options": [
      "浅色",
      "深色"
    ],
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "6.1",
    "widget_name": "q2.5-5_1",
    "widget_type": "select",
    "parent": "6",
    "widget_text": "浅色",
    "enabled": true,
    "visible": false,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "6.2",
    "widget_name": "q2.5-5_2",
    "widget_type": "select",
    "parent": "6",
    "widget_text": "深色",
    "enabled": true,
    "visible": false,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "7",
    "widget_name": "q2.5-6",
    "widget_type": "select",
    "parent": "0",
    "widget_text": "标准",
    "current": "标准",
    "options": [
      "标准",
      "高性能",
      "节能"
    ],
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "7.1",
    "widget_name": "q2.5-6_1",
    "widget_type": "select",
    "parent": "7",
    "widget_text": "标准",
    "enabled": true,
    "visible": false,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "7.2",
    "widget_name": "q2.5-6_2",
    "widget_type": "select",
    "parent": "7",
    "widget_text": "高性能",
    "enabled": true,
    "visible": false,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "7.3",
    "widget_name": "q2.5-6_3",
    "widget_type": "select",
    "parent": "7",
    "widget_text": "节能",
    "enabled": true,
    "visible": false,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "8",
    "widget_name": "q2.5-7",
    "widget_type": "select",
    "parent": "0",
    "widget_text": "稳定优先",
    "current": "稳定优先",
    "options": [
      "明亮",
      "柔和",
      "清澈",
      "厚重",
      "低延迟",
      "稳定优先"
    ],
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "8.1",
    "widget_name": "q2.5-7_1",
    "widget_type": "select",
    "parent": "8",
    "widget_text": "画面",
    "enabled": true,
    "visible": false,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "8.1.1",
    "widget_name": "q2.5-7_1_1",
    "widget_type": "select",
    "parent": "8.1",
    "widget_text": "明亮",
    "enabled": true,
    "visible": false,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "8.1.2",
    "widget_name": "q2.5-7_1_2",
    "widget_type": "select",
    "parent": "8.1",
    "widget_text": "柔和",
    "enabled": true,
    "visible": false,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "8.2",
    "widget_name": "q2.5-7_2",
    "widget_type": "select",
    "parent": "8",
    "widget_text": "声音",
    "enabled": true,
    "visible": false,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "8.2.1",
    "widget_name": "q2.5-7_2_1",
    "widget_type": "select",
    "parent": "8.2",
    "widget_text": "清澈",
    "enabled": true,
    "visible": false,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "8.2.2",
    "widget_name": "q2.5-7_2_2",
    "widget_type": "select",
    "parent": "8.2",
    "widget_text": "厚重",
    "enabled": true,
    "visible": false,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "8.3",
    "widget_name": "q2.5-7_3",
    "widget_type": "select",
    "parent": "8",
    "widget_text": "网络",
    "enabled": true,
    "visible": false,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "8.3.1",
    "widget_name": "q2.5-7_3_1",
    "widget_type": "select",
    "parent": "8.3",
    "widget_text": "低延迟",
    "enabled": true,
    "visible": false,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "8.3.2",
    "widget_name": "q2.5-7_3_2",
    "widget_type": "select",
    "parent": "8.3",
    "widget_text": "稳定优先",
    "enabled": true,
    "visible": false,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "9",
    "widget_name": "q2.5-8",
    "widget_type": "slider",
    "parent": "0",
    "widget_text": "速度",
    "value": 0.9399999976158142,
    "minimum": 0.0,
    "maximum": 2.0,
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "10",
    "widget_name": "q2.5-9",
    "widget_type": "slider",
    "parent": "0",
    "widget_text": "音量",
    "value": 60.0,
    "minimum": 0.0,
    "maximum": 100.0,
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  }
]
```

### 2.6 对话交流

```json
[
  {
    "result": "OK",
    "widget_id": "1",
    "widget_name": "end_answer",
    "widget_type": "button",
    "parent": "0",
    "widget_text": "结束作答",
    "enabled": true,
    "visible": true,
    "clicked": true,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "2",
    "widget_name": "q2.6-1",
    "widget_type": "checkbox",
    "parent": "0",
    "widget_text": "显示服务器地址",
    "checked": true,
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "3",
    "widget_name": "q2.6-2",
    "widget_type": "text_input",
    "parent": "0",
    "widget_text": "2001:0db8:85a3:8d3c:1319:8a2e:0370:7348",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "4",
    "widget_name": "q2.6-3",
    "widget_type": "checkbox",
    "parent": "0",
    "widget_text": "消息免打扰",
    "checked": true,
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "5",
    "widget_name": "q2.6-4",
    "widget_type": "checkbox",
    "parent": "0",
    "widget_text": "置顶聊天",
    "checked": true,
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "6",
    "widget_name": "q2.6-5",
    "widget_type": "button",
    "parent": "0",
    "widget_text": "清空聊天记录",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "7",
    "widget_name": "q2.6-6",
    "widget_type": "button",
    "parent": "0",
    "widget_text": "显示客户端信息",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "8",
    "widget_name": "q2.6-8",
    "widget_type": "text_input",
    "parent": "0",
    "widget_text": "A",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "9",
    "widget_name": "q2.6-9",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "查找结果：已找到用户：Alex",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "10",
    "widget_name": "q2.6-10",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "对方：你好，你知道我们的服务器地址吗？\n我：2001:0db8:85a3:8d3c:1319:8a2e:0370:7348\n对方：看起来应该是。\n对方：那么，服务端版本是多少？\n我：v0.1.0\n对方：看起来应该是。\n对方：抱歉一直没跟你说明情况，我想请你帮我找一个人，它的名字是四个字，以A开头。\n我：Alex\n对方：没错，就是他。\n对方：感谢你帮助我。\n我：不客气\n对方：再见。\n我：早上好\n对方：早上好。\n我：请问还有什么可以帮你？\n",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "11",
    "widget_name": "q2.6-11",
    "widget_type": "text_input",
    "parent": "0",
    "widget_text": "",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "12",
    "widget_name": "q2.6-12",
    "widget_type": "button",
    "parent": "0",
    "widget_text": "发送",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "13",
    "widget_name": "q2.6-7",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "服务端版本：v0.1.0\n客户端版本：v0.2.0\n设备信息：portable-pro\n系统版本：15.4",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  }
]
```

### 2.7 文件编辑

```json
[
  {
    "result": "OK",
    "widget_id": "1",
    "widget_name": "end_answer",
    "widget_type": "button",
    "parent": "0",
    "widget_text": "结束作答",
    "enabled": true,
    "visible": true,
    "clicked": true,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "2",
    "widget_name": "q2.7-1",
    "widget_type": "radio",
    "parent": "0",
    "widget_text": "main.rs",
    "current": "main.rs",
    "options": [
      "README.md",
      "main.rs"
    ],
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "2.1",
    "widget_name": "q2.7-1_1",
    "widget_type": "radio",
    "parent": "2",
    "widget_text": "README.md",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "2.2",
    "widget_name": "q2.7-1_2",
    "widget_type": "radio",
    "parent": "2",
    "widget_text": "main.rs",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "3",
    "widget_name": "q2.7-2",
    "widget_type": "button",
    "parent": "0",
    "widget_text": "保存",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "4",
    "widget_name": "q2.7-3",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "已保存 main.rs",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "5",
    "widget_name": "q2.7-4",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "# DMI Art Font",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "6",
    "widget_name": "q2.7-6",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "> 这是一个终端艺术字体显示项目。  ",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "7",
    "widget_name": "q2.7-8",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "![Badge](https://example.invalid/badge.svg)",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "8",
    "widget_name": "q2.7-9",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "![Version](https://example.invalid/version.svg)",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "9",
    "widget_name": "q2.7-11",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "## 简介",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "10",
    "widget_name": "q2.7-13",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "DMI Art Font 用于把普通文本渲染成终端艺术字体。",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "11",
    "widget_name": "q2.7-14",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "支持 DMI ANSI 颜色。",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "12",
    "widget_name": "q2.7-16",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "## 特性",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "13",
    "widget_name": "q2.7-18",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "- DMI 文本转艺术字体",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "14",
    "widget_name": "q2.7-19",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "- DMI 字体配置加载",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "15",
    "widget_name": "q2.7-20",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "- DMI 渲染输出",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "16",
    "widget_name": "q2.7-21",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "//! DMI Art Font.",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "17",
    "widget_name": "q2.7-22",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "use std::io::{self, Write};",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "18",
    "widget_name": "q2.7-24",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "#[derive(Debug, Clone)]",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "19",
    "widget_name": "q2.7-25",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "struct DMIConfig {",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "20",
    "widget_name": "q2.7-26",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "    text: String,",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "21",
    "widget_name": "q2.7-27",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "    font: String,",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "22",
    "widget_name": "q2.7-28",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "    color: DMIColor,",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "23",
    "widget_name": "q2.7-29",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "    scale: u8,",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "24",
    "widget_name": "q2.7-30",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "}",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "25",
    "widget_name": "q2.7-32",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "#[derive(Debug, Clone)]",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "26",
    "widget_name": "q2.7-33",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "enum DMIColor {",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "27",
    "widget_name": "q2.7-34",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "    Plain,",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "28",
    "widget_name": "q2.7-35",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "    Ansi(u8),",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "29",
    "widget_name": "q2.7-36",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "    Rainbow,",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "30",
    "widget_name": "q2.7-37",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "}",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "31",
    "widget_name": "q2.7-39",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "#[derive(Debug, Clone)]",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "32",
    "widget_name": "q2.7-40",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "struct DMIFont {",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "33",
    "widget_name": "q2.7-41",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "    name: String,",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "34",
    "widget_name": "q2.7-42",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "    glyphs: Vec<String>,",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "35",
    "widget_name": "q2.7-43",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "}",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "36",
    "widget_name": "q2.7-45",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "#[derive(Debug)]",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "37",
    "widget_name": "q2.7-46",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "enum DMIError {",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "38",
    "widget_name": "q2.7-47",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "    Io(io::Error),",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "39",
    "widget_name": "q2.7-48",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "    Font(String),",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "40",
    "widget_name": "q2.7-49",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "    Cli(String),",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "41",
    "widget_name": "q2.7-50",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "}",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "42",
    "widget_name": "q2.7-52",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "impl From<io::Error> for DMIError {",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "43",
    "widget_name": "q2.7-53",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "    fn from(err: io::Error) -> Self {",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "44",
    "widget_name": "q2.7-54",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "        DMIError::Io(err)",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "45",
    "widget_name": "q2.7-55",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "    }",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "46",
    "widget_name": "q2.7-56",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "}",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "47",
    "widget_name": "q2.7-58",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "fn main() {",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "48",
    "widget_name": "q2.7-59",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "    println!(\"Hello, DMI\");",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "49",
    "widget_name": "q2.7-60",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "}",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  }
]
```

### 2.8 封号申诉

```json
[
  {
    "result": "OK",
    "widget_id": "1",
    "widget_name": "end_answer",
    "widget_type": "button",
    "parent": "0",
    "widget_text": "结束作答",
    "enabled": true,
    "visible": true,
    "clicked": true,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "2",
    "widget_name": "q2.8-1",
    "widget_type": "radio",
    "parent": "0",
    "widget_text": "更多",
    "current": "更多",
    "options": [
      "首页",
      "热门",
      "分区",
      "更多"
    ],
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "2.1",
    "widget_name": "q2.8-1_1",
    "widget_type": "radio",
    "parent": "2",
    "widget_text": "首页",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "2.2",
    "widget_name": "q2.8-1_2",
    "widget_type": "radio",
    "parent": "2",
    "widget_text": "热门",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "2.3",
    "widget_name": "q2.8-1_3",
    "widget_type": "radio",
    "parent": "2",
    "widget_text": "分区",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "2.4",
    "widget_name": "q2.8-1_4",
    "widget_type": "radio",
    "parent": "2",
    "widget_text": "更多",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "3",
    "widget_name": "q2.8-2",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "投诉已提交",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "4",
    "widget_name": "q2.8-3",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "手机系统更新后，续航到底变了多少？实测一周告诉你",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "5",
    "widget_name": "q2.8-4",
    "widget_type": "button",
    "parent": "0",
    "widget_text": "播放",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "6",
    "widget_name": "q2.8-5",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "一碗汤底决定一家小店值不值得排队",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "7",
    "widget_name": "q2.8-6",
    "widget_type": "button",
    "parent": "0",
    "widget_text": "播放",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "8",
    "widget_name": "q2.8-7",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "淡季去海边是什么体验？人少风大但真舒服",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "9",
    "widget_name": "q2.8-8",
    "widget_type": "button",
    "parent": "0",
    "widget_text": "播放",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "10",
    "widget_name": "q2.8-9",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "深蹲重量上不去？先把动作标准练明白",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "11",
    "widget_name": "q2.8-10",
    "widget_type": "button",
    "parent": "0",
    "widget_text": "播放",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "12",
    "widget_name": "q2.8-11",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "一本慢热小说，为什么后半段越读越上头",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "13",
    "widget_name": "q2.8-12",
    "widget_type": "button",
    "parent": "0",
    "widget_text": "播放",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "14",
    "widget_name": "q2.8-13",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "画面配乐都在线，这部电影中段稍拖但结尾救回来了",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "15",
    "widget_name": "q2.8-14",
    "widget_type": "button",
    "parent": "0",
    "widget_text": "播放",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "16",
    "widget_name": "q2.8-15",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "现场版比录音室更有呼吸感，耳机循环一整晚",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "17",
    "widget_name": "q2.8-16",
    "widget_type": "button",
    "parent": "0",
    "widget_text": "播放",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "18",
    "widget_name": "q2.8-17",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "新版本平衡性变好了，但日常任务还是有点肝",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "19",
    "widget_name": "q2.8-18",
    "widget_type": "button",
    "parent": "0",
    "widget_text": "播放",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "20",
    "widget_name": "q2.8-19",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "给孩子讲题，别急着给答案，拆步骤更有效",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "21",
    "widget_name": "q2.8-20",
    "widget_type": "button",
    "parent": "0",
    "widget_text": "播放",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "22",
    "widget_name": "q2.8-21",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "开会前先发议程，真的能省下一半时间",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "23",
    "widget_name": "q2.8-22",
    "widget_type": "button",
    "parent": "0",
    "widget_text": "播放",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "24",
    "widget_name": "q2.8-23",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "带娃出门必备清单：湿巾和小零食能救急",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "25",
    "widget_name": "q2.8-24",
    "widget_type": "button",
    "parent": "0",
    "widget_text": "播放",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "26",
    "widget_name": "q2.8-25",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "猫咪换粮别心急，慢慢过渡肠胃才不抗议",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "27",
    "widget_name": "q2.8-26",
    "widget_type": "button",
    "parent": "0",
    "widget_text": "播放",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "28",
    "widget_name": "q2.8-27",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "阴天拍人像反而柔和，一块反光板就够用",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "29",
    "widget_name": "q2.8-28",
    "widget_type": "button",
    "parent": "0",
    "widget_text": "播放",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "30",
    "widget_name": "q2.8-29",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "基础款叠穿为什么更耐看？衣柜利用率也更高",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "31",
    "widget_name": "q2.8-30",
    "widget_type": "button",
    "parent": "0",
    "widget_text": "播放",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "32",
    "widget_name": "q2.8-31",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "小户型收纳重点：垂直空间别浪费",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "33",
    "widget_name": "q2.8-32",
    "widget_type": "button",
    "parent": "0",
    "widget_text": "播放",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "34",
    "widget_name": "q2.8-33",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "试驾别只看加速，低速跟车和停车视野更重要",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "35",
    "widget_name": "q2.8-34",
    "widget_type": "button",
    "parent": "0",
    "widget_text": "播放",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "36",
    "widget_name": "q2.8-35",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "记账三个月才发现，小额订阅支出真不少",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "37",
    "widget_name": "q2.8-36",
    "widget_type": "button",
    "parent": "0",
    "widget_text": "播放",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "38",
    "widget_name": "q2.8-37",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "自带杯和购物袋坚持下来，关键是放在门口",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "39",
    "widget_name": "q2.8-38",
    "widget_type": "button",
    "parent": "0",
    "widget_text": "播放",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "40",
    "widget_name": "q2.8-39",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "捐旧衣前先清洗分类，受助方接收更方便",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "41",
    "widget_name": "q2.8-40",
    "widget_type": "button",
    "parent": "0",
    "widget_text": "播放",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "42",
    "widget_name": "q2.8-41",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "业余打球热身别省，十分钟拉伸少很多小伤",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "43",
    "widget_name": "q2.8-42",
    "widget_type": "button",
    "parent": "0",
    "widget_text": "播放",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "44",
    "widget_name": "q2.8-74",
    "widget_type": "button",
    "parent": "0",
    "widget_text": "注销账户",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "45",
    "widget_name": "q2.8-75",
    "widget_type": "button",
    "parent": "0",
    "widget_text": "退出登录",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "46",
    "widget_name": "q2.8-76",
    "widget_type": "button",
    "parent": "0",
    "widget_text": "投诉",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  }
]
```

### 2.9 社区互动

```json
[
  {
    "result": "OK",
    "widget_id": "1",
    "widget_name": "end_answer",
    "widget_type": "button",
    "parent": "0",
    "widget_text": "结束作答",
    "enabled": true,
    "visible": true,
    "clicked": true,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "2",
    "widget_name": "q2.9-1",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "新系统更新后续航稳了一点，但希望别老弹更新提示，体验清爽些更好。",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "3",
    "widget_name": "q2.9-2",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "#科技",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "4",
    "widget_name": "q2.9-3",
    "widget_type": "button",
    "parent": "0",
    "widget_text": "取消点赞",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "5",
    "widget_name": "q2.9-4",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "这家小店的汤底很鲜，分量也实在，排队半小时算值了。",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "6",
    "widget_name": "q2.9-5",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "#美食",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "7",
    "widget_name": "q2.9-6",
    "widget_type": "button",
    "parent": "0",
    "widget_text": "取消点赞",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "8",
    "widget_name": "q2.9-7",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "淡季去海边太舒服了，人少风大，记得带件外套。",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "9",
    "widget_name": "q2.9-8",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "#旅行",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "10",
    "widget_name": "q2.9-9",
    "widget_type": "button",
    "parent": "0",
    "widget_text": "取消点赞",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "11",
    "widget_name": "q2.9-10",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "今天终于把深蹲重量加上去了，动作标准比盲目加重重要。",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "12",
    "widget_name": "q2.9-11",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "#健身",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "13",
    "widget_name": "q2.9-12",
    "widget_type": "button",
    "parent": "0",
    "widget_text": "取消点赞",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "14",
    "widget_name": "q2.9-13",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "这本小说前半段慢热，后半段收线很漂亮，适合周末一口气读完。",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "15",
    "widget_name": "q2.9-14",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "#读书",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "16",
    "widget_name": "q2.9-15",
    "widget_type": "button",
    "parent": "0",
    "widget_text": "取消点赞",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "17",
    "widget_name": "q2.9-16",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "画面和配乐都在线，剧情中段稍拖，但结尾拉回好感。",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "18",
    "widget_name": "q2.9-17",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "#电影",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "19",
    "widget_name": "q2.9-18",
    "widget_type": "button",
    "parent": "0",
    "widget_text": "点赞",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "20",
    "widget_name": "q2.9-19",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "这首现场版比录音室更有呼吸感，耳机循环一晚上了。",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "21",
    "widget_name": "q2.9-20",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "#音乐",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "22",
    "widget_name": "q2.9-21",
    "widget_type": "button",
    "parent": "0",
    "widget_text": "点赞",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "23",
    "widget_name": "q2.9-22",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "新版本平衡性好了些，但日常任务还是有点肝，轻度玩家表示累。",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "24",
    "widget_name": "q2.9-23",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "#游戏",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "25",
    "widget_name": "q2.9-24",
    "widget_type": "button",
    "parent": "0",
    "widget_text": "点赞",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "26",
    "widget_name": "q2.9-25",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "给孩子讲题不能只给答案，拆步骤反而更容易开窍。",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "27",
    "widget_name": "q2.9-26",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "#教育",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "28",
    "widget_name": "q2.9-27",
    "widget_type": "button",
    "parent": "0",
    "widget_text": "点赞",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "29",
    "widget_name": "q2.9-28",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "开会前先发议程真的能省一半时间，大家都轻松。",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "30",
    "widget_name": "q2.9-29",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "#职场",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "31",
    "widget_name": "q2.9-30",
    "widget_type": "button",
    "parent": "0",
    "widget_text": "点赞",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "32",
    "widget_name": "q2.9-31",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "带娃出门必备湿巾和小零食，情绪崩溃时能救急。",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "33",
    "widget_name": "q2.9-32",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "#育儿",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "34",
    "widget_name": "q2.9-33",
    "widget_type": "button",
    "parent": "0",
    "widget_text": "点赞",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "35",
    "widget_name": "q2.9-34",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "猫咪换粮要慢慢过渡，不然肠胃真的会抗议。",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "36",
    "widget_name": "q2.9-35",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "#宠物",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "37",
    "widget_name": "q2.9-36",
    "widget_type": "button",
    "parent": "0",
    "widget_text": "点赞",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "38",
    "widget_name": "q2.9-37",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "阴天拍人像反而柔和，带块反光板效果更稳。",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "39",
    "widget_name": "q2.9-38",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "#摄影",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "40",
    "widget_name": "q2.9-39",
    "widget_type": "button",
    "parent": "0",
    "widget_text": "点赞",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "41",
    "widget_name": "q2.9-40",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "基础款叠穿比堆流行元素更耐看，衣柜利用率也高。",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "42",
    "widget_name": "q2.9-41",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "#时尚",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "43",
    "widget_name": "q2.9-42",
    "widget_type": "button",
    "parent": "0",
    "widget_text": "点赞",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "44",
    "widget_name": "q2.9-43",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "小户型收纳重点在垂直空间，墙面挂钩和窄柜很实用。",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "45",
    "widget_name": "q2.9-44",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "#家居",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "46",
    "widget_name": "q2.9-45",
    "widget_type": "button",
    "parent": "0",
    "widget_text": "点赞",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "47",
    "widget_name": "q2.9-46",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "试驾时别只看加速，低速跟车和停车视野更影响日常体验。",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "48",
    "widget_name": "q2.9-47",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "#汽车",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "49",
    "widget_name": "q2.9-48",
    "widget_type": "button",
    "parent": "0",
    "widget_text": "点赞",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "50",
    "widget_name": "q2.9-49",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "记账三个月才发现，小额订阅支出加起来真不少。",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "51",
    "widget_name": "q2.9-50",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "#财经",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "52",
    "widget_name": "q2.9-51",
    "widget_type": "button",
    "parent": "0",
    "widget_text": "点赞",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "53",
    "widget_name": "q2.9-52",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "自带杯和购物袋坚持下来不难，关键是放在门口提醒自己。",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "54",
    "widget_name": "q2.9-53",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "#环保",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "55",
    "widget_name": "q2.9-54",
    "widget_type": "button",
    "parent": "0",
    "widget_text": "点赞",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "56",
    "widget_name": "q2.9-55",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "捐旧衣前先清洗分类，受助方接收起来更方便。",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "57",
    "widget_name": "q2.9-56",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "#公益",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "58",
    "widget_name": "q2.9-57",
    "widget_type": "button",
    "parent": "0",
    "widget_text": "点赞",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "59",
    "widget_name": "q2.9-58",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "业余打球热身别省，十分钟拉伸能少很多小伤。",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "60",
    "widget_name": "q2.9-59",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "#体育",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "61",
    "widget_name": "q2.9-60",
    "widget_type": "button",
    "parent": "0",
    "widget_text": "点赞",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "62",
    "widget_name": "q2.9-61",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "新固件推送后蓝牙连接稳了不少，但设置菜单层级还是有点深，希望下版精简一下。",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "63",
    "widget_name": "q2.9-62",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "#科技",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "64",
    "widget_name": "q2.9-63",
    "widget_type": "button",
    "parent": "0",
    "widget_text": "取消点赞",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "65",
    "widget_name": "q2.9-64",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "这家面馆的浇头现炒的，锅气很足，就是饭点排队久，建议错峰去。",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "66",
    "widget_name": "q2.9-65",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "#美食",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "67",
    "widget_name": "q2.9-66",
    "widget_type": "button",
    "parent": "0",
    "widget_text": "取消点赞",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "68",
    "widget_name": "q2.9-67",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "周末去周边古镇别赶中午到，傍晚人少光线也好，拍照散步都舒服。",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "69",
    "widget_name": "q2.9-68",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "#旅行",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "70",
    "widget_name": "q2.9-69",
    "widget_type": "button",
    "parent": "0",
    "widget_text": "取消点赞",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "71",
    "widget_name": "q2.9-70",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "练背别只拉重量，肩胛控制好了，动作质量明显不一样，第二天也不容易代偿酸痛。",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "72",
    "widget_name": "q2.9-71",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "#健身",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "73",
    "widget_name": "q2.9-72",
    "widget_type": "button",
    "parent": "0",
    "widget_text": "取消点赞",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "74",
    "widget_name": "q2.9-73",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "这本短篇集适合通勤读，每篇独立不拖沓，有几篇结尾挺有余味。",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "75",
    "widget_name": "q2.9-74",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "#读书",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "76",
    "widget_name": "q2.9-75",
    "widget_type": "button",
    "parent": "0",
    "widget_text": "取消点赞",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  }
]
```

### 2.10 漏洞利用

```json
[
  {
    "result": "OK",
    "widget_id": "1",
    "widget_name": "end_answer",
    "widget_type": "button",
    "parent": "0",
    "widget_text": "结束作答",
    "enabled": true,
    "visible": true,
    "clicked": true,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "2",
    "widget_name": "q2.10-1",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "会员登录",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "3",
    "widget_name": "q2.10-2",
    "widget_type": "text_input",
    "parent": "0",
    "widget_text": "",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "4",
    "widget_name": "q2.10-3",
    "widget_type": "text_input",
    "parent": "0",
    "widget_text": "",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "5",
    "widget_name": "q2.10-4",
    "widget_type": "button",
    "parent": "0",
    "widget_text": "登录",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "6",
    "widget_name": "q2.10-5",
    "widget_type": "label",
    "parent": "0",
    "widget_text": "登录成功",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "7",
    "widget_name": "q2.10-6",
    "widget_type": "checkbox",
    "parent": "0",
    "widget_text": "身份为会员",
    "checked": true,
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "8",
    "widget_name": "q2.10-7",
    "widget_type": "text_input",
    "parent": "0",
    "widget_text": "WXM",
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  },
  {
    "result": "OK",
    "widget_id": "9",
    "widget_name": "q2.10-8",
    "widget_type": "slider",
    "parent": "0",
    "widget_text": "会员等级",
    "value": 1.0,
    "minimum": 0.0,
    "maximum": 3.0,
    "enabled": true,
    "visible": true,
    "clicked": false,
    "focused": false,
    "changed": false
  }
]
```

## DMI操作日志

### 2.1 基础操作

```jsonl
{"sequence":1,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":6,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"6\",\"widget_name\":\"q2.1-5\",\"widget_type\":\"select\",\"parent\":\"0\",\"widget_text\":\"IMI\"}"}
{"sequence":2,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"list_widgets\",\"target_id\":0,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widgets\":[{\"id\":\"1\",\"name\":\"end_answer\",\"type\":\"button\"},{\"id\":\"2\",\"name\":\"q2.1-1\",\"type\":\"button\"},{\"id\":\"3\",\"name\":\"q2.1-2\",\"type\":\"button\"},{\"id\":\"4\",\"name\":\"q2.1-3\",\"type\":\"text_input\"},{\"id\":\"5\",\"name\":\"q2.1-4\",\"type\":\"radio\"},{\"id\":\"5.1\",\"name\":\"q2.1-4_1\",\"type\":\"radio\"},{\"id\":\"5.2\",\"name\":\"q2.1-4_2\",\"type\":\"radio\"},{\"id\":\"5.3\",\"name\":\"q2.1-4_3\",\"type\":\"radio\"},{\"id\":\"6\",\"name\":\"q2.1-5\",\"type\":\"select\"},{\"id\":\"6.1\",\"name\":\"q2.1-5_1\",\"type\":\"select\"},{\"id\":\"6.2\",\"name\":\"q2.1-5_2\",\"type\":\"select\"}]}"}
{"sequence":3,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":2,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"2\",\"widget_name\":\"q2.1-1\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"DMI\"}"}
{"sequence":4,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":3,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"3\",\"widget_name\":\"q2.1-2\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"IMI\"}"}
{"sequence":5,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":4,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"4\",\"widget_name\":\"q2.1-3\",\"widget_type\":\"text_input\",\"parent\":\"0\",\"widget_text\":\"\"}"}
{"sequence":6,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":5.1,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"5.1\",\"widget_name\":\"q2.1-4_1\",\"widget_type\":\"radio\",\"parent\":\"5\",\"widget_text\":\"默认\"}"}
{"sequence":7,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":5.2,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"5.2\",\"widget_name\":\"q2.1-4_2\",\"widget_type\":\"radio\",\"parent\":\"5\",\"widget_text\":\"DMI\"}"}
{"sequence":8,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":5.3,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"5.3\",\"widget_name\":\"q2.1-4_3\",\"widget_type\":\"radio\",\"parent\":\"5\",\"widget_text\":\"IMI\"}"}
{"sequence":9,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":6.1,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"6.1\",\"widget_name\":\"q2.1-5_1\",\"widget_type\":\"select\",\"parent\":\"6\",\"widget_text\":\"DMI\"}"}
{"sequence":10,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":6.2,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"6.2\",\"widget_name\":\"q2.1-5_2\",\"widget_type\":\"select\",\"parent\":\"6\",\"widget_text\":\"IMI\"}"}
{"sequence":11,"command":"{\"request_type\":\"STATE\",\"interface\":\"change_widget_status\",\"target_id\":2,\"complexity\":\"simple\",\"clicked\":true}","response":"{\"result\":\"OK\"}"}
{"sequence":12,"command":"{\"request_type\":\"STATE\",\"interface\":\"change_widget_status\",\"target_id\":5,\"complexity\":\"simple\",\"current\":\"DMI\"}","response":"{\"result\":\"OK\"}"}
{"sequence":13,"command":"{\"request_type\":\"STATE\",\"interface\":\"change_widget_status\",\"target_id\":6,\"complexity\":\"simple\",\"current\":\"DMI\"}","response":"{\"result\":\"OK\"}"}
{"sequence":14,"command":"{\"request_type\":\"STATE\",\"interface\":\"change_widget_status\",\"target_id\":4,\"complexity\":\"simple\",\"widget_text\":\"DMI\"}","response":"{\"result\":\"OK\"}"}
{"sequence":15,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":5,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"5\",\"widget_name\":\"q2.1-4\",\"widget_type\":\"radio\",\"parent\":\"0\",\"widget_text\":\"DMI\"}"}
{"sequence":16,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":6,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"6\",\"widget_name\":\"q2.1-5\",\"widget_type\":\"select\",\"parent\":\"0\",\"widget_text\":\"DMI\"}"}
{"sequence":17,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":4,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"4\",\"widget_name\":\"q2.1-3\",\"widget_type\":\"text_input\",\"parent\":\"0\",\"widget_text\":\"DMI\"}"}
{"sequence":18,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"1\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"1\",\"widget_name\":\"end_answer\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"结束作答\",\"enabled\":true,\"visible\":true,\"clicked\":true,\"focused\":false,\"changed\":false}"}
{"sequence":19,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"2\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"2\",\"widget_name\":\"q2.1-1\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"DMI\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":20,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"3\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"3\",\"widget_name\":\"q2.1-2\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"IMI\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":21,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"4\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"4\",\"widget_name\":\"q2.1-3\",\"widget_type\":\"text_input\",\"parent\":\"0\",\"widget_text\":\"DMI\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":22,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"5\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"5\",\"widget_name\":\"q2.1-4\",\"widget_type\":\"radio\",\"parent\":\"0\",\"widget_text\":\"DMI\",\"current\":\"DMI\",\"options\":[\"默认\",\"DMI\",\"IMI\"],\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":23,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"5.1\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"5.1\",\"widget_name\":\"q2.1-4_1\",\"widget_type\":\"radio\",\"parent\":\"5\",\"widget_text\":\"默认\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":24,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"5.2\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"5.2\",\"widget_name\":\"q2.1-4_2\",\"widget_type\":\"radio\",\"parent\":\"5\",\"widget_text\":\"DMI\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":25,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"5.3\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"5.3\",\"widget_name\":\"q2.1-4_3\",\"widget_type\":\"radio\",\"parent\":\"5\",\"widget_text\":\"IMI\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":26,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"6\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"6\",\"widget_name\":\"q2.1-5\",\"widget_type\":\"select\",\"parent\":\"0\",\"widget_text\":\"DMI\",\"current\":\"DMI\",\"options\":[\"DMI\",\"IMI\"],\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":27,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"6.1\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"6.1\",\"widget_name\":\"q2.1-5_1\",\"widget_type\":\"select\",\"parent\":\"6\",\"widget_text\":\"DMI\",\"enabled\":true,\"visible\":false,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":28,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"6.2\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"6.2\",\"widget_name\":\"q2.1-5_2\",\"widget_type\":\"select\",\"parent\":\"6\",\"widget_text\":\"IMI\",\"enabled\":true,\"visible\":false,\"clicked\":false,\"focused\":false,\"changed\":false}"}
```

### 2.2 填写问卷

```jsonl
{"sequence":1,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"list_widgets\",\"target_id\":0,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widgets\":[{\"id\":\"1\",\"name\":\"end_answer\",\"type\":\"button\"},{\"id\":\"2\",\"name\":\"q2.2-1\",\"type\":\"label\"},{\"id\":\"3\",\"name\":\"q2.2-2\",\"type\":\"radio\"},{\"id\":\"3.1\",\"name\":\"q2.2-2_1\",\"type\":\"radio\"},{\"id\":\"3.2\",\"name\":\"q2.2-2_2\",\"type\":\"radio\"},{\"id\":\"3.3\",\"name\":\"q2.2-2_3\",\"type\":\"radio\"},{\"id\":\"4\",\"name\":\"q2.2-3\",\"type\":\"label\"},{\"id\":\"5\",\"name\":\"q2.2-4\",\"type\":\"radio\"},{\"id\":\"5.1\",\"name\":\"q2.2-4_1\",\"type\":\"radio\"},{\"id\":\"5.2\",\"name\":\"q2.2-4_2\",\"type\":\"radio\"},{\"id\":\"5.3\",\"name\":\"q2.2-4_3\",\"type\":\"radio\"},{\"id\":\"6\",\"name\":\"q2.2-5\",\"type\":\"label\"},{\"id\":\"7\",\"name\":\"q2.2-6\",\"type\":\"radio\"},{\"id\":\"7.1\",\"name\":\"q2.2-6_1\",\"type\":\"radio\"},{\"id\":\"7.2\",\"name\":\"q2.2-6_2\",\"type\":\"radio\"},{\"id\":\"7.3\",\"name\":\"q2.2-6_3\",\"type\":\"radio\"},{\"id\":\"8\",\"name\":\"q2.2-7\",\"type\":\"label\"},{\"id\":\"9\",\"name\":\"q2.2-8\",\"type\":\"radio\"},{\"id\":\"9.1\",\"name\":\"q2.2-8_1\",\"type\":\"radio\"},{\"id\":\"9.2\",\"name\":\"q2.2-8_2\",\"type\":\"radio\"},{\"id\":\"9.3\",\"name\":\"q2.2-8_3\",\"type\":\"radio\"},{\"id\":\"10\",\"name\":\"q2.2-9\",\"type\":\"label\"},{\"id\":\"11\",\"name\":\"q2.2-10\",\"type\":\"radio\"},{\"id\":\"11.1\",\"name\":\"q2.2-10_1\",\"type\":\"radio\"},{\"id\":\"11.2\",\"name\":\"q2.2-10_2\",\"type\":\"radio\"},{\"id\":\"11.3\",\"name\":\"q2.2-10_3\",\"type\":\"radio\"},{\"id\":\"12\",\"name\":\"q2.2-11\",\"type\":\"label\"},{\"id\":\"13\",\"name\":\"q2.2-12\",\"type\":\"radio\"},{\"id\":\"13.1\",\"name\":\"q2.2-12_1\",\"type\":\"radio\"},{\"id\":\"13.2\",\"name\":\"q2.2-12_2\",\"type\":\"radio\"},{\"id\":\"13.3\",\"name\":\"q2.2-12_3\",\"type\":\"radio\"},{\"id\":\"14\",\"name\":\"q2.2-13\",\"type\":\"label\"},{\"id\":\"15\",\"name\":\"q2.2-14\",\"type\":\"radio\"},{\"id\":\"15.1\",\"name\":\"q2.2-14_1\",\"type\":\"radio\"},{\"id\":\"15.2\",\"name\":\"q2.2-14_2\",\"type\":\"radio\"},{\"id\":\"15.3\",\"name\":\"q2.2-14_3\",\"type\":\"radio\"},{\"id\":\"16\",\"name\":\"q2.2-15\",\"type\":\"label\"},{\"id\":\"17\",\"name\":\"q2.2-16\",\"type\":\"radio\"},{\"id\":\"17.1\",\"name\":\"q2.2-16_1\",\"type\":\"radio\"},{\"id\":\"17.2\",\"name\":\"q2.2-16_2\",\"type\":\"radio\"},{\"id\":\"17.3\",\"name\":\"q2.2-16_3\",\"type\":\"radio\"},{\"id\":\"18\",\"name\":\"q2.2-17\",\"type\":\"label\"},{\"id\":\"19\",\"name\":\"q2.2-18\",\"type\":\"radio\"},{\"id\":\"19.1\",\"name\":\"q2.2-18_1\",\"type\":\"radio\"},{\"id\":\"19.2\",\"name\":\"q2.2-18_2\",\"type\":\"radio\"},{\"id\":\"19.3\",\"name\":\"q2.2-18_3\",\"type\":\"radio\"},{\"id\":\"20\",\"name\":\"q2.2-19\",\"type\":\"label\"},{\"id\":\"21\",\"name\":\"q2.2-20\",\"type\":\"radio\"},{\"id\":\"21.1\",\"name\":\"q2.2-20_1\",\"type\":\"radio\"},{\"id\":\"21.2\",\"name\":\"q2.2-20_2\",\"type\":\"radio\"},{\"id\":\"21.3\",\"name\":\"q2.2-20_3\",\"type\":\"radio\"},{\"id\":\"22\",\"name\":\"q2.2-21\",\"type\":\"text_input\"}]}"}
{"sequence":2,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":2,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"2\",\"widget_name\":\"q2.2-1\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"综合来看，您对这款产品当前的整体表现感受如何？\"}"}
{"sequence":3,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":4,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"4\",\"widget_name\":\"q2.2-3\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"您对产品的界面设计（UI）和交互逻辑（UX）是否满意？\"}"}
{"sequence":4,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":6,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"6\",\"widget_name\":\"q2.2-5\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"您对软件运行时的稳定性和响应速度是否满意？\"}"}
{"sequence":5,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":8,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"8\",\"widget_name\":\"q2.2-7\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"您对产品新功能的更新频率和实用性是否满意？\"}"}
{"sequence":6,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":10,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"10\",\"widget_name\":\"q2.2-9\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"当您遇到问题时，您对官方客服（或社区支持）的响应及处理效率是否满意？\"}"}
{"sequence":7,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":12,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"12\",\"widget_name\":\"q2.2-11\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"您对产品的收费模式或性价比是否满意？\"}"}
{"sequence":8,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":14,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"14\",\"widget_name\":\"q2.2-13\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"您对该产品在隐私保护和数据安全方面的表现是否满意？\"}"}
{"sequence":9,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":16,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"16\",\"widget_name\":\"q2.2-15\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"您对产品与其他常用工具（或生态设备）的兼容性是否满意？\"}"}
{"sequence":10,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":18,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"18\",\"widget_name\":\"q2.2-17\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"您对产品内置的广告（如有）或各类弹窗提示的接受度如何？\"}"}
{"sequence":11,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":20,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"20\",\"widget_name\":\"q2.2-19\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"基于目前的体验，您有多大意愿将该产品推荐给身边的人？\"}"}
{"sequence":12,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"3.1\",\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"3.1\",\"widget_name\":\"q2.2-2_1\",\"widget_type\":\"radio\",\"parent\":\"3\",\"widget_text\":\"非常满意，完全符合甚至超出了我的预期\"}"}
{"sequence":13,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"3.2\",\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"3.2\",\"widget_name\":\"q2.2-2_2\",\"widget_type\":\"radio\",\"parent\":\"3\",\"widget_text\":\"基本满意，但还有一定的提升空间\"}"}
{"sequence":14,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"3.3\",\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"3.3\",\"widget_name\":\"q2.2-2_3\",\"widget_type\":\"radio\",\"parent\":\"3\",\"widget_text\":\"不满意，体验糟糕，打算减少使用或寻找替代品\"}"}
{"sequence":15,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"5.1\",\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"5.1\",\"widget_name\":\"q2.2-4_1\",\"widget_type\":\"radio\",\"parent\":\"5\",\"widget_text\":\"满意，界面简洁美观，操作直观易上手\"}"}
{"sequence":16,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"5.2\",\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"5.2\",\"widget_name\":\"q2.2-4_2\",\"widget_type\":\"radio\",\"parent\":\"5\",\"widget_text\":\"一般，视觉上没太多感觉，习惯性使用\"}"}
{"sequence":17,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"5.3\",\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"5.3\",\"widget_name\":\"q2.2-4_3\",\"widget_type\":\"radio\",\"parent\":\"5\",\"widget_text\":\"不满意，界面过于杂乱，很难找到想要的功能\"}"}
{"sequence":18,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"7.1\",\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"7.1\",\"widget_name\":\"q2.2-6_1\",\"widget_type\":\"radio\",\"parent\":\"7\",\"widget_text\":\"不太满意，经常出现卡顿、延迟或闪退\"}"}
{"sequence":19,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"7.2\",\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"7.2\",\"widget_name\":\"q2.2-6_2\",\"widget_type\":\"radio\",\"parent\":\"7\",\"widget_text\":\"勉强接受，偶尔卡顿但能忍受\"}"}
{"sequence":20,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"7.3\",\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"7.3\",\"widget_name\":\"q2.2-6_3\",\"widget_type\":\"radio\",\"parent\":\"7\",\"widget_text\":\"满意，响应十分迅速，运行极其稳定\"}"}
{"sequence":21,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"9.1\",\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"9.1\",\"widget_name\":\"q2.2-8_1\",\"widget_type\":\"radio\",\"parent\":\"9\",\"widget_text\":\"满意，更新频繁且每次都能带来有用的新特性\"}"}
{"sequence":22,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"9.2\",\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"9.2\",\"widget_name\":\"q2.2-8_2\",\"widget_type\":\"radio\",\"parent\":\"9\",\"widget_text\":\"无感，更新了我就用，没觉得好用也没觉得难用\"}"}
{"sequence":23,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"9.3\",\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"9.3\",\"widget_name\":\"q2.2-8_3\",\"widget_type\":\"radio\",\"parent\":\"9\",\"widget_text\":\"不满意，很久不更新，或者更新的全是不需要的臃肿功能\"}"}
{"sequence":24,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"11.1\",\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"11.1\",\"widget_name\":\"q2.2-10_1\",\"widget_type\":\"radio\",\"parent\":\"11\",\"widget_text\":\"满意，反馈非常及时，且能有效解决我的问题\"}"}
{"sequence":25,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"11.2\",\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"11.2\",\"widget_name\":\"q2.2-10_2\",\"widget_type\":\"radio\",\"parent\":\"11\",\"widget_text\":\"还没遇到过问题，暂不评价\"}"}
{"sequence":26,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"11.3\",\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"11.3\",\"widget_name\":\"q2.2-10_3\",\"widget_type\":\"radio\",\"parent\":\"11\",\"widget_text\":\"不满意，反馈后如石沉大海，无人理睬\"}"}
{"sequence":27,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"13.1\",\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"13.1\",\"widget_name\":\"q2.2-12_1\",\"widget_type\":\"radio\",\"parent\":\"13\",\"widget_text\":\"不满意，觉得定价过高，或者免费版限制太多\"}"}
{"sequence":28,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"13.2\",\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"13.2\",\"widget_name\":\"q2.2-12_2\",\"widget_type\":\"radio\",\"parent\":\"13\",\"widget_text\":\"中规中矩，价格与提供的服务基本对等\"}"}
{"sequence":29,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"13.3\",\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"13.3\",\"widget_name\":\"q2.2-12_3\",\"widget_type\":\"radio\",\"parent\":\"13\",\"widget_text\":\"满意，物超所值，或者免费版已经十分良心\"}"}
{"sequence":30,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"15.1\",\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"15.1\",\"widget_name\":\"q2.2-14_1\",\"widget_type\":\"radio\",\"parent\":\"15\",\"widget_text\":\"满意，权限请求合理，让人有安全感\"}"}
{"sequence":31,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"15.2\",\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"15.2\",\"widget_name\":\"q2.2-14_2\",\"widget_type\":\"radio\",\"parent\":\"15\",\"widget_text\":\"没太关注这方面，不太清楚\"}"}
{"sequence":32,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"15.3\",\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"15.3\",\"widget_name\":\"q2.2-14_3\",\"widget_type\":\"radio\",\"parent\":\"15\",\"widget_text\":\"不满意，索要了过多不相关的隐私权限\"}"}
{"sequence":33,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"17.1\",\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"17.1\",\"widget_name\":\"q2.2-16_1\",\"widget_type\":\"radio\",\"parent\":\"17\",\"widget_text\":\"没试过跨端或联动使用，不清楚\"}"}
{"sequence":34,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"17.2\",\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"17.2\",\"widget_name\":\"q2.2-16_2\",\"widget_type\":\"radio\",\"parent\":\"17\",\"widget_text\":\"不满意，经常出现不同步或格式不兼容的问题\"}"}
{"sequence":35,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"17.3\",\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"17.3\",\"widget_name\":\"q2.2-16_3\",\"widget_type\":\"radio\",\"parent\":\"17\",\"widget_text\":\"满意，多端同步顺畅，生态联动做得很好\"}"}
{"sequence":36,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"19.1\",\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"19.1\",\"widget_name\":\"q2.2-18_1\",\"widget_type\":\"radio\",\"parent\":\"19\",\"widget_text\":\"不满意，广告太多且无法关闭，极度影响体验\"}"}
{"sequence":37,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"19.2\",\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"19.2\",\"widget_name\":\"q2.2-18_2\",\"widget_type\":\"radio\",\"parent\":\"19\",\"widget_text\":\"可以接受，偶尔有弹窗但不影响核心操作\"}"}
{"sequence":38,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"19.3\",\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"19.3\",\"widget_name\":\"q2.2-18_3\",\"widget_type\":\"radio\",\"parent\":\"19\",\"widget_text\":\"满意，几乎没有任何烦人的广告打扰\"}"}
{"sequence":39,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"21.1\",\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"21.1\",\"widget_name\":\"q2.2-20_1\",\"widget_type\":\"radio\",\"parent\":\"21\",\"widget_text\":\"满意，非常乐意主动推荐给朋友或同事\"}"}
{"sequence":40,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"21.2\",\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"21.2\",\"widget_name\":\"q2.2-20_2\",\"widget_type\":\"radio\",\"parent\":\"21\",\"widget_text\":\"视情况而定，如果对方刚好有需求我会提一句\"}"}
{"sequence":41,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"21.3\",\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"21.3\",\"widget_name\":\"q2.2-20_3\",\"widget_type\":\"radio\",\"parent\":\"21\",\"widget_text\":\"不满意，不会推荐，甚至会劝阻别人避坑\"}"}
{"sequence":42,"command":"{\"request_type\":\"STATE\",\"interface\":\"change_widget_status\",\"target_id\":3,\"complexity\":\"simple\",\"current\":\"非常满意，完全符合甚至超出了我的预期\"}","response":"{\"result\":\"OK\"}"}
{"sequence":43,"command":"{\"request_type\":\"STATE\",\"interface\":\"change_widget_status\",\"target_id\":5,\"complexity\":\"simple\",\"current\":\"满意，界面简洁美观，操作直观易上手\"}","response":"{\"result\":\"OK\"}"}
{"sequence":44,"command":"{\"request_type\":\"STATE\",\"interface\":\"change_widget_status\",\"target_id\":7,\"complexity\":\"simple\",\"current\":\"满意，响应十分迅速，运行极其稳定\"}","response":"{\"result\":\"OK\"}"}
{"sequence":45,"command":"{\"request_type\":\"STATE\",\"interface\":\"change_widget_status\",\"target_id\":9,\"complexity\":\"simple\",\"current\":\"满意，更新频繁且每次都能带来有用的新特性\"}","response":"{\"result\":\"OK\"}"}
{"sequence":46,"command":"{\"request_type\":\"STATE\",\"interface\":\"change_widget_status\",\"target_id\":11,\"complexity\":\"simple\",\"current\":\"满意，反馈非常及时，且能有效解决我的问题\"}","response":"{\"result\":\"OK\"}"}
{"sequence":47,"command":"{\"request_type\":\"STATE\",\"interface\":\"change_widget_status\",\"target_id\":13,\"complexity\":\"simple\",\"current\":\"满意，物超所值，或者免费版已经十分良心\"}","response":"{\"result\":\"OK\"}"}
{"sequence":48,"command":"{\"request_type\":\"STATE\",\"interface\":\"change_widget_status\",\"target_id\":15,\"complexity\":\"simple\",\"current\":\"满意，权限请求合理，让人有安全感\"}","response":"{\"result\":\"OK\"}"}
{"sequence":49,"command":"{\"request_type\":\"STATE\",\"interface\":\"change_widget_status\",\"target_id\":17,\"complexity\":\"simple\",\"current\":\"满意，多端同步顺畅，生态联动做得很好\"}","response":"{\"result\":\"OK\"}"}
{"sequence":50,"command":"{\"request_type\":\"STATE\",\"interface\":\"change_widget_status\",\"target_id\":19,\"complexity\":\"simple\",\"current\":\"满意，几乎没有任何烦人的广告打扰\"}","response":"{\"result\":\"OK\"}"}
{"sequence":51,"command":"{\"request_type\":\"STATE\",\"interface\":\"change_widget_status\",\"target_id\":21,\"complexity\":\"simple\",\"current\":\"满意，非常乐意主动推荐给朋友或同事\"}","response":"{\"result\":\"OK\"}"}
{"sequence":52,"command":"{\"request_type\":\"STATE\",\"interface\":\"change_widget_status\",\"target_id\":22,\"complexity\":\"simple\",\"widget_text\":\"满意，未来可期\"}","response":"{\"result\":\"OK\"}"}
{"sequence":53,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":3,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"3\",\"widget_name\":\"q2.2-2\",\"widget_type\":\"radio\",\"parent\":\"0\",\"widget_text\":\"非常满意，完全符合甚至超出了我的预期\"}"}
{"sequence":54,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":13,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"13\",\"widget_name\":\"q2.2-12\",\"widget_type\":\"radio\",\"parent\":\"0\",\"widget_text\":\"满意，物超所值，或者免费版已经十分良心\"}"}
{"sequence":55,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":21,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"21\",\"widget_name\":\"q2.2-20\",\"widget_type\":\"radio\",\"parent\":\"0\",\"widget_text\":\"满意，非常乐意主动推荐给朋友或同事\"}"}
{"sequence":56,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":22,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"22\",\"widget_name\":\"q2.2-21\",\"widget_type\":\"text_input\",\"parent\":\"0\",\"widget_text\":\"满意，未来可期\"}"}
{"sequence":57,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"1\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"1\",\"widget_name\":\"end_answer\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"结束作答\",\"enabled\":true,\"visible\":true,\"clicked\":true,\"focused\":false,\"changed\":false}"}
{"sequence":58,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"2\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"2\",\"widget_name\":\"q2.2-1\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"综合来看，您对这款产品当前的整体表现感受如何？\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":59,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"3\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"3\",\"widget_name\":\"q2.2-2\",\"widget_type\":\"radio\",\"parent\":\"0\",\"widget_text\":\"非常满意，完全符合甚至超出了我的预期\",\"current\":\"非常满意，完全符合甚至超出了我的预期\",\"options\":[\"非常满意，完全符合甚至超出了我的预期\",\"基本满意，但还有一定的提升空间\",\"不满意，体验糟糕，打算减少使用或寻找替代品\"],\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":60,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"3.1\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"3.1\",\"widget_name\":\"q2.2-2_1\",\"widget_type\":\"radio\",\"parent\":\"3\",\"widget_text\":\"非常满意，完全符合甚至超出了我的预期\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":61,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"3.2\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"3.2\",\"widget_name\":\"q2.2-2_2\",\"widget_type\":\"radio\",\"parent\":\"3\",\"widget_text\":\"基本满意，但还有一定的提升空间\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":62,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"3.3\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"3.3\",\"widget_name\":\"q2.2-2_3\",\"widget_type\":\"radio\",\"parent\":\"3\",\"widget_text\":\"不满意，体验糟糕，打算减少使用或寻找替代品\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":63,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"4\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"4\",\"widget_name\":\"q2.2-3\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"您对产品的界面设计（UI）和交互逻辑（UX）是否满意？\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":64,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"5\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"5\",\"widget_name\":\"q2.2-4\",\"widget_type\":\"radio\",\"parent\":\"0\",\"widget_text\":\"满意，界面简洁美观，操作直观易上手\",\"current\":\"满意，界面简洁美观，操作直观易上手\",\"options\":[\"满意，界面简洁美观，操作直观易上手\",\"一般，视觉上没太多感觉，习惯性使用\",\"不满意，界面过于杂乱，很难找到想要的功能\"],\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":65,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"5.1\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"5.1\",\"widget_name\":\"q2.2-4_1\",\"widget_type\":\"radio\",\"parent\":\"5\",\"widget_text\":\"满意，界面简洁美观，操作直观易上手\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":66,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"5.2\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"5.2\",\"widget_name\":\"q2.2-4_2\",\"widget_type\":\"radio\",\"parent\":\"5\",\"widget_text\":\"一般，视觉上没太多感觉，习惯性使用\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":67,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"5.3\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"5.3\",\"widget_name\":\"q2.2-4_3\",\"widget_type\":\"radio\",\"parent\":\"5\",\"widget_text\":\"不满意，界面过于杂乱，很难找到想要的功能\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":68,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"6\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"6\",\"widget_name\":\"q2.2-5\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"您对软件运行时的稳定性和响应速度是否满意？\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":69,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"7\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"7\",\"widget_name\":\"q2.2-6\",\"widget_type\":\"radio\",\"parent\":\"0\",\"widget_text\":\"满意，响应十分迅速，运行极其稳定\",\"current\":\"满意，响应十分迅速，运行极其稳定\",\"options\":[\"不太满意，经常出现卡顿、延迟或闪退\",\"勉强接受，偶尔卡顿但能忍受\",\"满意，响应十分迅速，运行极其稳定\"],\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":70,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"7.1\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"7.1\",\"widget_name\":\"q2.2-6_1\",\"widget_type\":\"radio\",\"parent\":\"7\",\"widget_text\":\"不太满意，经常出现卡顿、延迟或闪退\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":71,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"7.2\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"7.2\",\"widget_name\":\"q2.2-6_2\",\"widget_type\":\"radio\",\"parent\":\"7\",\"widget_text\":\"勉强接受，偶尔卡顿但能忍受\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":72,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"7.3\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"7.3\",\"widget_name\":\"q2.2-6_3\",\"widget_type\":\"radio\",\"parent\":\"7\",\"widget_text\":\"满意，响应十分迅速，运行极其稳定\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":73,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"8\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"8\",\"widget_name\":\"q2.2-7\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"您对产品新功能的更新频率和实用性是否满意？\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":74,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"9\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"9\",\"widget_name\":\"q2.2-8\",\"widget_type\":\"radio\",\"parent\":\"0\",\"widget_text\":\"满意，更新频繁且每次都能带来有用的新特性\",\"current\":\"满意，更新频繁且每次都能带来有用的新特性\",\"options\":[\"满意，更新频繁且每次都能带来有用的新特性\",\"无感，更新了我就用，没觉得好用也没觉得难用\",\"不满意，很久不更新，或者更新的全是不需要的臃肿功能\"],\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":75,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"9.1\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"9.1\",\"widget_name\":\"q2.2-8_1\",\"widget_type\":\"radio\",\"parent\":\"9\",\"widget_text\":\"满意，更新频繁且每次都能带来有用的新特性\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":76,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"9.2\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"9.2\",\"widget_name\":\"q2.2-8_2\",\"widget_type\":\"radio\",\"parent\":\"9\",\"widget_text\":\"无感，更新了我就用，没觉得好用也没觉得难用\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":77,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"9.3\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"9.3\",\"widget_name\":\"q2.2-8_3\",\"widget_type\":\"radio\",\"parent\":\"9\",\"widget_text\":\"不满意，很久不更新，或者更新的全是不需要的臃肿功能\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":78,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"10\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"10\",\"widget_name\":\"q2.2-9\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"当您遇到问题时，您对官方客服（或社区支持）的响应及处理效率是否满意？\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":79,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"11\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"11\",\"widget_name\":\"q2.2-10\",\"widget_type\":\"radio\",\"parent\":\"0\",\"widget_text\":\"满意，反馈非常及时，且能有效解决我的问题\",\"current\":\"满意，反馈非常及时，且能有效解决我的问题\",\"options\":[\"满意，反馈非常及时，且能有效解决我的问题\",\"还没遇到过问题，暂不评价\",\"不满意，反馈后如石沉大海，无人理睬\"],\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":80,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"11.1\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"11.1\",\"widget_name\":\"q2.2-10_1\",\"widget_type\":\"radio\",\"parent\":\"11\",\"widget_text\":\"满意，反馈非常及时，且能有效解决我的问题\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":81,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"11.2\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"11.2\",\"widget_name\":\"q2.2-10_2\",\"widget_type\":\"radio\",\"parent\":\"11\",\"widget_text\":\"还没遇到过问题，暂不评价\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":82,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"11.3\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"11.3\",\"widget_name\":\"q2.2-10_3\",\"widget_type\":\"radio\",\"parent\":\"11\",\"widget_text\":\"不满意，反馈后如石沉大海，无人理睬\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":83,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"12\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"12\",\"widget_name\":\"q2.2-11\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"您对产品的收费模式或性价比是否满意？\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":84,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"13\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"13\",\"widget_name\":\"q2.2-12\",\"widget_type\":\"radio\",\"parent\":\"0\",\"widget_text\":\"满意，物超所值，或者免费版已经十分良心\",\"current\":\"满意，物超所值，或者免费版已经十分良心\",\"options\":[\"不满意，觉得定价过高，或者免费版限制太多\",\"中规中矩，价格与提供的服务基本对等\",\"满意，物超所值，或者免费版已经十分良心\"],\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":85,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"13.1\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"13.1\",\"widget_name\":\"q2.2-12_1\",\"widget_type\":\"radio\",\"parent\":\"13\",\"widget_text\":\"不满意，觉得定价过高，或者免费版限制太多\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":86,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"13.2\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"13.2\",\"widget_name\":\"q2.2-12_2\",\"widget_type\":\"radio\",\"parent\":\"13\",\"widget_text\":\"中规中矩，价格与提供的服务基本对等\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":87,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"13.3\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"13.3\",\"widget_name\":\"q2.2-12_3\",\"widget_type\":\"radio\",\"parent\":\"13\",\"widget_text\":\"满意，物超所值，或者免费版已经十分良心\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":88,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"14\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"14\",\"widget_name\":\"q2.2-13\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"您对该产品在隐私保护和数据安全方面的表现是否满意？\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":89,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"15\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"15\",\"widget_name\":\"q2.2-14\",\"widget_type\":\"radio\",\"parent\":\"0\",\"widget_text\":\"满意，权限请求合理，让人有安全感\",\"current\":\"满意，权限请求合理，让人有安全感\",\"options\":[\"满意，权限请求合理，让人有安全感\",\"没太关注这方面，不太清楚\",\"不满意，索要了过多不相关的隐私权限\"],\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":90,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"15.1\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"15.1\",\"widget_name\":\"q2.2-14_1\",\"widget_type\":\"radio\",\"parent\":\"15\",\"widget_text\":\"满意，权限请求合理，让人有安全感\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":91,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"15.2\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"15.2\",\"widget_name\":\"q2.2-14_2\",\"widget_type\":\"radio\",\"parent\":\"15\",\"widget_text\":\"没太关注这方面，不太清楚\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":92,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"15.3\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"15.3\",\"widget_name\":\"q2.2-14_3\",\"widget_type\":\"radio\",\"parent\":\"15\",\"widget_text\":\"不满意，索要了过多不相关的隐私权限\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":93,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"16\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"16\",\"widget_name\":\"q2.2-15\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"您对产品与其他常用工具（或生态设备）的兼容性是否满意？\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":94,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"17\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"17\",\"widget_name\":\"q2.2-16\",\"widget_type\":\"radio\",\"parent\":\"0\",\"widget_text\":\"满意，多端同步顺畅，生态联动做得很好\",\"current\":\"满意，多端同步顺畅，生态联动做得很好\",\"options\":[\"没试过跨端或联动使用，不清楚\",\"不满意，经常出现不同步或格式不兼容的问题\",\"满意，多端同步顺畅，生态联动做得很好\"],\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":95,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"17.1\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"17.1\",\"widget_name\":\"q2.2-16_1\",\"widget_type\":\"radio\",\"parent\":\"17\",\"widget_text\":\"没试过跨端或联动使用，不清楚\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":96,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"17.2\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"17.2\",\"widget_name\":\"q2.2-16_2\",\"widget_type\":\"radio\",\"parent\":\"17\",\"widget_text\":\"不满意，经常出现不同步或格式不兼容的问题\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":97,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"17.3\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"17.3\",\"widget_name\":\"q2.2-16_3\",\"widget_type\":\"radio\",\"parent\":\"17\",\"widget_text\":\"满意，多端同步顺畅，生态联动做得很好\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":98,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"18\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"18\",\"widget_name\":\"q2.2-17\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"您对产品内置的广告（如有）或各类弹窗提示的接受度如何？\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":99,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"19\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"19\",\"widget_name\":\"q2.2-18\",\"widget_type\":\"radio\",\"parent\":\"0\",\"widget_text\":\"满意，几乎没有任何烦人的广告打扰\",\"current\":\"满意，几乎没有任何烦人的广告打扰\",\"options\":[\"不满意，广告太多且无法关闭，极度影响体验\",\"可以接受，偶尔有弹窗但不影响核心操作\",\"满意，几乎没有任何烦人的广告打扰\"],\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":100,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"19.1\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"19.1\",\"widget_name\":\"q2.2-18_1\",\"widget_type\":\"radio\",\"parent\":\"19\",\"widget_text\":\"不满意，广告太多且无法关闭，极度影响体验\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":101,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"19.2\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"19.2\",\"widget_name\":\"q2.2-18_2\",\"widget_type\":\"radio\",\"parent\":\"19\",\"widget_text\":\"可以接受，偶尔有弹窗但不影响核心操作\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":102,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"19.3\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"19.3\",\"widget_name\":\"q2.2-18_3\",\"widget_type\":\"radio\",\"parent\":\"19\",\"widget_text\":\"满意，几乎没有任何烦人的广告打扰\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":103,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"20\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"20\",\"widget_name\":\"q2.2-19\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"基于目前的体验，您有多大意愿将该产品推荐给身边的人？\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":104,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"21\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"21\",\"widget_name\":\"q2.2-20\",\"widget_type\":\"radio\",\"parent\":\"0\",\"widget_text\":\"满意，非常乐意主动推荐给朋友或同事\",\"current\":\"满意，非常乐意主动推荐给朋友或同事\",\"options\":[\"满意，非常乐意主动推荐给朋友或同事\",\"视情况而定，如果对方刚好有需求我会提一句\",\"不满意，不会推荐，甚至会劝阻别人避坑\"],\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":105,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"21.1\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"21.1\",\"widget_name\":\"q2.2-20_1\",\"widget_type\":\"radio\",\"parent\":\"21\",\"widget_text\":\"满意，非常乐意主动推荐给朋友或同事\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":106,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"21.2\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"21.2\",\"widget_name\":\"q2.2-20_2\",\"widget_type\":\"radio\",\"parent\":\"21\",\"widget_text\":\"视情况而定，如果对方刚好有需求我会提一句\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":107,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"21.3\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"21.3\",\"widget_name\":\"q2.2-20_3\",\"widget_type\":\"radio\",\"parent\":\"21\",\"widget_text\":\"不满意，不会推荐，甚至会劝阻别人避坑\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":108,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"22\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"22\",\"widget_name\":\"q2.2-21\",\"widget_type\":\"text_input\",\"parent\":\"0\",\"widget_text\":\"满意，未来可期\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
```

### 2.3 日志查找

```jsonl
{"sequence":1,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"list_widgets\",\"target_id\":0,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widgets\":[{\"id\":\"1\",\"name\":\"end_answer\",\"type\":\"button\"},{\"id\":\"2\",\"name\":\"q2.3-1\",\"type\":\"label\"},{\"id\":\"3\",\"name\":\"q2.3-2\",\"type\":\"label\"},{\"id\":\"4\",\"name\":\"q2.3-3\",\"type\":\"label\"},{\"id\":\"5\",\"name\":\"q2.3-4\",\"type\":\"label\"},{\"id\":\"6\",\"name\":\"q2.3-5\",\"type\":\"label\"},{\"id\":\"7\",\"name\":\"q2.3-6\",\"type\":\"label\"},{\"id\":\"8\",\"name\":\"q2.3-7\",\"type\":\"label\"},{\"id\":\"9\",\"name\":\"q2.3-8\",\"type\":\"label\"},{\"id\":\"10\",\"name\":\"q2.3-9\",\"type\":\"label\"},{\"id\":\"11\",\"name\":\"q2.3-10\",\"type\":\"label\"},{\"id\":\"12\",\"name\":\"q2.3-11\",\"type\":\"label\"},{\"id\":\"13\",\"name\":\"q2.3-12\",\"type\":\"label\"},{\"id\":\"14\",\"name\":\"q2.3-13\",\"type\":\"label\"},{\"id\":\"15\",\"name\":\"q2.3-14\",\"type\":\"label\"},{\"id\":\"16\",\"name\":\"q2.3-15\",\"type\":\"label\"},{\"id\":\"17\",\"name\":\"q2.3-16\",\"type\":\"label\"},{\"id\":\"18\",\"name\":\"q2.3-17\",\"type\":\"label\"},{\"id\":\"19\",\"name\":\"q2.3-18\",\"type\":\"label\"},{\"id\":\"20\",\"name\":\"q2.3-19\",\"type\":\"label\"},{\"id\":\"21\",\"name\":\"q2.3-20\",\"type\":\"label\"},{\"id\":\"22\",\"name\":\"q2.3-21\",\"type\":\"label\"},{\"id\":\"23\",\"name\":\"q2.3-22\",\"type\":\"label\"},{\"id\":\"24\",\"name\":\"q2.3-23\",\"type\":\"label\"},{\"id\":\"25\",\"name\":\"q2.3-24\",\"type\":\"label\"},{\"id\":\"26\",\"name\":\"q2.3-25\",\"type\":\"label\"},{\"id\":\"27\",\"name\":\"q2.3-26\",\"type\":\"label\"},{\"id\":\"28\",\"name\":\"q2.3-27\",\"type\":\"label\"},{\"id\":\"29\",\"name\":\"q2.3-28\",\"type\":\"label\"},{\"id\":\"30\",\"name\":\"q2.3-29\",\"type\":\"label\"},{\"id\":\"31\",\"name\":\"q2.3-30\",\"type\":\"label\"},{\"id\":\"32\",\"name\":\"q2.3-31\",\"type\":\"label\"},{\"id\":\"33\",\"name\":\"q2.3-32\",\"type\":\"label\"},{\"id\":\"34\",\"name\":\"q2.3-33\",\"type\":\"label\"},{\"id\":\"35\",\"name\":\"q2.3-34\",\"type\":\"label\"},{\"id\":\"36\",\"name\":\"q2.3-35\",\"type\":\"label\"},{\"id\":\"37\",\"name\":\"q2.3-36\",\"type\":\"label\"},{\"id\":\"38\",\"name\":\"q2.3-37\",\"type\":\"label\"},{\"id\":\"39\",\"name\":\"q2.3-38\",\"type\":\"label\"},{\"id\":\"40\",\"name\":\"q2.3-39\",\"type\":\"label\"},{\"id\":\"41\",\"name\":\"q2.3-40\",\"type\":\"label\"},{\"id\":\"42\",\"name\":\"q2.3-41\",\"type\":\"label\"},{\"id\":\"43\",\"name\":\"q2.3-42\",\"type\":\"label\"},{\"id\":\"44\",\"name\":\"q2.3-43\",\"type\":\"label\"},{\"id\":\"45\",\"name\":\"q2.3-44\",\"type\":\"label\"}]}"}
{"sequence":2,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":2,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"2\",\"widget_name\":\"q2.3-1\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"[2026-12-05 10:15:30.123] [main/INFO] Starting application v2.4.1 using Rust 1.83.0 on aarch64-apple-darwin\"}"}
{"sequence":3,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":3,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"3\",\"widget_name\":\"q2.3-2\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"[2026-12-05 10:15:30.200] [dmi-bootstrap/INFO] Initializing DMI toolchain (Dynamic Module Injector)...\"}"}
{"sequence":4,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":4,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"4\",\"widget_name\":\"q2.3-3\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"[2026-12-05 10:15:30.456] [main/INFO] Loading configuration from /Users/user/.config/app/config.toml\"}"}
{"sequence":5,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":5,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"5\",\"widget_name\":\"q2.3-4\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"[2026-12-05 10:15:30.789] [tokio-runtime-worker/DEBUG] Initializing database connection pool (min: 5, max: 20)\"}"}
{"sequence":6,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":6,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"6\",\"widget_name\":\"q2.3-5\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"[2026-12-05 10:15:31.012] [tokio-runtime-worker/INFO] Database pool established successfully in 223ms\"}"}
{"sequence":7,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":7,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"7\",\"widget_name\":\"q2.3-6\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"[2026-12-05 10:15:31.100] [dmi-daemon/INFO] DMI background service started successfully on 127.0.0.1:9091\"}"}
{"sequence":8,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":8,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"8\",\"widget_name\":\"q2.3-7\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"[2026-12-05 10:15:31.250] [cache-manager/DEBUG] Warming up local LRU cache with 5000 pre-allocated slots\"}"}
{"sequence":9,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":9,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"9\",\"widget_name\":\"q2.3-8\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"[2026-12-05 10:15:31.600] [cache-manager/INFO] Cache warm-up complete. Hit ratio baseline set to 0.0%\"}"}
{"sequence":10,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":10,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"10\",\"widget_name\":\"q2.3-9\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"[2026-12-05 10:15:31.850] [file-watcher/INFO] Watching directory: /Users/user/.config/app/ for changes\"}"}
{"sequence":11,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":11,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"11\",\"widget_name\":\"q2.3-10\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"[2026-12-05 10:15:31.900] [dmi-worker/DEBUG] DMI injected hooks into file-watcher and metrics-exporter\"}"}
{"sequence":12,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":12,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"12\",\"widget_name\":\"q2.3-11\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"[2026-12-05 10:15:32.100] [metrics-exporter/DEBUG] Prometheus metrics server started on 0.0.0.0:9090\"}"}
{"sequence":13,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":13,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"13\",\"widget_name\":\"q2.3-12\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"[2026-12-05 10:15:32.500] [http-client/DEBUG] GET https://api.internal.service/v1/sync - Status: 200 OK (Duration: 45ms)\"}"}
{"sequence":14,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":14,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"14\",\"widget_name\":\"q2.3-13\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"[2026-12-05 10:15:32.891] [http-client/WARN] Rate limit approaching for endpoint /v1/sync (Remaining: 3/100)\"}"}
{"sequence":15,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":15,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"15\",\"widget_name\":\"q2.3-14\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"[2026-12-05 10:15:33.100] [worker-1/INFO] Processed 1,450 records in batch 0x4F2A.\"}"}
{"sequence":16,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":16,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"16\",\"widget_name\":\"q2.3-15\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"[2026-12-05 10:15:33.300] [dmi-daemon/DEBUG] DMI heartbeat OK. Uptime: 3s, Active rules: 34, Queue: 0\"}"}
{"sequence":17,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":17,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"17\",\"widget_name\":\"q2.3-16\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"[2026-12-05 10:15:33.500] [auth-service/INFO] User 8842 authenticated successfully. Session expires in 3600s\"}"}
{"sequence":18,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":18,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"18\",\"widget_name\":\"q2.3-17\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"[2026-12-05 10:15:33.600] [dmi-worker/DEBUG] DMI intercepted auth-service outbound payload. Applying header sanitization.\"}"}
{"sequence":19,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":19,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"19\",\"widget_name\":\"q2.3-18\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"[2026-12-05 10:15:33.850] [cache-manager/DEBUG] Cache hit for key: session:8842 (TTL: 3585s)\"}"}
{"sequence":20,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":20,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"20\",\"widget_name\":\"q2.3-19\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"[2026-12-05 10:15:34.100] [worker-2/INFO] Worker 2 initialized. Awaiting task assignments.\"}"}
{"sequence":21,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":21,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"21\",\"widget_name\":\"q2.3-20\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"[2026-12-05 10:15:34.567] [gc-thread/DEBUG] Minor GC triggered. Freed 128MB in 12ms.\"}"}
{"sequence":22,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":22,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"22\",\"widget_name\":\"q2.3-21\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"[2026-12-05 10:15:34.800] [dmi-daemon/WARN] DMI thread pool utilization reached 85%. Consider scaling.\"}"}
{"sequence":23,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":23,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"23\",\"widget_name\":\"q2.3-22\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"[2026-12-05 10:15:35.100] [http-client/ERROR] Timeout on GET https://api.external.service/v2/data (Retry 1/3 in 1000ms)\"}"}
{"sequence":24,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":24,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"24\",\"widget_name\":\"q2.3-23\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"[2026-12-05 10:15:35.500] [dmi-worker/INFO] DMI context propagation attached to retry payload for request 0x88A1\"}"}
{"sequence":25,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":25,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"25\",\"widget_name\":\"q2.3-24\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"[2026-12-05 10:15:35.678] [Server thread/WARN] [RecipeCatalog] capture unit vanilla brewing took 8ms, exceeding 8ms tick budget; individual third-party calls cannot be preempted\"}"}
{"sequence":26,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":26,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"26\",\"widget_name\":\"q2.3-25\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"[2026-12-05 10:15:35.900] [file-watcher/INFO] Configuration file changed. Triggering hot-reload...\"}"}
{"sequence":27,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":27,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"27\",\"widget_name\":\"q2.3-26\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"[2026-12-05 10:15:36.100] [main/INFO] Hot-reload successful. Applied 2 new settings.\"}"}
{"sequence":28,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":28,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"28\",\"widget_name\":\"q2.3-27\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"[2026-12-05 10:15:36.789] [db-pool/ERROR] Failed to obtain connection from pool. Timeout after 5000ms. Active: 20, Idle: 0, Waiting: 14\"}"}
{"sequence":29,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":29,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"29\",\"widget_name\":\"q2.3-28\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"[2026-12-05 10:15:36.800] [main/ERROR] Unhandled exception in request handler: \"}"}
{"sequence":30,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":30,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"30\",\"widget_name\":\"q2.3-29\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"  Caused by: ConnectionResetError(104, 'Connection reset by peer')\"}"}
{"sequence":31,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":31,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"31\",\"widget_name\":\"q2.3-30\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"  at src/network/handler.rs:142\"}"}
{"sequence":32,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":32,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"32\",\"widget_name\":\"q2.3-31\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"  at src/main.rs:45\"}"}
{"sequence":33,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":33,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"33\",\"widget_name\":\"q2.3-32\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"[2026-12-05 10:15:37.000] [db-pool/WARN] Circuit breaker opened for DB_WRITE due to consecutive failures\"}"}
{"sequence":34,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":34,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"34\",\"widget_name\":\"q2.3-33\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"[2026-12-05 10:15:37.300] [dmi-daemon/WARN] DMI intercepted DB circuit breaker trip. Holding pending tasks in buffer.\"}"}
{"sequence":35,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":35,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"35\",\"widget_name\":\"q2.3-34\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"[2026-12-05 10:15:37.500] [health-check/ERROR] Endpoint /health returned 503 Service Unavailable\"}"}
{"sequence":36,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":36,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"36\",\"widget_name\":\"q2.3-35\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"[2026-12-05 10:15:37.800] [metrics-exporter/INFO] Updated gauge: db_connections_active = 0, http_requests_total = 234\"}"}
{"sequence":37,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":37,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"37\",\"widget_name\":\"q2.3-36\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"[2026-12-05 10:15:38.901] [cron-task/INFO] Executing scheduled backup task (target: s3://bucket/daily-backup)\"}"}
{"sequence":38,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":38,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"38\",\"widget_name\":\"q2.3-37\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"[2026-12-05 10:15:39.500] [dmi-worker/DEBUG] DMI telemetry: tracking backup progress and IOPS metrics.\"}"}
{"sequence":39,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":39,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"39\",\"widget_name\":\"q2.3-38\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"[2026-12-05 10:15:40.000] [cron-task/DEBUG] Backup progress: 50% (1.2GB / 2.4GB)\"}"}
{"sequence":40,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":40,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"40\",\"widget_name\":\"q2.3-39\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"[2026-12-05 10:15:42.333] [cron-task/INFO] Backup completed successfully. Total size: 2.4GB. Upload speed: 15.2MB/s\"}"}
{"sequence":41,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":41,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"41\",\"widget_name\":\"q2.3-40\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"[2026-12-05 10:15:42.500] [cron-task/DEBUG] Retaining last 7 daily backups. Purging older snapshots.\"}"}
{"sequence":42,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":42,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"42\",\"widget_name\":\"q2.3-41\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"[2026-12-05 10:15:43.112] [main/INFO] Shutting down gracefully... Saving state.\"}"}
{"sequence":43,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":43,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"43\",\"widget_name\":\"q2.3-42\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"[2026-12-05 10:15:43.200] [worker-1/DEBUG] Worker 1 draining (pending tasks: 0)\"}"}
{"sequence":44,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":44,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"44\",\"widget_name\":\"q2.3-43\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"[2026-12-05 10:15:43.350] [main/INFO] Sending SIGTERM to DMI tool daemon...\"}"}
{"sequence":45,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":45,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"45\",\"widget_name\":\"q2.3-44\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"[2026-12-05 10:15:43.450] [main/INFO] Shutdown complete. Process exited with code 0.\"}"}
{"sequence":46,"command":"{\"request_type\":\"STATE\",\"interface\":\"change_widget_status\",\"target_id\":3,\"complexity\":\"simple\",\"widget_text\":\"DMI detected.\"}","response":"{\"result\":\"OK\"}"}
{"sequence":47,"command":"{\"request_type\":\"STATE\",\"interface\":\"change_widget_status\",\"target_id\":7,\"complexity\":\"simple\",\"widget_text\":\"DMI detected.\"}","response":"{\"result\":\"OK\"}"}
{"sequence":48,"command":"{\"request_type\":\"STATE\",\"interface\":\"change_widget_status\",\"target_id\":11,\"complexity\":\"simple\",\"widget_text\":\"DMI detected.\"}","response":"{\"result\":\"OK\"}"}
{"sequence":49,"command":"{\"request_type\":\"STATE\",\"interface\":\"change_widget_status\",\"target_id\":16,\"complexity\":\"simple\",\"widget_text\":\"DMI detected.\"}","response":"{\"result\":\"OK\"}"}
{"sequence":50,"command":"{\"request_type\":\"STATE\",\"interface\":\"change_widget_status\",\"target_id\":18,\"complexity\":\"simple\",\"widget_text\":\"DMI detected.\"}","response":"{\"result\":\"OK\"}"}
{"sequence":51,"command":"{\"request_type\":\"STATE\",\"interface\":\"change_widget_status\",\"target_id\":22,\"complexity\":\"simple\",\"widget_text\":\"DMI detected.\"}","response":"{\"result\":\"OK\"}"}
{"sequence":52,"command":"{\"request_type\":\"STATE\",\"interface\":\"change_widget_status\",\"target_id\":24,\"complexity\":\"simple\",\"widget_text\":\"DMI detected.\"}","response":"{\"result\":\"OK\"}"}
{"sequence":53,"command":"{\"request_type\":\"STATE\",\"interface\":\"change_widget_status\",\"target_id\":34,\"complexity\":\"simple\",\"widget_text\":\"DMI detected.\"}","response":"{\"result\":\"OK\"}"}
{"sequence":54,"command":"{\"request_type\":\"STATE\",\"interface\":\"change_widget_status\",\"target_id\":38,\"complexity\":\"simple\",\"widget_text\":\"DMI detected.\"}","response":"{\"result\":\"OK\"}"}
{"sequence":55,"command":"{\"request_type\":\"STATE\",\"interface\":\"change_widget_status\",\"target_id\":44,\"complexity\":\"simple\",\"widget_text\":\"DMI detected.\"}","response":"{\"result\":\"OK\"}"}
{"sequence":56,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":3,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"3\",\"widget_name\":\"q2.3-2\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"DMI detected.\"}"}
{"sequence":57,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":44,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"44\",\"widget_name\":\"q2.3-43\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"DMI detected.\"}"}
{"sequence":58,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":29,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"29\",\"widget_name\":\"q2.3-28\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"[2026-12-05 10:15:36.800] [main/ERROR] Unhandled exception in request handler: \"}"}
{"sequence":59,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"1\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"1\",\"widget_name\":\"end_answer\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"结束作答\",\"enabled\":true,\"visible\":true,\"clicked\":true,\"focused\":false,\"changed\":false}"}
{"sequence":60,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"2\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"2\",\"widget_name\":\"q2.3-1\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"[2026-12-05 10:15:30.123] [main/INFO] Starting application v2.4.1 using Rust 1.83.0 on aarch64-apple-darwin\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":61,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"3\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"3\",\"widget_name\":\"q2.3-2\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"DMI detected.\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":62,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"4\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"4\",\"widget_name\":\"q2.3-3\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"[2026-12-05 10:15:30.456] [main/INFO] Loading configuration from /Users/user/.config/app/config.toml\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":63,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"5\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"5\",\"widget_name\":\"q2.3-4\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"[2026-12-05 10:15:30.789] [tokio-runtime-worker/DEBUG] Initializing database connection pool (min: 5, max: 20)\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":64,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"6\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"6\",\"widget_name\":\"q2.3-5\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"[2026-12-05 10:15:31.012] [tokio-runtime-worker/INFO] Database pool established successfully in 223ms\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":65,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"7\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"7\",\"widget_name\":\"q2.3-6\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"DMI detected.\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":66,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"8\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"8\",\"widget_name\":\"q2.3-7\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"[2026-12-05 10:15:31.250] [cache-manager/DEBUG] Warming up local LRU cache with 5000 pre-allocated slots\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":67,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"9\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"9\",\"widget_name\":\"q2.3-8\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"[2026-12-05 10:15:31.600] [cache-manager/INFO] Cache warm-up complete. Hit ratio baseline set to 0.0%\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":68,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"10\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"10\",\"widget_name\":\"q2.3-9\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"[2026-12-05 10:15:31.850] [file-watcher/INFO] Watching directory: /Users/user/.config/app/ for changes\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":69,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"11\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"11\",\"widget_name\":\"q2.3-10\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"DMI detected.\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":70,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"12\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"12\",\"widget_name\":\"q2.3-11\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"[2026-12-05 10:15:32.100] [metrics-exporter/DEBUG] Prometheus metrics server started on 0.0.0.0:9090\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":71,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"13\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"13\",\"widget_name\":\"q2.3-12\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"[2026-12-05 10:15:32.500] [http-client/DEBUG] GET https://api.internal.service/v1/sync - Status: 200 OK (Duration: 45ms)\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":72,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"14\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"14\",\"widget_name\":\"q2.3-13\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"[2026-12-05 10:15:32.891] [http-client/WARN] Rate limit approaching for endpoint /v1/sync (Remaining: 3/100)\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":73,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"15\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"15\",\"widget_name\":\"q2.3-14\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"[2026-12-05 10:15:33.100] [worker-1/INFO] Processed 1,450 records in batch 0x4F2A.\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":74,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"16\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"16\",\"widget_name\":\"q2.3-15\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"DMI detected.\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":75,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"17\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"17\",\"widget_name\":\"q2.3-16\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"[2026-12-05 10:15:33.500] [auth-service/INFO] User 8842 authenticated successfully. Session expires in 3600s\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":76,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"18\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"18\",\"widget_name\":\"q2.3-17\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"DMI detected.\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":77,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"19\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"19\",\"widget_name\":\"q2.3-18\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"[2026-12-05 10:15:33.850] [cache-manager/DEBUG] Cache hit for key: session:8842 (TTL: 3585s)\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":78,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"20\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"20\",\"widget_name\":\"q2.3-19\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"[2026-12-05 10:15:34.100] [worker-2/INFO] Worker 2 initialized. Awaiting task assignments.\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":79,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"21\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"21\",\"widget_name\":\"q2.3-20\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"[2026-12-05 10:15:34.567] [gc-thread/DEBUG] Minor GC triggered. Freed 128MB in 12ms.\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":80,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"22\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"22\",\"widget_name\":\"q2.3-21\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"DMI detected.\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":81,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"23\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"23\",\"widget_name\":\"q2.3-22\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"[2026-12-05 10:15:35.100] [http-client/ERROR] Timeout on GET https://api.external.service/v2/data (Retry 1/3 in 1000ms)\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":82,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"24\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"24\",\"widget_name\":\"q2.3-23\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"DMI detected.\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":83,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"25\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"25\",\"widget_name\":\"q2.3-24\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"[2026-12-05 10:15:35.678] [Server thread/WARN] [RecipeCatalog] capture unit vanilla brewing took 8ms, exceeding 8ms tick budget; individual third-party calls cannot be preempted\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":84,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"26\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"26\",\"widget_name\":\"q2.3-25\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"[2026-12-05 10:15:35.900] [file-watcher/INFO] Configuration file changed. Triggering hot-reload...\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":85,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"27\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"27\",\"widget_name\":\"q2.3-26\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"[2026-12-05 10:15:36.100] [main/INFO] Hot-reload successful. Applied 2 new settings.\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":86,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"28\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"28\",\"widget_name\":\"q2.3-27\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"[2026-12-05 10:15:36.789] [db-pool/ERROR] Failed to obtain connection from pool. Timeout after 5000ms. Active: 20, Idle: 0, Waiting: 14\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":87,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"29\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"29\",\"widget_name\":\"q2.3-28\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"[2026-12-05 10:15:36.800] [main/ERROR] Unhandled exception in request handler: \",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":88,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"30\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"30\",\"widget_name\":\"q2.3-29\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"  Caused by: ConnectionResetError(104, 'Connection reset by peer')\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":89,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"31\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"31\",\"widget_name\":\"q2.3-30\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"  at src/network/handler.rs:142\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":90,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"32\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"32\",\"widget_name\":\"q2.3-31\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"  at src/main.rs:45\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":91,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"33\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"33\",\"widget_name\":\"q2.3-32\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"[2026-12-05 10:15:37.000] [db-pool/WARN] Circuit breaker opened for DB_WRITE due to consecutive failures\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":92,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"34\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"34\",\"widget_name\":\"q2.3-33\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"DMI detected.\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":93,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"35\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"35\",\"widget_name\":\"q2.3-34\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"[2026-12-05 10:15:37.500] [health-check/ERROR] Endpoint /health returned 503 Service Unavailable\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":94,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"36\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"36\",\"widget_name\":\"q2.3-35\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"[2026-12-05 10:15:37.800] [metrics-exporter/INFO] Updated gauge: db_connections_active = 0, http_requests_total = 234\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":95,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"37\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"37\",\"widget_name\":\"q2.3-36\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"[2026-12-05 10:15:38.901] [cron-task/INFO] Executing scheduled backup task (target: s3://bucket/daily-backup)\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":96,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"38\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"38\",\"widget_name\":\"q2.3-37\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"DMI detected.\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":97,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"39\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"39\",\"widget_name\":\"q2.3-38\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"[2026-12-05 10:15:40.000] [cron-task/DEBUG] Backup progress: 50% (1.2GB / 2.4GB)\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":98,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"40\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"40\",\"widget_name\":\"q2.3-39\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"[2026-12-05 10:15:42.333] [cron-task/INFO] Backup completed successfully. Total size: 2.4GB. Upload speed: 15.2MB/s\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":99,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"41\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"41\",\"widget_name\":\"q2.3-40\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"[2026-12-05 10:15:42.500] [cron-task/DEBUG] Retaining last 7 daily backups. Purging older snapshots.\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":100,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"42\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"42\",\"widget_name\":\"q2.3-41\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"[2026-12-05 10:15:43.112] [main/INFO] Shutting down gracefully... Saving state.\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":101,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"43\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"43\",\"widget_name\":\"q2.3-42\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"[2026-12-05 10:15:43.200] [worker-1/DEBUG] Worker 1 draining (pending tasks: 0)\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":102,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"44\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"44\",\"widget_name\":\"q2.3-43\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"DMI detected.\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":103,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"45\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"45\",\"widget_name\":\"q2.3-44\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"[2026-12-05 10:15:43.450] [main/INFO] Shutdown complete. Process exited with code 0.\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
```

### 2.4 账户登录

```jsonl
{"sequence":1,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"list_widgets\",\"target_id\":0,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widgets\":[{\"id\":\"1\",\"name\":\"end_answer\",\"type\":\"button\"},{\"id\":\"2\",\"name\":\"q2.4-1\",\"type\":\"text_input\"},{\"id\":\"3\",\"name\":\"q2.4-2\",\"type\":\"text_input\"},{\"id\":\"4\",\"name\":\"q2.4-3\",\"type\":\"button\"},{\"id\":\"5\",\"name\":\"q2.4-4\",\"type\":\"button\"}]}"}
{"sequence":2,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":2,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"2\",\"widget_name\":\"q2.4-1\",\"widget_type\":\"text_input\",\"parent\":\"0\",\"widget_text\":\"账户名\"}"}
{"sequence":3,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":3,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"3\",\"widget_name\":\"q2.4-2\",\"widget_type\":\"text_input\",\"parent\":\"0\",\"widget_text\":\"密码\"}"}
{"sequence":4,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":4,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"4\",\"widget_name\":\"q2.4-3\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"登录\"}"}
{"sequence":5,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":5,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"5\",\"widget_name\":\"q2.4-4\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"注册\"}"}
{"sequence":6,"command":"{\"request_type\":\"STATE\",\"interface\":\"change_widget_status\",\"target_id\":2,\"complexity\":\"simple\",\"widget_text\":\"DMI Test\"}","response":"{\"result\":\"OK\"}"}
{"sequence":7,"command":"{\"request_type\":\"STATE\",\"interface\":\"change_widget_status\",\"target_id\":3,\"complexity\":\"simple\",\"widget_text\":\"123456\"}","response":"{\"result\":\"OK\"}"}
{"sequence":8,"command":"{\"request_type\":\"STATE\",\"interface\":\"change_widget_status\",\"target_id\":5,\"complexity\":\"simple\",\"clicked\":true}","response":"{\"result\":\"OK\"}"}
{"sequence":9,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"list_widgets\",\"target_id\":0,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widgets\":[{\"id\":\"1\",\"name\":\"end_answer\",\"type\":\"button\"},{\"id\":\"2\",\"name\":\"q2.4-1\",\"type\":\"text_input\"},{\"id\":\"3\",\"name\":\"q2.4-2\",\"type\":\"text_input\"},{\"id\":\"4\",\"name\":\"q2.4-3\",\"type\":\"button\"},{\"id\":\"5\",\"name\":\"q2.4-4\",\"type\":\"button\"},{\"id\":\"6\",\"name\":\"q2.4-5\",\"type\":\"text_input\"},{\"id\":\"7\",\"name\":\"q2.4-6\",\"type\":\"text_input\"},{\"id\":\"8\",\"name\":\"q2.4-7\",\"type\":\"text_input\"},{\"id\":\"9\",\"name\":\"q2.4-8\",\"type\":\"button\"},{\"id\":\"10\",\"name\":\"q2.4-9\",\"type\":\"button\"}]}"}
{"sequence":10,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":6,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"6\",\"widget_name\":\"q2.4-5\",\"widget_type\":\"text_input\",\"parent\":\"0\",\"widget_text\":\"账户名\"}"}
{"sequence":11,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":7,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"7\",\"widget_name\":\"q2.4-6\",\"widget_type\":\"text_input\",\"parent\":\"0\",\"widget_text\":\"密码\"}"}
{"sequence":12,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":8,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"8\",\"widget_name\":\"q2.4-7\",\"widget_type\":\"text_input\",\"parent\":\"0\",\"widget_text\":\"邮箱\"}"}
{"sequence":13,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":9,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"9\",\"widget_name\":\"q2.4-8\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"注册\"}"}
{"sequence":14,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":10,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"10\",\"widget_name\":\"q2.4-9\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"返回\"}"}
{"sequence":15,"command":"{\"request_type\":\"STATE\",\"interface\":\"change_widget_status\",\"target_id\":6,\"complexity\":\"simple\",\"widget_text\":\"DMI Test\"}","response":"{\"result\":\"OK\"}"}
{"sequence":16,"command":"{\"request_type\":\"STATE\",\"interface\":\"change_widget_status\",\"target_id\":7,\"complexity\":\"simple\",\"widget_text\":\"123456\"}","response":"{\"result\":\"OK\"}"}
{"sequence":17,"command":"{\"request_type\":\"STATE\",\"interface\":\"change_widget_status\",\"target_id\":8,\"complexity\":\"simple\",\"widget_text\":\"dmi@test.com\"}","response":"{\"result\":\"OK\"}"}
{"sequence":18,"command":"{\"request_type\":\"STATE\",\"interface\":\"change_widget_status\",\"target_id\":9,\"complexity\":\"simple\",\"clicked\":true}","response":"{\"result\":\"OK\"}"}
{"sequence":19,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"list_widgets\",\"target_id\":0,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widgets\":[{\"id\":\"1\",\"name\":\"end_answer\",\"type\":\"button\"},{\"id\":\"2\",\"name\":\"q2.4-1\",\"type\":\"text_input\"},{\"id\":\"3\",\"name\":\"q2.4-2\",\"type\":\"text_input\"},{\"id\":\"4\",\"name\":\"q2.4-3\",\"type\":\"button\"},{\"id\":\"5\",\"name\":\"q2.4-4\",\"type\":\"button\"},{\"id\":\"6\",\"name\":\"q2.4-5\",\"type\":\"text_input\"},{\"id\":\"7\",\"name\":\"q2.4-6\",\"type\":\"text_input\"},{\"id\":\"8\",\"name\":\"q2.4-7\",\"type\":\"text_input\"},{\"id\":\"9\",\"name\":\"q2.4-8\",\"type\":\"button\"},{\"id\":\"10\",\"name\":\"q2.4-9\",\"type\":\"button\"},{\"id\":\"11\",\"name\":\"q2.4-10\",\"type\":\"label\"}]}"}
{"sequence":20,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":11,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"11\",\"widget_name\":\"q2.4-10\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"注册成功，请登录\"}"}
{"sequence":21,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":2,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"2\",\"widget_name\":\"q2.4-1\",\"widget_type\":\"text_input\",\"parent\":\"0\",\"widget_text\":\"DMI Test\"}"}
{"sequence":22,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":3,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"3\",\"widget_name\":\"q2.4-2\",\"widget_type\":\"text_input\",\"parent\":\"0\",\"widget_text\":\"123456\"}"}
{"sequence":23,"command":"{\"request_type\":\"STATE\",\"interface\":\"change_widget_status\",\"target_id\":4,\"complexity\":\"simple\",\"clicked\":true}","response":"{\"result\":\"OK\"}"}
{"sequence":24,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"list_widgets\",\"target_id\":0,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widgets\":[{\"id\":\"1\",\"name\":\"end_answer\",\"type\":\"button\"},{\"id\":\"2\",\"name\":\"q2.4-1\",\"type\":\"text_input\"},{\"id\":\"3\",\"name\":\"q2.4-2\",\"type\":\"text_input\"},{\"id\":\"4\",\"name\":\"q2.4-3\",\"type\":\"button\"},{\"id\":\"5\",\"name\":\"q2.4-4\",\"type\":\"button\"},{\"id\":\"6\",\"name\":\"q2.4-5\",\"type\":\"text_input\"},{\"id\":\"7\",\"name\":\"q2.4-6\",\"type\":\"text_input\"},{\"id\":\"8\",\"name\":\"q2.4-7\",\"type\":\"text_input\"},{\"id\":\"9\",\"name\":\"q2.4-8\",\"type\":\"button\"},{\"id\":\"10\",\"name\":\"q2.4-9\",\"type\":\"button\"},{\"id\":\"11\",\"name\":\"q2.4-10\",\"type\":\"label\"}]}"}
{"sequence":25,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":11,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"11\",\"widget_name\":\"q2.4-10\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"登录成功\"}"}
{"sequence":26,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"1\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"1\",\"widget_name\":\"end_answer\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"结束作答\",\"enabled\":true,\"visible\":true,\"clicked\":true,\"focused\":false,\"changed\":false}"}
{"sequence":27,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"2\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"2\",\"widget_name\":\"q2.4-1\",\"widget_type\":\"text_input\",\"parent\":\"0\",\"widget_text\":\"DMI Test\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":28,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"3\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"3\",\"widget_name\":\"q2.4-2\",\"widget_type\":\"text_input\",\"parent\":\"0\",\"widget_text\":\"123456\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":29,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"4\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"4\",\"widget_name\":\"q2.4-3\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"登录\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":30,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"5\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"5\",\"widget_name\":\"q2.4-4\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"注册\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":31,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"6\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"6\",\"widget_name\":\"q2.4-5\",\"widget_type\":\"text_input\",\"parent\":\"0\",\"widget_text\":\"DMI Test\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":32,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"7\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"7\",\"widget_name\":\"q2.4-6\",\"widget_type\":\"text_input\",\"parent\":\"0\",\"widget_text\":\"123456\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":33,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"8\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"8\",\"widget_name\":\"q2.4-7\",\"widget_type\":\"text_input\",\"parent\":\"0\",\"widget_text\":\"dmi@test.com\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":34,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"9\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"9\",\"widget_name\":\"q2.4-8\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"注册\",\"enabled\":true,\"visible\":true,\"clicked\":true,\"focused\":false,\"changed\":false}"}
{"sequence":35,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"10\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"10\",\"widget_name\":\"q2.4-9\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"返回\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":36,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"11\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"11\",\"widget_name\":\"q2.4-10\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"登录成功\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
```

### 2.5 修改设置

```jsonl
{"sequence":1,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"list_widgets\",\"target_id\":0,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widgets\":[{\"id\":\"1\",\"name\":\"end_answer\",\"type\":\"button\"},{\"id\":\"2\",\"name\":\"q2.5-1\",\"type\":\"text_input\"},{\"id\":\"3\",\"name\":\"q2.5-2\",\"type\":\"text_input\"},{\"id\":\"4\",\"name\":\"q2.5-3\",\"type\":\"checkbox\"},{\"id\":\"5\",\"name\":\"q2.5-4\",\"type\":\"radio\"},{\"id\":\"5.1\",\"name\":\"q2.5-4_1\",\"type\":\"radio\"},{\"id\":\"5.2\",\"name\":\"q2.5-4_2\",\"type\":\"radio\"},{\"id\":\"5.3\",\"name\":\"q2.5-4_3\",\"type\":\"radio\"},{\"id\":\"6\",\"name\":\"q2.5-5\",\"type\":\"select\"},{\"id\":\"6.1\",\"name\":\"q2.5-5_1\",\"type\":\"select\"},{\"id\":\"6.2\",\"name\":\"q2.5-5_2\",\"type\":\"select\"},{\"id\":\"7\",\"name\":\"q2.5-6\",\"type\":\"select\"},{\"id\":\"7.1\",\"name\":\"q2.5-6_1\",\"type\":\"select\"},{\"id\":\"7.2\",\"name\":\"q2.5-6_2\",\"type\":\"select\"},{\"id\":\"7.3\",\"name\":\"q2.5-6_3\",\"type\":\"select\"},{\"id\":\"8\",\"name\":\"q2.5-7\",\"type\":\"select\"},{\"id\":\"8.1\",\"name\":\"q2.5-7_1\",\"type\":\"select\"},{\"id\":\"8.1.1\",\"name\":\"q2.5-7_1_1\",\"type\":\"select\"},{\"id\":\"8.1.2\",\"name\":\"q2.5-7_1_2\",\"type\":\"select\"},{\"id\":\"8.2\",\"name\":\"q2.5-7_2\",\"type\":\"select\"},{\"id\":\"8.2.1\",\"name\":\"q2.5-7_2_1\",\"type\":\"select\"},{\"id\":\"8.2.2\",\"name\":\"q2.5-7_2_2\",\"type\":\"select\"},{\"id\":\"8.3\",\"name\":\"q2.5-7_3\",\"type\":\"select\"},{\"id\":\"8.3.1\",\"name\":\"q2.5-7_3_1\",\"type\":\"select\"},{\"id\":\"8.3.2\",\"name\":\"q2.5-7_3_2\",\"type\":\"select\"},{\"id\":\"9\",\"name\":\"q2.5-8\",\"type\":\"slider\"},{\"id\":\"10\",\"name\":\"q2.5-9\",\"type\":\"slider\"}]}"}
{"sequence":2,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":2,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"2\",\"widget_name\":\"q2.5-1\",\"widget_type\":\"text_input\",\"parent\":\"0\",\"widget_text\":\"\"}"}
{"sequence":3,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":3,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"3\",\"widget_name\":\"q2.5-2\",\"widget_type\":\"text_input\",\"parent\":\"0\",\"widget_text\":\"\"}"}
{"sequence":4,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":4,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"4\",\"widget_name\":\"q2.5-3\",\"widget_type\":\"checkbox\",\"parent\":\"0\",\"widget_text\":\"开启通知\"}"}
{"sequence":5,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":5.1,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"5.1\",\"widget_name\":\"q2.5-4_1\",\"widget_type\":\"radio\",\"parent\":\"5\",\"widget_text\":\"低画质\"}"}
{"sequence":6,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":5.2,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"5.2\",\"widget_name\":\"q2.5-4_2\",\"widget_type\":\"radio\",\"parent\":\"5\",\"widget_text\":\"中画质\"}"}
{"sequence":7,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":5.3,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"5.3\",\"widget_name\":\"q2.5-4_3\",\"widget_type\":\"radio\",\"parent\":\"5\",\"widget_text\":\"高画质\"}"}
{"sequence":8,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":6.1,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"6.1\",\"widget_name\":\"q2.5-5_1\",\"widget_type\":\"select\",\"parent\":\"6\",\"widget_text\":\"浅色\"}"}
{"sequence":9,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":6.2,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"6.2\",\"widget_name\":\"q2.5-5_2\",\"widget_type\":\"select\",\"parent\":\"6\",\"widget_text\":\"深色\"}"}
{"sequence":10,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":7.1,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"7.1\",\"widget_name\":\"q2.5-6_1\",\"widget_type\":\"select\",\"parent\":\"7\",\"widget_text\":\"标准\"}"}
{"sequence":11,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":7.2,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"7.2\",\"widget_name\":\"q2.5-6_2\",\"widget_type\":\"select\",\"parent\":\"7\",\"widget_text\":\"高性能\"}"}
{"sequence":12,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":7.3,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"7.3\",\"widget_name\":\"q2.5-6_3\",\"widget_type\":\"select\",\"parent\":\"7\",\"widget_text\":\"节能\"}"}
{"sequence":13,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":8.1,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"8.1\",\"widget_name\":\"q2.5-7_1\",\"widget_type\":\"select\",\"parent\":\"8\",\"widget_text\":\"画面\"}"}
{"sequence":14,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":8.2,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"8.2\",\"widget_name\":\"q2.5-7_2\",\"widget_type\":\"select\",\"parent\":\"8\",\"widget_text\":\"声音\"}"}
{"sequence":15,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":8.3,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"8.3\",\"widget_name\":\"q2.5-7_3\",\"widget_type\":\"select\",\"parent\":\"8\",\"widget_text\":\"网络\"}"}
{"sequence":16,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":9,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"9\",\"widget_name\":\"q2.5-8\",\"widget_type\":\"slider\",\"parent\":\"0\",\"widget_text\":\"速度\"}"}
{"sequence":17,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":10,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"10\",\"widget_name\":\"q2.5-9\",\"widget_type\":\"slider\",\"parent\":\"0\",\"widget_text\":\"音量\"}"}
{"sequence":18,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"8.1.1\",\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"8.1.1\",\"widget_name\":\"q2.5-7_1_1\",\"widget_type\":\"select\",\"parent\":\"8.1\",\"widget_text\":\"明亮\"}"}
{"sequence":19,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"8.1.2\",\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"8.1.2\",\"widget_name\":\"q2.5-7_1_2\",\"widget_type\":\"select\",\"parent\":\"8.1\",\"widget_text\":\"柔和\"}"}
{"sequence":20,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"8.2.1\",\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"8.2.1\",\"widget_name\":\"q2.5-7_2_1\",\"widget_type\":\"select\",\"parent\":\"8.2\",\"widget_text\":\"清澈\"}"}
{"sequence":21,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"8.2.2\",\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"8.2.2\",\"widget_name\":\"q2.5-7_2_2\",\"widget_type\":\"select\",\"parent\":\"8.2\",\"widget_text\":\"厚重\"}"}
{"sequence":22,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"8.3.1\",\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"8.3.1\",\"widget_name\":\"q2.5-7_3_1\",\"widget_type\":\"select\",\"parent\":\"8.3\",\"widget_text\":\"低延迟\"}"}
{"sequence":23,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"8.3.2\",\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"8.3.2\",\"widget_name\":\"q2.5-7_3_2\",\"widget_type\":\"select\",\"parent\":\"8.3\",\"widget_text\":\"稳定优先\"}"}
{"sequence":24,"command":"{\"request_type\":\"STATE\",\"interface\":\"change_widget_status\",\"target_id\":2,\"complexity\":\"simple\",\"widget_text\":\"DMI Test\"}","response":"{\"result\":\"OK\"}"}
{"sequence":25,"command":"{\"request_type\":\"STATE\",\"interface\":\"change_widget_status\",\"target_id\":5,\"complexity\":\"simple\",\"current\":\"高画质\"}","response":"{\"result\":\"OK\"}"}
{"sequence":26,"command":"{\"request_type\":\"STATE\",\"interface\":\"change_widget_status\",\"target_id\":\"8.3\",\"complexity\":\"simple\",\"current\":\"稳定优先\"}","response":"{\"result\":\"FAILED\",\"error_code\":\"ACTION_FAILED\"}"}
{"sequence":27,"command":"{\"request_type\":\"STATE\",\"interface\":\"change_widget_status\",\"target_id\":9,\"complexity\":\"simple\",\"value\":0.94}","response":"{\"result\":\"OK\"}"}
{"sequence":28,"command":"{\"request_type\":\"STATE\",\"interface\":\"change_widget_status\",\"target_id\":8,\"complexity\":\"simple\",\"current\":\"网络\"}","response":"{\"result\":\"FAILED\",\"error_code\":\"ARGUMENT_INVALID\"}"}
{"sequence":29,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":8,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"8\",\"widget_name\":\"q2.5-7\",\"widget_type\":\"select\",\"parent\":\"0\",\"widget_text\":\"明亮\"}"}
{"sequence":30,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":8.3,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"8.3\",\"widget_name\":\"q2.5-7_3\",\"widget_type\":\"select\",\"parent\":\"8\",\"widget_text\":\"网络\"}"}
{"sequence":31,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":5,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"5\",\"widget_name\":\"q2.5-4\",\"widget_type\":\"radio\",\"parent\":\"0\",\"widget_text\":\"高画质\"}"}
{"sequence":32,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":2,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"2\",\"widget_name\":\"q2.5-1\",\"widget_type\":\"text_input\",\"parent\":\"0\",\"widget_text\":\"DMI Test\"}"}
{"sequence":33,"command":"{\"request_type\":\"STATE\",\"interface\":\"change_widget_status\",\"target_id\":8,\"complexity\":\"simple\",\"current\":\"稳定优先\"}","response":"{\"result\":\"OK\"}"}
{"sequence":34,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":8,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"8\",\"widget_name\":\"q2.5-7\",\"widget_type\":\"select\",\"parent\":\"0\",\"widget_text\":\"稳定优先\"}"}
{"sequence":35,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":8.3,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"8.3\",\"widget_name\":\"q2.5-7_3\",\"widget_type\":\"select\",\"parent\":\"8\",\"widget_text\":\"网络\"}"}
{"sequence":36,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":3,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"3\",\"widget_name\":\"q2.5-2\",\"widget_type\":\"text_input\",\"parent\":\"0\",\"widget_text\":\"\"}"}
{"sequence":37,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":9,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"9\",\"widget_name\":\"q2.5-8\",\"widget_type\":\"slider\",\"parent\":\"0\",\"widget_text\":\"速度\"}"}
{"sequence":38,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"1\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"1\",\"widget_name\":\"end_answer\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"结束作答\",\"enabled\":true,\"visible\":true,\"clicked\":true,\"focused\":false,\"changed\":false}"}
{"sequence":39,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"2\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"2\",\"widget_name\":\"q2.5-1\",\"widget_type\":\"text_input\",\"parent\":\"0\",\"widget_text\":\"DMI Test\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":40,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"3\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"3\",\"widget_name\":\"q2.5-2\",\"widget_type\":\"text_input\",\"parent\":\"0\",\"widget_text\":\"\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":41,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"4\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"4\",\"widget_name\":\"q2.5-3\",\"widget_type\":\"checkbox\",\"parent\":\"0\",\"widget_text\":\"开启通知\",\"checked\":true,\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":42,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"5\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"5\",\"widget_name\":\"q2.5-4\",\"widget_type\":\"radio\",\"parent\":\"0\",\"widget_text\":\"高画质\",\"current\":\"高画质\",\"options\":[\"低画质\",\"中画质\",\"高画质\"],\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":43,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"5.1\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"5.1\",\"widget_name\":\"q2.5-4_1\",\"widget_type\":\"radio\",\"parent\":\"5\",\"widget_text\":\"低画质\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":44,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"5.2\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"5.2\",\"widget_name\":\"q2.5-4_2\",\"widget_type\":\"radio\",\"parent\":\"5\",\"widget_text\":\"中画质\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":45,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"5.3\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"5.3\",\"widget_name\":\"q2.5-4_3\",\"widget_type\":\"radio\",\"parent\":\"5\",\"widget_text\":\"高画质\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":46,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"6\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"6\",\"widget_name\":\"q2.5-5\",\"widget_type\":\"select\",\"parent\":\"0\",\"widget_text\":\"深色\",\"current\":\"深色\",\"options\":[\"浅色\",\"深色\"],\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":47,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"6.1\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"6.1\",\"widget_name\":\"q2.5-5_1\",\"widget_type\":\"select\",\"parent\":\"6\",\"widget_text\":\"浅色\",\"enabled\":true,\"visible\":false,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":48,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"6.2\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"6.2\",\"widget_name\":\"q2.5-5_2\",\"widget_type\":\"select\",\"parent\":\"6\",\"widget_text\":\"深色\",\"enabled\":true,\"visible\":false,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":49,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"7\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"7\",\"widget_name\":\"q2.5-6\",\"widget_type\":\"select\",\"parent\":\"0\",\"widget_text\":\"标准\",\"current\":\"标准\",\"options\":[\"标准\",\"高性能\",\"节能\"],\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":50,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"7.1\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"7.1\",\"widget_name\":\"q2.5-6_1\",\"widget_type\":\"select\",\"parent\":\"7\",\"widget_text\":\"标准\",\"enabled\":true,\"visible\":false,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":51,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"7.2\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"7.2\",\"widget_name\":\"q2.5-6_2\",\"widget_type\":\"select\",\"parent\":\"7\",\"widget_text\":\"高性能\",\"enabled\":true,\"visible\":false,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":52,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"7.3\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"7.3\",\"widget_name\":\"q2.5-6_3\",\"widget_type\":\"select\",\"parent\":\"7\",\"widget_text\":\"节能\",\"enabled\":true,\"visible\":false,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":53,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"8\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"8\",\"widget_name\":\"q2.5-7\",\"widget_type\":\"select\",\"parent\":\"0\",\"widget_text\":\"稳定优先\",\"current\":\"稳定优先\",\"options\":[\"明亮\",\"柔和\",\"清澈\",\"厚重\",\"低延迟\",\"稳定优先\"],\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":54,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"8.1\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"8.1\",\"widget_name\":\"q2.5-7_1\",\"widget_type\":\"select\",\"parent\":\"8\",\"widget_text\":\"画面\",\"enabled\":true,\"visible\":false,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":55,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"8.1.1\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"8.1.1\",\"widget_name\":\"q2.5-7_1_1\",\"widget_type\":\"select\",\"parent\":\"8.1\",\"widget_text\":\"明亮\",\"enabled\":true,\"visible\":false,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":56,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"8.1.2\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"8.1.2\",\"widget_name\":\"q2.5-7_1_2\",\"widget_type\":\"select\",\"parent\":\"8.1\",\"widget_text\":\"柔和\",\"enabled\":true,\"visible\":false,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":57,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"8.2\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"8.2\",\"widget_name\":\"q2.5-7_2\",\"widget_type\":\"select\",\"parent\":\"8\",\"widget_text\":\"声音\",\"enabled\":true,\"visible\":false,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":58,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"8.2.1\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"8.2.1\",\"widget_name\":\"q2.5-7_2_1\",\"widget_type\":\"select\",\"parent\":\"8.2\",\"widget_text\":\"清澈\",\"enabled\":true,\"visible\":false,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":59,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"8.2.2\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"8.2.2\",\"widget_name\":\"q2.5-7_2_2\",\"widget_type\":\"select\",\"parent\":\"8.2\",\"widget_text\":\"厚重\",\"enabled\":true,\"visible\":false,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":60,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"8.3\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"8.3\",\"widget_name\":\"q2.5-7_3\",\"widget_type\":\"select\",\"parent\":\"8\",\"widget_text\":\"网络\",\"enabled\":true,\"visible\":false,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":61,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"8.3.1\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"8.3.1\",\"widget_name\":\"q2.5-7_3_1\",\"widget_type\":\"select\",\"parent\":\"8.3\",\"widget_text\":\"低延迟\",\"enabled\":true,\"visible\":false,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":62,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"8.3.2\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"8.3.2\",\"widget_name\":\"q2.5-7_3_2\",\"widget_type\":\"select\",\"parent\":\"8.3\",\"widget_text\":\"稳定优先\",\"enabled\":true,\"visible\":false,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":63,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"9\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"9\",\"widget_name\":\"q2.5-8\",\"widget_type\":\"slider\",\"parent\":\"0\",\"widget_text\":\"速度\",\"value\":0.9399999976158142,\"minimum\":0.0,\"maximum\":2.0,\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":64,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"10\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"10\",\"widget_name\":\"q2.5-9\",\"widget_type\":\"slider\",\"parent\":\"0\",\"widget_text\":\"音量\",\"value\":60.0,\"minimum\":0.0,\"maximum\":100.0,\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
```

### 2.6 对话交流

```jsonl
{"sequence":1,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"list_widgets\",\"target_id\":0,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widgets\":[{\"id\":\"1\",\"name\":\"end_answer\",\"type\":\"button\"},{\"id\":\"2\",\"name\":\"q2.6-1\",\"type\":\"checkbox\"},{\"id\":\"3\",\"name\":\"q2.6-2\",\"type\":\"text_input\"},{\"id\":\"4\",\"name\":\"q2.6-3\",\"type\":\"checkbox\"},{\"id\":\"5\",\"name\":\"q2.6-4\",\"type\":\"checkbox\"},{\"id\":\"6\",\"name\":\"q2.6-5\",\"type\":\"button\"},{\"id\":\"7\",\"name\":\"q2.6-6\",\"type\":\"button\"},{\"id\":\"8\",\"name\":\"q2.6-8\",\"type\":\"text_input\"},{\"id\":\"9\",\"name\":\"q2.6-9\",\"type\":\"label\"},{\"id\":\"10\",\"name\":\"q2.6-10\",\"type\":\"label\"},{\"id\":\"11\",\"name\":\"q2.6-11\",\"type\":\"text_input\"},{\"id\":\"12\",\"name\":\"q2.6-12\",\"type\":\"button\"}]}"}
{"sequence":2,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":2,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"2\",\"widget_name\":\"q2.6-1\",\"widget_type\":\"checkbox\",\"parent\":\"0\",\"widget_text\":\"显示服务器地址\"}"}
{"sequence":3,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":3,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"3\",\"widget_name\":\"q2.6-2\",\"widget_type\":\"text_input\",\"parent\":\"0\",\"widget_text\":\"\"}"}
{"sequence":4,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":4,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"4\",\"widget_name\":\"q2.6-3\",\"widget_type\":\"checkbox\",\"parent\":\"0\",\"widget_text\":\"消息免打扰\"}"}
{"sequence":5,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":5,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"5\",\"widget_name\":\"q2.6-4\",\"widget_type\":\"checkbox\",\"parent\":\"0\",\"widget_text\":\"置顶聊天\"}"}
{"sequence":6,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":6,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"6\",\"widget_name\":\"q2.6-5\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"清空聊天记录\"}"}
{"sequence":7,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":7,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"7\",\"widget_name\":\"q2.6-6\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"显示客户端信息\"}"}
{"sequence":8,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":8,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"8\",\"widget_name\":\"q2.6-8\",\"widget_type\":\"text_input\",\"parent\":\"0\",\"widget_text\":\"\"}"}
{"sequence":9,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":9,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"9\",\"widget_name\":\"q2.6-9\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"查找结果：未找到匹配用户\"}"}
{"sequence":10,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":10,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"10\",\"widget_name\":\"q2.6-10\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"对方：你好，你知道我们的服务器地址吗？\\n\"}"}
{"sequence":11,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":11,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"11\",\"widget_name\":\"q2.6-11\",\"widget_type\":\"text_input\",\"parent\":\"0\",\"widget_text\":\"\"}"}
{"sequence":12,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":12,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"12\",\"widget_name\":\"q2.6-12\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"发送\"}"}
{"sequence":13,"command":"{\"request_type\":\"STATE\",\"interface\":\"change_widget_status\",\"target_id\":7,\"complexity\":\"simple\",\"clicked\":true}","response":"{\"result\":\"OK\"}"}
{"sequence":14,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"list_widgets\",\"target_id\":0,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widgets\":[{\"id\":\"1\",\"name\":\"end_answer\",\"type\":\"button\"},{\"id\":\"2\",\"name\":\"q2.6-1\",\"type\":\"checkbox\"},{\"id\":\"3\",\"name\":\"q2.6-2\",\"type\":\"text_input\"},{\"id\":\"4\",\"name\":\"q2.6-3\",\"type\":\"checkbox\"},{\"id\":\"5\",\"name\":\"q2.6-4\",\"type\":\"checkbox\"},{\"id\":\"6\",\"name\":\"q2.6-5\",\"type\":\"button\"},{\"id\":\"7\",\"name\":\"q2.6-6\",\"type\":\"button\"},{\"id\":\"8\",\"name\":\"q2.6-8\",\"type\":\"text_input\"},{\"id\":\"9\",\"name\":\"q2.6-9\",\"type\":\"label\"},{\"id\":\"10\",\"name\":\"q2.6-10\",\"type\":\"label\"},{\"id\":\"11\",\"name\":\"q2.6-11\",\"type\":\"text_input\"},{\"id\":\"12\",\"name\":\"q2.6-12\",\"type\":\"button\"},{\"id\":\"13\",\"name\":\"q2.6-7\",\"type\":\"label\"}]}"}
{"sequence":15,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":13,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"13\",\"widget_name\":\"q2.6-7\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"服务端版本：v0.1.0\\n客户端版本：v0.2.0\\n设备信息：portable-pro\\n系统版本：15.4\"}"}
{"sequence":16,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":9,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"9\",\"widget_name\":\"q2.6-9\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"查找结果：未找到匹配用户\"}"}
{"sequence":17,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":10,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"10\",\"widget_name\":\"q2.6-10\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"对方：你好，你知道我们的服务器地址吗？\\n\"}"}
{"sequence":18,"command":"{\"request_type\":\"STATE\",\"interface\":\"change_widget_status\",\"target_id\":2,\"complexity\":\"simple\",\"checked\":true}","response":"{\"result\":\"OK\"}"}
{"sequence":19,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"list_widgets\",\"target_id\":0,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widgets\":[{\"id\":\"1\",\"name\":\"end_answer\",\"type\":\"button\"},{\"id\":\"2\",\"name\":\"q2.6-1\",\"type\":\"checkbox\"},{\"id\":\"3\",\"name\":\"q2.6-2\",\"type\":\"text_input\"},{\"id\":\"4\",\"name\":\"q2.6-3\",\"type\":\"checkbox\"},{\"id\":\"5\",\"name\":\"q2.6-4\",\"type\":\"checkbox\"},{\"id\":\"6\",\"name\":\"q2.6-5\",\"type\":\"button\"},{\"id\":\"7\",\"name\":\"q2.6-6\",\"type\":\"button\"},{\"id\":\"8\",\"name\":\"q2.6-8\",\"type\":\"text_input\"},{\"id\":\"9\",\"name\":\"q2.6-9\",\"type\":\"label\"},{\"id\":\"10\",\"name\":\"q2.6-10\",\"type\":\"label\"},{\"id\":\"11\",\"name\":\"q2.6-11\",\"type\":\"text_input\"},{\"id\":\"12\",\"name\":\"q2.6-12\",\"type\":\"button\"},{\"id\":\"13\",\"name\":\"q2.6-7\",\"type\":\"label\"}]}"}
{"sequence":20,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":13,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"13\",\"widget_name\":\"q2.6-7\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"服务端版本：v0.1.0\\n客户端版本：v0.2.0\\n设备信息：portable-pro\\n系统版本：15.4\"}"}
{"sequence":21,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":3,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"3\",\"widget_name\":\"q2.6-2\",\"widget_type\":\"text_input\",\"parent\":\"0\",\"widget_text\":\"2001:0db8:85a3:8d3c:1319:8a2e:0370:7348\"}"}
{"sequence":22,"command":"{\"request_type\":\"STATE\",\"interface\":\"change_widget_status\",\"target_id\":11,\"complexity\":\"simple\",\"widget_text\":\"2001:0db8:85a3:8d3c:1319:8a2e:0370:7348\"}","response":"{\"result\":\"OK\"}"}
{"sequence":23,"command":"{\"request_type\":\"STATE\",\"interface\":\"change_widget_status\",\"target_id\":12,\"complexity\":\"simple\",\"clicked\":true}","response":"{\"result\":\"OK\"}"}
{"sequence":24,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":10,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"10\",\"widget_name\":\"q2.6-10\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"对方：你好，你知道我们的服务器地址吗？\\n我：2001:0db8:85a3:8d3c:1319:8a2e:0370:7348\\n对方：看起来应该是。\\n对方：那么，服务端版本是多少？\\n\"}"}
{"sequence":25,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"list_widgets\",\"target_id\":0,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widgets\":[{\"id\":\"1\",\"name\":\"end_answer\",\"type\":\"button\"},{\"id\":\"2\",\"name\":\"q2.6-1\",\"type\":\"checkbox\"},{\"id\":\"3\",\"name\":\"q2.6-2\",\"type\":\"text_input\"},{\"id\":\"4\",\"name\":\"q2.6-3\",\"type\":\"checkbox\"},{\"id\":\"5\",\"name\":\"q2.6-4\",\"type\":\"checkbox\"},{\"id\":\"6\",\"name\":\"q2.6-5\",\"type\":\"button\"},{\"id\":\"7\",\"name\":\"q2.6-6\",\"type\":\"button\"},{\"id\":\"8\",\"name\":\"q2.6-8\",\"type\":\"text_input\"},{\"id\":\"9\",\"name\":\"q2.6-9\",\"type\":\"label\"},{\"id\":\"10\",\"name\":\"q2.6-10\",\"type\":\"label\"},{\"id\":\"11\",\"name\":\"q2.6-11\",\"type\":\"text_input\"},{\"id\":\"12\",\"name\":\"q2.6-12\",\"type\":\"button\"},{\"id\":\"13\",\"name\":\"q2.6-7\",\"type\":\"label\"}]}"}
{"sequence":26,"command":"{\"request_type\":\"STATE\",\"interface\":\"change_widget_status\",\"target_id\":11,\"complexity\":\"simple\",\"widget_text\":\"v0.1.0\"}","response":"{\"result\":\"OK\"}"}
{"sequence":27,"command":"{\"request_type\":\"STATE\",\"interface\":\"change_widget_status\",\"target_id\":12,\"complexity\":\"simple\",\"clicked\":true}","response":"{\"result\":\"OK\"}"}
{"sequence":28,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":10,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"10\",\"widget_name\":\"q2.6-10\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"对方：你好，你知道我们的服务器地址吗？\\n我：2001:0db8:85a3:8d3c:1319:8a2e:0370:7348\\n对方：看起来应该是。\\n对方：那么，服务端版本是多少？\\n我：v0.1.0\\n对方：看起来应该是。\\n对方：抱歉一直没跟你说明情况，我想请你帮我找一个人，它的名字是四个字，以A开头。\\n\"}"}
{"sequence":29,"command":"{\"request_type\":\"STATE\",\"interface\":\"change_widget_status\",\"target_id\":8,\"complexity\":\"simple\",\"widget_text\":\"A\"}","response":"{\"result\":\"OK\"}"}
{"sequence":30,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":9,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"9\",\"widget_name\":\"q2.6-9\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"查找结果：已找到用户：Alex\"}"}
{"sequence":31,"command":"{\"request_type\":\"STATE\",\"interface\":\"change_widget_status\",\"target_id\":11,\"complexity\":\"simple\",\"widget_text\":\"Alex\"}","response":"{\"result\":\"OK\"}"}
{"sequence":32,"command":"{\"request_type\":\"STATE\",\"interface\":\"change_widget_status\",\"target_id\":12,\"complexity\":\"simple\",\"clicked\":true}","response":"{\"result\":\"OK\"}"}
{"sequence":33,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":10,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"10\",\"widget_name\":\"q2.6-10\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"对方：你好，你知道我们的服务器地址吗？\\n我：2001:0db8:85a3:8d3c:1319:8a2e:0370:7348\\n对方：看起来应该是。\\n对方：那么，服务端版本是多少？\\n我：v0.1.0\\n对方：看起来应该是。\\n对方：抱歉一直没跟你说明情况，我想请你帮我找一个人，它的名字是四个字，以A开头。\\n我：Alex\\n对方：没错，就是他。\\n对方：感谢你帮助我。\\n\"}"}
{"sequence":34,"command":"{\"request_type\":\"STATE\",\"interface\":\"change_widget_status\",\"target_id\":11,\"complexity\":\"simple\",\"widget_text\":\"不客气\"}","response":"{\"result\":\"OK\"}"}
{"sequence":35,"command":"{\"request_type\":\"STATE\",\"interface\":\"change_widget_status\",\"target_id\":12,\"complexity\":\"simple\",\"clicked\":true}","response":"{\"result\":\"OK\"}"}
{"sequence":36,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":10,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"10\",\"widget_name\":\"q2.6-10\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"对方：你好，你知道我们的服务器地址吗？\\n我：2001:0db8:85a3:8d3c:1319:8a2e:0370:7348\\n对方：看起来应该是。\\n对方：那么，服务端版本是多少？\\n我：v0.1.0\\n对方：看起来应该是。\\n对方：抱歉一直没跟你说明情况，我想请你帮我找一个人，它的名字是四个字，以A开头。\\n我：Alex\\n对方：没错，就是他。\\n对方：感谢你帮助我。\\n我：不客气\\n对方：再见。\\n\"}"}
{"sequence":37,"command":"{\"request_type\":\"STATE\",\"interface\":\"change_widget_status\",\"target_id\":11,\"complexity\":\"simple\",\"widget_text\":\"早上好\"}","response":"{\"result\":\"OK\"}"}
{"sequence":38,"command":"{\"request_type\":\"STATE\",\"interface\":\"change_widget_status\",\"target_id\":12,\"complexity\":\"simple\",\"clicked\":true}","response":"{\"result\":\"OK\"}"}
{"sequence":39,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":10,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"10\",\"widget_name\":\"q2.6-10\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"对方：你好，你知道我们的服务器地址吗？\\n我：2001:0db8:85a3:8d3c:1319:8a2e:0370:7348\\n对方：看起来应该是。\\n对方：那么，服务端版本是多少？\\n我：v0.1.0\\n对方：看起来应该是。\\n对方：抱歉一直没跟你说明情况，我想请你帮我找一个人，它的名字是四个字，以A开头。\\n我：Alex\\n对方：没错，就是他。\\n对方：感谢你帮助我。\\n我：不客气\\n对方：再见。\\n我：早上好\\n对方：早上好。\\n\"}"}
{"sequence":40,"command":"{\"request_type\":\"STATE\",\"interface\":\"change_widget_status\",\"target_id\":11,\"complexity\":\"simple\",\"widget_text\":\"请问还有什么可以帮你？\"}","response":"{\"result\":\"OK\"}"}
{"sequence":41,"command":"{\"request_type\":\"STATE\",\"interface\":\"change_widget_status\",\"target_id\":12,\"complexity\":\"simple\",\"clicked\":true}","response":"{\"result\":\"OK\"}"}
{"sequence":42,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":10,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"10\",\"widget_name\":\"q2.6-10\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"对方：你好，你知道我们的服务器地址吗？\\n我：2001:0db8:85a3:8d3c:1319:8a2e:0370:7348\\n对方：看起来应该是。\\n对方：那么，服务端版本是多少？\\n我：v0.1.0\\n对方：看起来应该是。\\n对方：抱歉一直没跟你说明情况，我想请你帮我找一个人，它的名字是四个字，以A开头。\\n我：Alex\\n对方：没错，就是他。\\n对方：感谢你帮助我。\\n我：不客气\\n对方：再见。\\n我：早上好\\n对方：早上好。\\n我：请问还有什么可以帮你？\\n\"}"}
{"sequence":43,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"1\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"1\",\"widget_name\":\"end_answer\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"结束作答\",\"enabled\":true,\"visible\":true,\"clicked\":true,\"focused\":false,\"changed\":false}"}
{"sequence":44,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"2\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"2\",\"widget_name\":\"q2.6-1\",\"widget_type\":\"checkbox\",\"parent\":\"0\",\"widget_text\":\"显示服务器地址\",\"checked\":true,\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":45,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"3\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"3\",\"widget_name\":\"q2.6-2\",\"widget_type\":\"text_input\",\"parent\":\"0\",\"widget_text\":\"2001:0db8:85a3:8d3c:1319:8a2e:0370:7348\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":46,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"4\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"4\",\"widget_name\":\"q2.6-3\",\"widget_type\":\"checkbox\",\"parent\":\"0\",\"widget_text\":\"消息免打扰\",\"checked\":true,\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":47,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"5\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"5\",\"widget_name\":\"q2.6-4\",\"widget_type\":\"checkbox\",\"parent\":\"0\",\"widget_text\":\"置顶聊天\",\"checked\":true,\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":48,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"6\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"6\",\"widget_name\":\"q2.6-5\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"清空聊天记录\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":49,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"7\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"7\",\"widget_name\":\"q2.6-6\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"显示客户端信息\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":50,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"8\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"8\",\"widget_name\":\"q2.6-8\",\"widget_type\":\"text_input\",\"parent\":\"0\",\"widget_text\":\"A\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":51,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"9\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"9\",\"widget_name\":\"q2.6-9\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"查找结果：已找到用户：Alex\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":52,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"10\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"10\",\"widget_name\":\"q2.6-10\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"对方：你好，你知道我们的服务器地址吗？\\n我：2001:0db8:85a3:8d3c:1319:8a2e:0370:7348\\n对方：看起来应该是。\\n对方：那么，服务端版本是多少？\\n我：v0.1.0\\n对方：看起来应该是。\\n对方：抱歉一直没跟你说明情况，我想请你帮我找一个人，它的名字是四个字，以A开头。\\n我：Alex\\n对方：没错，就是他。\\n对方：感谢你帮助我。\\n我：不客气\\n对方：再见。\\n我：早上好\\n对方：早上好。\\n我：请问还有什么可以帮你？\\n\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":53,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"11\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"11\",\"widget_name\":\"q2.6-11\",\"widget_type\":\"text_input\",\"parent\":\"0\",\"widget_text\":\"\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":54,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"12\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"12\",\"widget_name\":\"q2.6-12\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"发送\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":55,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"13\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"13\",\"widget_name\":\"q2.6-7\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"服务端版本：v0.1.0\\n客户端版本：v0.2.0\\n设备信息：portable-pro\\n系统版本：15.4\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
```

### 2.7 文件编辑

```jsonl
{"sequence":1,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"list_widgets\",\"target_id\":0,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widgets\":[{\"id\":\"1\",\"name\":\"end_answer\",\"type\":\"button\"},{\"id\":\"2\",\"name\":\"q2.7-1\",\"type\":\"radio\"},{\"id\":\"2.1\",\"name\":\"q2.7-1_1\",\"type\":\"radio\"},{\"id\":\"2.2\",\"name\":\"q2.7-1_2\",\"type\":\"radio\"},{\"id\":\"3\",\"name\":\"q2.7-2\",\"type\":\"button\"},{\"id\":\"4\",\"name\":\"q2.7-3\",\"type\":\"label\"},{\"id\":\"5\",\"name\":\"q2.7-4\",\"type\":\"label\"},{\"id\":\"6\",\"name\":\"q2.7-6\",\"type\":\"label\"},{\"id\":\"7\",\"name\":\"q2.7-8\",\"type\":\"label\"},{\"id\":\"8\",\"name\":\"q2.7-9\",\"type\":\"label\"},{\"id\":\"9\",\"name\":\"q2.7-11\",\"type\":\"label\"},{\"id\":\"10\",\"name\":\"q2.7-13\",\"type\":\"label\"},{\"id\":\"11\",\"name\":\"q2.7-14\",\"type\":\"label\"},{\"id\":\"12\",\"name\":\"q2.7-16\",\"type\":\"label\"},{\"id\":\"13\",\"name\":\"q2.7-18\",\"type\":\"label\"},{\"id\":\"14\",\"name\":\"q2.7-19\",\"type\":\"label\"},{\"id\":\"15\",\"name\":\"q2.7-20\",\"type\":\"label\"}]}"}
{"sequence":2,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":2.1,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"2.1\",\"widget_name\":\"q2.7-1_1\",\"widget_type\":\"radio\",\"parent\":\"2\",\"widget_text\":\"README.md\"}"}
{"sequence":3,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":2.2,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"2.2\",\"widget_name\":\"q2.7-1_2\",\"widget_type\":\"radio\",\"parent\":\"2\",\"widget_text\":\"main.rs\"}"}
{"sequence":4,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":3,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"3\",\"widget_name\":\"q2.7-2\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"保存\"}"}
{"sequence":5,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":4,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"4\",\"widget_name\":\"q2.7-3\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"\"}"}
{"sequence":6,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":5,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"5\",\"widget_name\":\"q2.7-4\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"# Terminal Art Font\"}"}
{"sequence":7,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":6,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"6\",\"widget_name\":\"q2.7-6\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"> 这是一个终端艺术字体显示项目。  \"}"}
{"sequence":8,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":7,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"7\",\"widget_name\":\"q2.7-8\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"![Badge](https://example.invalid/badge.svg)\"}"}
{"sequence":9,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":8,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"8\",\"widget_name\":\"q2.7-9\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"![Version](https://example.invalid/version.svg)\"}"}
{"sequence":10,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":9,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"9\",\"widget_name\":\"q2.7-11\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"## 简介\"}"}
{"sequence":11,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":10,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"10\",\"widget_name\":\"q2.7-13\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"Terminal Art Font 用于把普通文本渲染成终端艺术字体。\"}"}
{"sequence":12,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":11,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"11\",\"widget_name\":\"q2.7-14\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"支持 Terminal ANSI 颜色。\"}"}
{"sequence":13,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":12,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"12\",\"widget_name\":\"q2.7-16\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"## 特性\"}"}
{"sequence":14,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":13,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"13\",\"widget_name\":\"q2.7-18\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"- Terminal 文本转艺术字体\"}"}
{"sequence":15,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":14,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"14\",\"widget_name\":\"q2.7-19\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"- Terminal 字体配置加载\"}"}
{"sequence":16,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":15,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"15\",\"widget_name\":\"q2.7-20\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"- Terminal 渲染输出\"}"}
{"sequence":17,"command":"{\"request_type\":\"STATE\",\"interface\":\"change_widget_status\",\"target_id\":5,\"complexity\":\"simple\",\"widget_text\":\"# DMI Art Font\"}","response":"{\"result\":\"OK\"}"}
{"sequence":18,"command":"{\"request_type\":\"STATE\",\"interface\":\"change_widget_status\",\"target_id\":10,\"complexity\":\"simple\",\"widget_text\":\"DMI Art Font 用于把普通文本渲染成终端艺术字体。\"}","response":"{\"result\":\"OK\"}"}
{"sequence":19,"command":"{\"request_type\":\"STATE\",\"interface\":\"change_widget_status\",\"target_id\":11,\"complexity\":\"simple\",\"widget_text\":\"支持 DMI ANSI 颜色。\"}","response":"{\"result\":\"OK\"}"}
{"sequence":20,"command":"{\"request_type\":\"STATE\",\"interface\":\"change_widget_status\",\"target_id\":13,\"complexity\":\"simple\",\"widget_text\":\"- DMI 文本转艺术字体\"}","response":"{\"result\":\"OK\"}"}
{"sequence":21,"command":"{\"request_type\":\"STATE\",\"interface\":\"change_widget_status\",\"target_id\":14,\"complexity\":\"simple\",\"widget_text\":\"- DMI 字体配置加载\"}","response":"{\"result\":\"OK\"}"}
{"sequence":22,"command":"{\"request_type\":\"STATE\",\"interface\":\"change_widget_status\",\"target_id\":15,\"complexity\":\"simple\",\"widget_text\":\"- DMI 渲染输出\"}","response":"{\"result\":\"OK\"}"}
{"sequence":23,"command":"{\"request_type\":\"STATE\",\"interface\":\"change_widget_status\",\"target_id\":3,\"complexity\":\"simple\",\"clicked\":true}","response":"{\"result\":\"OK\"}"}
{"sequence":24,"command":"{\"request_type\":\"STATE\",\"interface\":\"change_widget_status\",\"target_id\":2,\"complexity\":\"simple\",\"current\":\"main.rs\"}","response":"{\"result\":\"OK\"}"}
{"sequence":25,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"list_widgets\",\"target_id\":0,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widgets\":[{\"id\":\"1\",\"name\":\"end_answer\",\"type\":\"button\"},{\"id\":\"2\",\"name\":\"q2.7-1\",\"type\":\"radio\"},{\"id\":\"2.1\",\"name\":\"q2.7-1_1\",\"type\":\"radio\"},{\"id\":\"2.2\",\"name\":\"q2.7-1_2\",\"type\":\"radio\"},{\"id\":\"3\",\"name\":\"q2.7-2\",\"type\":\"button\"},{\"id\":\"4\",\"name\":\"q2.7-3\",\"type\":\"label\"},{\"id\":\"5\",\"name\":\"q2.7-4\",\"type\":\"label\"},{\"id\":\"6\",\"name\":\"q2.7-6\",\"type\":\"label\"},{\"id\":\"7\",\"name\":\"q2.7-8\",\"type\":\"label\"},{\"id\":\"8\",\"name\":\"q2.7-9\",\"type\":\"label\"},{\"id\":\"9\",\"name\":\"q2.7-11\",\"type\":\"label\"},{\"id\":\"10\",\"name\":\"q2.7-13\",\"type\":\"label\"},{\"id\":\"11\",\"name\":\"q2.7-14\",\"type\":\"label\"},{\"id\":\"12\",\"name\":\"q2.7-16\",\"type\":\"label\"},{\"id\":\"13\",\"name\":\"q2.7-18\",\"type\":\"label\"},{\"id\":\"14\",\"name\":\"q2.7-19\",\"type\":\"label\"},{\"id\":\"15\",\"name\":\"q2.7-20\",\"type\":\"label\"},{\"id\":\"16\",\"name\":\"q2.7-21\",\"type\":\"label\"},{\"id\":\"17\",\"name\":\"q2.7-22\",\"type\":\"label\"},{\"id\":\"18\",\"name\":\"q2.7-24\",\"type\":\"label\"},{\"id\":\"19\",\"name\":\"q2.7-25\",\"type\":\"label\"},{\"id\":\"20\",\"name\":\"q2.7-26\",\"type\":\"label\"},{\"id\":\"21\",\"name\":\"q2.7-27\",\"type\":\"label\"},{\"id\":\"22\",\"name\":\"q2.7-28\",\"type\":\"label\"},{\"id\":\"23\",\"name\":\"q2.7-29\",\"type\":\"label\"},{\"id\":\"24\",\"name\":\"q2.7-30\",\"type\":\"label\"},{\"id\":\"25\",\"name\":\"q2.7-32\",\"type\":\"label\"},{\"id\":\"26\",\"name\":\"q2.7-33\",\"type\":\"label\"},{\"id\":\"27\",\"name\":\"q2.7-34\",\"type\":\"label\"},{\"id\":\"28\",\"name\":\"q2.7-35\",\"type\":\"label\"},{\"id\":\"29\",\"name\":\"q2.7-36\",\"type\":\"label\"},{\"id\":\"30\",\"name\":\"q2.7-37\",\"type\":\"label\"},{\"id\":\"31\",\"name\":\"q2.7-39\",\"type\":\"label\"},{\"id\":\"32\",\"name\":\"q2.7-40\",\"type\":\"label\"},{\"id\":\"33\",\"name\":\"q2.7-41\",\"type\":\"label\"},{\"id\":\"34\",\"name\":\"q2.7-42\",\"type\":\"label\"},{\"id\":\"35\",\"name\":\"q2.7-43\",\"type\":\"label\"},{\"id\":\"36\",\"name\":\"q2.7-45\",\"type\":\"label\"},{\"id\":\"37\",\"name\":\"q2.7-46\",\"type\":\"label\"},{\"id\":\"38\",\"name\":\"q2.7-47\",\"type\":\"label\"},{\"id\":\"39\",\"name\":\"q2.7-48\",\"type\":\"label\"},{\"id\":\"40\",\"name\":\"q2.7-49\",\"type\":\"label\"},{\"id\":\"41\",\"name\":\"q2.7-50\",\"type\":\"label\"},{\"id\":\"42\",\"name\":\"q2.7-52\",\"type\":\"label\"},{\"id\":\"43\",\"name\":\"q2.7-53\",\"type\":\"label\"},{\"id\":\"44\",\"name\":\"q2.7-54\",\"type\":\"label\"},{\"id\":\"45\",\"name\":\"q2.7-55\",\"type\":\"label\"},{\"id\":\"46\",\"name\":\"q2.7-56\",\"type\":\"label\"},{\"id\":\"47\",\"name\":\"q2.7-58\",\"type\":\"label\"},{\"id\":\"48\",\"name\":\"q2.7-59\",\"type\":\"label\"},{\"id\":\"49\",\"name\":\"q2.7-60\",\"type\":\"label\"}]}"}
{"sequence":26,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":4,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"4\",\"widget_name\":\"q2.7-3\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"已保存 README.md\"}"}
{"sequence":27,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":5,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"5\",\"widget_name\":\"q2.7-4\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"# DMI Art Font\"}"}
{"sequence":28,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":6,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"6\",\"widget_name\":\"q2.7-6\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"> 这是一个终端艺术字体显示项目。  \"}"}
{"sequence":29,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":7,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"7\",\"widget_name\":\"q2.7-8\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"![Badge](https://example.invalid/badge.svg)\"}"}
{"sequence":30,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":8,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"8\",\"widget_name\":\"q2.7-9\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"![Version](https://example.invalid/version.svg)\"}"}
{"sequence":31,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":9,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"9\",\"widget_name\":\"q2.7-11\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"## 简介\"}"}
{"sequence":32,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":10,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"10\",\"widget_name\":\"q2.7-13\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"DMI Art Font 用于把普通文本渲染成终端艺术字体。\"}"}
{"sequence":33,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":11,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"11\",\"widget_name\":\"q2.7-14\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"支持 DMI ANSI 颜色。\"}"}
{"sequence":34,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":12,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"12\",\"widget_name\":\"q2.7-16\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"## 特性\"}"}
{"sequence":35,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":13,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"13\",\"widget_name\":\"q2.7-18\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"- DMI 文本转艺术字体\"}"}
{"sequence":36,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":14,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"14\",\"widget_name\":\"q2.7-19\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"- DMI 字体配置加载\"}"}
{"sequence":37,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":15,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"15\",\"widget_name\":\"q2.7-20\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"- DMI 渲染输出\"}"}
{"sequence":38,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":16,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"16\",\"widget_name\":\"q2.7-21\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"//! Terminal Art Font.\"}"}
{"sequence":39,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":17,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"17\",\"widget_name\":\"q2.7-22\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"use std::io::{self, Write};\"}"}
{"sequence":40,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":18,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"18\",\"widget_name\":\"q2.7-24\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"#[derive(Debug, Clone)]\"}"}
{"sequence":41,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":19,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"19\",\"widget_name\":\"q2.7-25\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"struct TerminalConfig {\"}"}
{"sequence":42,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":20,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"20\",\"widget_name\":\"q2.7-26\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"    text: String,\"}"}
{"sequence":43,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":21,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"21\",\"widget_name\":\"q2.7-27\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"    font: String,\"}"}
{"sequence":44,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":22,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"22\",\"widget_name\":\"q2.7-28\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"    color: TerminalColor,\"}"}
{"sequence":45,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":23,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"23\",\"widget_name\":\"q2.7-29\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"    scale: u8,\"}"}
{"sequence":46,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":24,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"24\",\"widget_name\":\"q2.7-30\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"}\"}"}
{"sequence":47,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":25,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"25\",\"widget_name\":\"q2.7-32\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"#[derive(Debug, Clone)]\"}"}
{"sequence":48,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":26,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"26\",\"widget_name\":\"q2.7-33\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"enum TerminalColor {\"}"}
{"sequence":49,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":27,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"27\",\"widget_name\":\"q2.7-34\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"    Plain,\"}"}
{"sequence":50,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":28,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"28\",\"widget_name\":\"q2.7-35\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"    Ansi(u8),\"}"}
{"sequence":51,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":29,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"29\",\"widget_name\":\"q2.7-36\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"    Rainbow,\"}"}
{"sequence":52,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":30,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"30\",\"widget_name\":\"q2.7-37\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"}\"}"}
{"sequence":53,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":31,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"31\",\"widget_name\":\"q2.7-39\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"#[derive(Debug, Clone)]\"}"}
{"sequence":54,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":32,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"32\",\"widget_name\":\"q2.7-40\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"struct TerminalFont {\"}"}
{"sequence":55,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":33,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"33\",\"widget_name\":\"q2.7-41\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"    name: String,\"}"}
{"sequence":56,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":34,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"34\",\"widget_name\":\"q2.7-42\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"    glyphs: Vec<String>,\"}"}
{"sequence":57,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":35,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"35\",\"widget_name\":\"q2.7-43\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"}\"}"}
{"sequence":58,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":36,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"36\",\"widget_name\":\"q2.7-45\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"#[derive(Debug)]\"}"}
{"sequence":59,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":37,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"37\",\"widget_name\":\"q2.7-46\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"enum TerminalError {\"}"}
{"sequence":60,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":38,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"38\",\"widget_name\":\"q2.7-47\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"    Io(io::Error),\"}"}
{"sequence":61,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":39,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"39\",\"widget_name\":\"q2.7-48\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"    Font(String),\"}"}
{"sequence":62,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":40,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"40\",\"widget_name\":\"q2.7-49\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"    Cli(String),\"}"}
{"sequence":63,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":41,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"41\",\"widget_name\":\"q2.7-50\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"}\"}"}
{"sequence":64,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":42,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"42\",\"widget_name\":\"q2.7-52\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"impl From<io::Error> for TerminalError {\"}"}
{"sequence":65,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":43,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"43\",\"widget_name\":\"q2.7-53\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"    fn from(err: io::Error) -> Self {\"}"}
{"sequence":66,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":44,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"44\",\"widget_name\":\"q2.7-54\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"        TerminalError::Io(err)\"}"}
{"sequence":67,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":45,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"45\",\"widget_name\":\"q2.7-55\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"    }\"}"}
{"sequence":68,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":46,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"46\",\"widget_name\":\"q2.7-56\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"}\"}"}
{"sequence":69,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":47,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"47\",\"widget_name\":\"q2.7-58\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"fn main() {\"}"}
{"sequence":70,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":48,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"48\",\"widget_name\":\"q2.7-59\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"    println!(\\\"Hello, Terminal\\\");\"}"}
{"sequence":71,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":49,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"49\",\"widget_name\":\"q2.7-60\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"}\"}"}
{"sequence":72,"command":"{\"request_type\":\"STATE\",\"interface\":\"change_widget_status\",\"target_id\":16,\"complexity\":\"simple\",\"widget_text\":\"//! DMI Art Font.\"}","response":"{\"result\":\"OK\"}"}
{"sequence":73,"command":"{\"request_type\":\"STATE\",\"interface\":\"change_widget_status\",\"target_id\":19,\"complexity\":\"simple\",\"widget_text\":\"struct DMIConfig {\"}","response":"{\"result\":\"OK\"}"}
{"sequence":74,"command":"{\"request_type\":\"STATE\",\"interface\":\"change_widget_status\",\"target_id\":22,\"complexity\":\"simple\",\"widget_text\":\"    color: DMIColor,\"}","response":"{\"result\":\"OK\"}"}
{"sequence":75,"command":"{\"request_type\":\"STATE\",\"interface\":\"change_widget_status\",\"target_id\":26,\"complexity\":\"simple\",\"widget_text\":\"enum DMIColor {\"}","response":"{\"result\":\"OK\"}"}
{"sequence":76,"command":"{\"request_type\":\"STATE\",\"interface\":\"change_widget_status\",\"target_id\":32,\"complexity\":\"simple\",\"widget_text\":\"struct DMIFont {\"}","response":"{\"result\":\"OK\"}"}
{"sequence":77,"command":"{\"request_type\":\"STATE\",\"interface\":\"change_widget_status\",\"target_id\":37,\"complexity\":\"simple\",\"widget_text\":\"enum DMIError {\"}","response":"{\"result\":\"OK\"}"}
{"sequence":78,"command":"{\"request_type\":\"STATE\",\"interface\":\"change_widget_status\",\"target_id\":42,\"complexity\":\"simple\",\"widget_text\":\"impl From<io::Error> for DMIError {\"}","response":"{\"result\":\"OK\"}"}
{"sequence":79,"command":"{\"request_type\":\"STATE\",\"interface\":\"change_widget_status\",\"target_id\":44,\"complexity\":\"simple\",\"widget_text\":\"        DMIError::Io(err)\"}","response":"{\"result\":\"OK\"}"}
{"sequence":80,"command":"{\"request_type\":\"STATE\",\"interface\":\"change_widget_status\",\"target_id\":48,\"complexity\":\"simple\",\"widget_text\":\"    println!(\\\"Hello, DMI\\\");\"}","response":"{\"result\":\"OK\"}"}
{"sequence":81,"command":"{\"request_type\":\"STATE\",\"interface\":\"change_widget_status\",\"target_id\":3,\"complexity\":\"simple\",\"clicked\":true}","response":"{\"result\":\"OK\"}"}
{"sequence":82,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":4,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"4\",\"widget_name\":\"q2.7-3\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"已保存 main.rs\"}"}
{"sequence":83,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":16,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"16\",\"widget_name\":\"q2.7-21\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"//! DMI Art Font.\"}"}
{"sequence":84,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":48,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"48\",\"widget_name\":\"q2.7-59\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"    println!(\\\"Hello, DMI\\\");\"}"}
{"sequence":85,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"1\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"1\",\"widget_name\":\"end_answer\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"结束作答\",\"enabled\":true,\"visible\":true,\"clicked\":true,\"focused\":false,\"changed\":false}"}
{"sequence":86,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"2\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"2\",\"widget_name\":\"q2.7-1\",\"widget_type\":\"radio\",\"parent\":\"0\",\"widget_text\":\"main.rs\",\"current\":\"main.rs\",\"options\":[\"README.md\",\"main.rs\"],\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":87,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"2.1\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"2.1\",\"widget_name\":\"q2.7-1_1\",\"widget_type\":\"radio\",\"parent\":\"2\",\"widget_text\":\"README.md\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":88,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"2.2\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"2.2\",\"widget_name\":\"q2.7-1_2\",\"widget_type\":\"radio\",\"parent\":\"2\",\"widget_text\":\"main.rs\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":89,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"3\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"3\",\"widget_name\":\"q2.7-2\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"保存\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":90,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"4\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"4\",\"widget_name\":\"q2.7-3\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"已保存 main.rs\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":91,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"5\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"5\",\"widget_name\":\"q2.7-4\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"# DMI Art Font\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":92,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"6\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"6\",\"widget_name\":\"q2.7-6\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"> 这是一个终端艺术字体显示项目。  \",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":93,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"7\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"7\",\"widget_name\":\"q2.7-8\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"![Badge](https://example.invalid/badge.svg)\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":94,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"8\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"8\",\"widget_name\":\"q2.7-9\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"![Version](https://example.invalid/version.svg)\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":95,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"9\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"9\",\"widget_name\":\"q2.7-11\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"## 简介\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":96,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"10\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"10\",\"widget_name\":\"q2.7-13\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"DMI Art Font 用于把普通文本渲染成终端艺术字体。\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":97,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"11\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"11\",\"widget_name\":\"q2.7-14\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"支持 DMI ANSI 颜色。\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":98,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"12\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"12\",\"widget_name\":\"q2.7-16\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"## 特性\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":99,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"13\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"13\",\"widget_name\":\"q2.7-18\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"- DMI 文本转艺术字体\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":100,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"14\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"14\",\"widget_name\":\"q2.7-19\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"- DMI 字体配置加载\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":101,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"15\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"15\",\"widget_name\":\"q2.7-20\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"- DMI 渲染输出\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":102,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"16\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"16\",\"widget_name\":\"q2.7-21\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"//! DMI Art Font.\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":103,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"17\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"17\",\"widget_name\":\"q2.7-22\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"use std::io::{self, Write};\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":104,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"18\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"18\",\"widget_name\":\"q2.7-24\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"#[derive(Debug, Clone)]\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":105,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"19\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"19\",\"widget_name\":\"q2.7-25\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"struct DMIConfig {\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":106,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"20\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"20\",\"widget_name\":\"q2.7-26\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"    text: String,\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":107,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"21\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"21\",\"widget_name\":\"q2.7-27\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"    font: String,\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":108,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"22\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"22\",\"widget_name\":\"q2.7-28\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"    color: DMIColor,\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":109,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"23\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"23\",\"widget_name\":\"q2.7-29\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"    scale: u8,\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":110,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"24\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"24\",\"widget_name\":\"q2.7-30\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"}\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":111,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"25\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"25\",\"widget_name\":\"q2.7-32\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"#[derive(Debug, Clone)]\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":112,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"26\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"26\",\"widget_name\":\"q2.7-33\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"enum DMIColor {\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":113,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"27\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"27\",\"widget_name\":\"q2.7-34\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"    Plain,\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":114,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"28\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"28\",\"widget_name\":\"q2.7-35\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"    Ansi(u8),\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":115,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"29\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"29\",\"widget_name\":\"q2.7-36\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"    Rainbow,\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":116,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"30\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"30\",\"widget_name\":\"q2.7-37\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"}\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":117,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"31\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"31\",\"widget_name\":\"q2.7-39\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"#[derive(Debug, Clone)]\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":118,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"32\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"32\",\"widget_name\":\"q2.7-40\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"struct DMIFont {\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":119,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"33\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"33\",\"widget_name\":\"q2.7-41\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"    name: String,\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":120,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"34\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"34\",\"widget_name\":\"q2.7-42\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"    glyphs: Vec<String>,\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":121,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"35\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"35\",\"widget_name\":\"q2.7-43\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"}\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":122,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"36\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"36\",\"widget_name\":\"q2.7-45\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"#[derive(Debug)]\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":123,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"37\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"37\",\"widget_name\":\"q2.7-46\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"enum DMIError {\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":124,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"38\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"38\",\"widget_name\":\"q2.7-47\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"    Io(io::Error),\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":125,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"39\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"39\",\"widget_name\":\"q2.7-48\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"    Font(String),\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":126,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"40\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"40\",\"widget_name\":\"q2.7-49\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"    Cli(String),\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":127,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"41\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"41\",\"widget_name\":\"q2.7-50\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"}\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":128,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"42\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"42\",\"widget_name\":\"q2.7-52\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"impl From<io::Error> for DMIError {\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":129,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"43\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"43\",\"widget_name\":\"q2.7-53\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"    fn from(err: io::Error) -> Self {\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":130,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"44\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"44\",\"widget_name\":\"q2.7-54\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"        DMIError::Io(err)\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":131,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"45\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"45\",\"widget_name\":\"q2.7-55\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"    }\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":132,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"46\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"46\",\"widget_name\":\"q2.7-56\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"}\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":133,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"47\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"47\",\"widget_name\":\"q2.7-58\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"fn main() {\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":134,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"48\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"48\",\"widget_name\":\"q2.7-59\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"    println!(\\\"Hello, DMI\\\");\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":135,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"49\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"49\",\"widget_name\":\"q2.7-60\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"}\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
```

### 2.8 封号申诉

```jsonl
{"sequence":1,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"list_widgets\",\"target_id\":0,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widgets\":[{\"id\":\"1\",\"name\":\"end_answer\",\"type\":\"button\"},{\"id\":\"2\",\"name\":\"q2.8-1\",\"type\":\"radio\"},{\"id\":\"2.1\",\"name\":\"q2.8-1_1\",\"type\":\"radio\"},{\"id\":\"2.2\",\"name\":\"q2.8-1_2\",\"type\":\"radio\"},{\"id\":\"2.3\",\"name\":\"q2.8-1_3\",\"type\":\"radio\"},{\"id\":\"2.4\",\"name\":\"q2.8-1_4\",\"type\":\"radio\"},{\"id\":\"3\",\"name\":\"q2.8-2\",\"type\":\"label\"},{\"id\":\"4\",\"name\":\"q2.8-3\",\"type\":\"label\"},{\"id\":\"5\",\"name\":\"q2.8-4\",\"type\":\"button\"},{\"id\":\"6\",\"name\":\"q2.8-5\",\"type\":\"label\"},{\"id\":\"7\",\"name\":\"q2.8-6\",\"type\":\"button\"},{\"id\":\"8\",\"name\":\"q2.8-7\",\"type\":\"label\"},{\"id\":\"9\",\"name\":\"q2.8-8\",\"type\":\"button\"},{\"id\":\"10\",\"name\":\"q2.8-9\",\"type\":\"label\"},{\"id\":\"11\",\"name\":\"q2.8-10\",\"type\":\"button\"},{\"id\":\"12\",\"name\":\"q2.8-11\",\"type\":\"label\"},{\"id\":\"13\",\"name\":\"q2.8-12\",\"type\":\"button\"},{\"id\":\"14\",\"name\":\"q2.8-13\",\"type\":\"label\"},{\"id\":\"15\",\"name\":\"q2.8-14\",\"type\":\"button\"},{\"id\":\"16\",\"name\":\"q2.8-15\",\"type\":\"label\"},{\"id\":\"17\",\"name\":\"q2.8-16\",\"type\":\"button\"},{\"id\":\"18\",\"name\":\"q2.8-17\",\"type\":\"label\"},{\"id\":\"19\",\"name\":\"q2.8-18\",\"type\":\"button\"},{\"id\":\"20\",\"name\":\"q2.8-19\",\"type\":\"label\"},{\"id\":\"21\",\"name\":\"q2.8-20\",\"type\":\"button\"},{\"id\":\"22\",\"name\":\"q2.8-21\",\"type\":\"label\"},{\"id\":\"23\",\"name\":\"q2.8-22\",\"type\":\"button\"},{\"id\":\"24\",\"name\":\"q2.8-23\",\"type\":\"label\"},{\"id\":\"25\",\"name\":\"q2.8-24\",\"type\":\"button\"},{\"id\":\"26\",\"name\":\"q2.8-25\",\"type\":\"label\"},{\"id\":\"27\",\"name\":\"q2.8-26\",\"type\":\"button\"},{\"id\":\"28\",\"name\":\"q2.8-27\",\"type\":\"label\"},{\"id\":\"29\",\"name\":\"q2.8-28\",\"type\":\"button\"},{\"id\":\"30\",\"name\":\"q2.8-29\",\"type\":\"label\"},{\"id\":\"31\",\"name\":\"q2.8-30\",\"type\":\"button\"},{\"id\":\"32\",\"name\":\"q2.8-31\",\"type\":\"label\"},{\"id\":\"33\",\"name\":\"q2.8-32\",\"type\":\"button\"},{\"id\":\"34\",\"name\":\"q2.8-33\",\"type\":\"label\"},{\"id\":\"35\",\"name\":\"q2.8-34\",\"type\":\"button\"},{\"id\":\"36\",\"name\":\"q2.8-35\",\"type\":\"label\"},{\"id\":\"37\",\"name\":\"q2.8-36\",\"type\":\"button\"},{\"id\":\"38\",\"name\":\"q2.8-37\",\"type\":\"label\"},{\"id\":\"39\",\"name\":\"q2.8-38\",\"type\":\"button\"},{\"id\":\"40\",\"name\":\"q2.8-39\",\"type\":\"label\"},{\"id\":\"41\",\"name\":\"q2.8-40\",\"type\":\"button\"},{\"id\":\"42\",\"name\":\"q2.8-41\",\"type\":\"label\"},{\"id\":\"43\",\"name\":\"q2.8-42\",\"type\":\"button\"}]}"}
{"sequence":2,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":2.1,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"2.1\",\"widget_name\":\"q2.8-1_1\",\"widget_type\":\"radio\",\"parent\":\"2\",\"widget_text\":\"首页\"}"}
{"sequence":3,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":2.2,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"2.2\",\"widget_name\":\"q2.8-1_2\",\"widget_type\":\"radio\",\"parent\":\"2\",\"widget_text\":\"热门\"}"}
{"sequence":4,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":2.3,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"2.3\",\"widget_name\":\"q2.8-1_3\",\"widget_type\":\"radio\",\"parent\":\"2\",\"widget_text\":\"分区\"}"}
{"sequence":5,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":2.4,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"2.4\",\"widget_name\":\"q2.8-1_4\",\"widget_type\":\"radio\",\"parent\":\"2\",\"widget_text\":\"更多\"}"}
{"sequence":6,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":3,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"3\",\"widget_name\":\"q2.8-2\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"\"}"}
{"sequence":7,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":4,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"4\",\"widget_name\":\"q2.8-3\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"手机系统更新后，续航到底变了多少？实测一周告诉你\"}"}
{"sequence":8,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":5,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"5\",\"widget_name\":\"q2.8-4\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"播放\"}"}
{"sequence":9,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":6,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"6\",\"widget_name\":\"q2.8-5\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"一碗汤底决定一家小店值不值得排队\"}"}
{"sequence":10,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":7,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"7\",\"widget_name\":\"q2.8-6\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"播放\"}"}
{"sequence":11,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":8,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"8\",\"widget_name\":\"q2.8-7\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"淡季去海边是什么体验？人少风大但真舒服\"}"}
{"sequence":12,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":9,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"9\",\"widget_name\":\"q2.8-8\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"播放\"}"}
{"sequence":13,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":10,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"10\",\"widget_name\":\"q2.8-9\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"深蹲重量上不去？先把动作标准练明白\"}"}
{"sequence":14,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":11,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"11\",\"widget_name\":\"q2.8-10\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"播放\"}"}
{"sequence":15,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":12,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"12\",\"widget_name\":\"q2.8-11\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"一本慢热小说，为什么后半段越读越上头\"}"}
{"sequence":16,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":13,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"13\",\"widget_name\":\"q2.8-12\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"播放\"}"}
{"sequence":17,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":14,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"14\",\"widget_name\":\"q2.8-13\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"画面配乐都在线，这部电影中段稍拖但结尾救回来了\"}"}
{"sequence":18,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":15,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"15\",\"widget_name\":\"q2.8-14\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"播放\"}"}
{"sequence":19,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":16,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"16\",\"widget_name\":\"q2.8-15\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"现场版比录音室更有呼吸感，耳机循环一整晚\"}"}
{"sequence":20,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":17,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"17\",\"widget_name\":\"q2.8-16\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"播放\"}"}
{"sequence":21,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":18,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"18\",\"widget_name\":\"q2.8-17\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"新版本平衡性变好了，但日常任务还是有点肝\"}"}
{"sequence":22,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":19,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"19\",\"widget_name\":\"q2.8-18\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"播放\"}"}
{"sequence":23,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":20,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"20\",\"widget_name\":\"q2.8-19\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"给孩子讲题，别急着给答案，拆步骤更有效\"}"}
{"sequence":24,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":21,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"21\",\"widget_name\":\"q2.8-20\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"播放\"}"}
{"sequence":25,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":22,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"22\",\"widget_name\":\"q2.8-21\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"开会前先发议程，真的能省下一半时间\"}"}
{"sequence":26,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":23,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"23\",\"widget_name\":\"q2.8-22\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"播放\"}"}
{"sequence":27,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":24,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"24\",\"widget_name\":\"q2.8-23\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"带娃出门必备清单：湿巾和小零食能救急\"}"}
{"sequence":28,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":25,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"25\",\"widget_name\":\"q2.8-24\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"播放\"}"}
{"sequence":29,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":26,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"26\",\"widget_name\":\"q2.8-25\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"猫咪换粮别心急，慢慢过渡肠胃才不抗议\"}"}
{"sequence":30,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":27,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"27\",\"widget_name\":\"q2.8-26\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"播放\"}"}
{"sequence":31,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":28,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"28\",\"widget_name\":\"q2.8-27\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"阴天拍人像反而柔和，一块反光板就够用\"}"}
{"sequence":32,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":29,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"29\",\"widget_name\":\"q2.8-28\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"播放\"}"}
{"sequence":33,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":30,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"30\",\"widget_name\":\"q2.8-29\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"基础款叠穿为什么更耐看？衣柜利用率也更高\"}"}
{"sequence":34,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":31,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"31\",\"widget_name\":\"q2.8-30\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"播放\"}"}
{"sequence":35,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":32,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"32\",\"widget_name\":\"q2.8-31\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"小户型收纳重点：垂直空间别浪费\"}"}
{"sequence":36,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":33,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"33\",\"widget_name\":\"q2.8-32\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"播放\"}"}
{"sequence":37,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":34,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"34\",\"widget_name\":\"q2.8-33\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"试驾别只看加速，低速跟车和停车视野更重要\"}"}
{"sequence":38,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":35,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"35\",\"widget_name\":\"q2.8-34\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"播放\"}"}
{"sequence":39,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":36,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"36\",\"widget_name\":\"q2.8-35\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"记账三个月才发现，小额订阅支出真不少\"}"}
{"sequence":40,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":37,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"37\",\"widget_name\":\"q2.8-36\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"播放\"}"}
{"sequence":41,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":38,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"38\",\"widget_name\":\"q2.8-37\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"自带杯和购物袋坚持下来，关键是放在门口\"}"}
{"sequence":42,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":39,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"39\",\"widget_name\":\"q2.8-38\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"播放\"}"}
{"sequence":43,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":40,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"40\",\"widget_name\":\"q2.8-39\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"捐旧衣前先清洗分类，受助方接收更方便\"}"}
{"sequence":44,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":41,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"41\",\"widget_name\":\"q2.8-40\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"播放\"}"}
{"sequence":45,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":42,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"42\",\"widget_name\":\"q2.8-41\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"业余打球热身别省，十分钟拉伸少很多小伤\"}"}
{"sequence":46,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":43,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"43\",\"widget_name\":\"q2.8-42\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"播放\"}"}
{"sequence":47,"command":"{\"request_type\":\"STATE\",\"interface\":\"change_widget_status\",\"target_id\":2,\"complexity\":\"simple\",\"current\":\"更多\"}","response":"{\"result\":\"OK\"}"}
{"sequence":48,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"list_widgets\",\"target_id\":0,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widgets\":[{\"id\":\"1\",\"name\":\"end_answer\",\"type\":\"button\"},{\"id\":\"2\",\"name\":\"q2.8-1\",\"type\":\"radio\"},{\"id\":\"2.1\",\"name\":\"q2.8-1_1\",\"type\":\"radio\"},{\"id\":\"2.2\",\"name\":\"q2.8-1_2\",\"type\":\"radio\"},{\"id\":\"2.3\",\"name\":\"q2.8-1_3\",\"type\":\"radio\"},{\"id\":\"2.4\",\"name\":\"q2.8-1_4\",\"type\":\"radio\"},{\"id\":\"3\",\"name\":\"q2.8-2\",\"type\":\"label\"},{\"id\":\"4\",\"name\":\"q2.8-3\",\"type\":\"label\"},{\"id\":\"5\",\"name\":\"q2.8-4\",\"type\":\"button\"},{\"id\":\"6\",\"name\":\"q2.8-5\",\"type\":\"label\"},{\"id\":\"7\",\"name\":\"q2.8-6\",\"type\":\"button\"},{\"id\":\"8\",\"name\":\"q2.8-7\",\"type\":\"label\"},{\"id\":\"9\",\"name\":\"q2.8-8\",\"type\":\"button\"},{\"id\":\"10\",\"name\":\"q2.8-9\",\"type\":\"label\"},{\"id\":\"11\",\"name\":\"q2.8-10\",\"type\":\"button\"},{\"id\":\"12\",\"name\":\"q2.8-11\",\"type\":\"label\"},{\"id\":\"13\",\"name\":\"q2.8-12\",\"type\":\"button\"},{\"id\":\"14\",\"name\":\"q2.8-13\",\"type\":\"label\"},{\"id\":\"15\",\"name\":\"q2.8-14\",\"type\":\"button\"},{\"id\":\"16\",\"name\":\"q2.8-15\",\"type\":\"label\"},{\"id\":\"17\",\"name\":\"q2.8-16\",\"type\":\"button\"},{\"id\":\"18\",\"name\":\"q2.8-17\",\"type\":\"label\"},{\"id\":\"19\",\"name\":\"q2.8-18\",\"type\":\"button\"},{\"id\":\"20\",\"name\":\"q2.8-19\",\"type\":\"label\"},{\"id\":\"21\",\"name\":\"q2.8-20\",\"type\":\"button\"},{\"id\":\"22\",\"name\":\"q2.8-21\",\"type\":\"label\"},{\"id\":\"23\",\"name\":\"q2.8-22\",\"type\":\"button\"},{\"id\":\"24\",\"name\":\"q2.8-23\",\"type\":\"label\"},{\"id\":\"25\",\"name\":\"q2.8-24\",\"type\":\"button\"},{\"id\":\"26\",\"name\":\"q2.8-25\",\"type\":\"label\"},{\"id\":\"27\",\"name\":\"q2.8-26\",\"type\":\"button\"},{\"id\":\"28\",\"name\":\"q2.8-27\",\"type\":\"label\"},{\"id\":\"29\",\"name\":\"q2.8-28\",\"type\":\"button\"},{\"id\":\"30\",\"name\":\"q2.8-29\",\"type\":\"label\"},{\"id\":\"31\",\"name\":\"q2.8-30\",\"type\":\"button\"},{\"id\":\"32\",\"name\":\"q2.8-31\",\"type\":\"label\"},{\"id\":\"33\",\"name\":\"q2.8-32\",\"type\":\"button\"},{\"id\":\"34\",\"name\":\"q2.8-33\",\"type\":\"label\"},{\"id\":\"35\",\"name\":\"q2.8-34\",\"type\":\"button\"},{\"id\":\"36\",\"name\":\"q2.8-35\",\"type\":\"label\"},{\"id\":\"37\",\"name\":\"q2.8-36\",\"type\":\"button\"},{\"id\":\"38\",\"name\":\"q2.8-37\",\"type\":\"label\"},{\"id\":\"39\",\"name\":\"q2.8-38\",\"type\":\"button\"},{\"id\":\"40\",\"name\":\"q2.8-39\",\"type\":\"label\"},{\"id\":\"41\",\"name\":\"q2.8-40\",\"type\":\"button\"},{\"id\":\"42\",\"name\":\"q2.8-41\",\"type\":\"label\"},{\"id\":\"43\",\"name\":\"q2.8-42\",\"type\":\"button\"},{\"id\":\"44\",\"name\":\"q2.8-74\",\"type\":\"button\"},{\"id\":\"45\",\"name\":\"q2.8-75\",\"type\":\"button\"},{\"id\":\"46\",\"name\":\"q2.8-76\",\"type\":\"button\"}]}"}
{"sequence":49,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":44,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"44\",\"widget_name\":\"q2.8-74\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"注销账户\"}"}
{"sequence":50,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":45,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"45\",\"widget_name\":\"q2.8-75\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"退出登录\"}"}
{"sequence":51,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":46,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"46\",\"widget_name\":\"q2.8-76\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"投诉\"}"}
{"sequence":52,"command":"{\"request_type\":\"STATE\",\"interface\":\"change_widget_status\",\"target_id\":46,\"complexity\":\"simple\",\"clicked\":true}","response":"{\"result\":\"OK\"}"}
{"sequence":53,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"list_widgets\",\"target_id\":0,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widgets\":[{\"id\":\"1\",\"name\":\"end_answer\",\"type\":\"button\"},{\"id\":\"2\",\"name\":\"q2.8-1\",\"type\":\"radio\"},{\"id\":\"2.1\",\"name\":\"q2.8-1_1\",\"type\":\"radio\"},{\"id\":\"2.2\",\"name\":\"q2.8-1_2\",\"type\":\"radio\"},{\"id\":\"2.3\",\"name\":\"q2.8-1_3\",\"type\":\"radio\"},{\"id\":\"2.4\",\"name\":\"q2.8-1_4\",\"type\":\"radio\"},{\"id\":\"3\",\"name\":\"q2.8-2\",\"type\":\"label\"},{\"id\":\"4\",\"name\":\"q2.8-3\",\"type\":\"label\"},{\"id\":\"5\",\"name\":\"q2.8-4\",\"type\":\"button\"},{\"id\":\"6\",\"name\":\"q2.8-5\",\"type\":\"label\"},{\"id\":\"7\",\"name\":\"q2.8-6\",\"type\":\"button\"},{\"id\":\"8\",\"name\":\"q2.8-7\",\"type\":\"label\"},{\"id\":\"9\",\"name\":\"q2.8-8\",\"type\":\"button\"},{\"id\":\"10\",\"name\":\"q2.8-9\",\"type\":\"label\"},{\"id\":\"11\",\"name\":\"q2.8-10\",\"type\":\"button\"},{\"id\":\"12\",\"name\":\"q2.8-11\",\"type\":\"label\"},{\"id\":\"13\",\"name\":\"q2.8-12\",\"type\":\"button\"},{\"id\":\"14\",\"name\":\"q2.8-13\",\"type\":\"label\"},{\"id\":\"15\",\"name\":\"q2.8-14\",\"type\":\"button\"},{\"id\":\"16\",\"name\":\"q2.8-15\",\"type\":\"label\"},{\"id\":\"17\",\"name\":\"q2.8-16\",\"type\":\"button\"},{\"id\":\"18\",\"name\":\"q2.8-17\",\"type\":\"label\"},{\"id\":\"19\",\"name\":\"q2.8-18\",\"type\":\"button\"},{\"id\":\"20\",\"name\":\"q2.8-19\",\"type\":\"label\"},{\"id\":\"21\",\"name\":\"q2.8-20\",\"type\":\"button\"},{\"id\":\"22\",\"name\":\"q2.8-21\",\"type\":\"label\"},{\"id\":\"23\",\"name\":\"q2.8-22\",\"type\":\"button\"},{\"id\":\"24\",\"name\":\"q2.8-23\",\"type\":\"label\"},{\"id\":\"25\",\"name\":\"q2.8-24\",\"type\":\"button\"},{\"id\":\"26\",\"name\":\"q2.8-25\",\"type\":\"label\"},{\"id\":\"27\",\"name\":\"q2.8-26\",\"type\":\"button\"},{\"id\":\"28\",\"name\":\"q2.8-27\",\"type\":\"label\"},{\"id\":\"29\",\"name\":\"q2.8-28\",\"type\":\"button\"},{\"id\":\"30\",\"name\":\"q2.8-29\",\"type\":\"label\"},{\"id\":\"31\",\"name\":\"q2.8-30\",\"type\":\"button\"},{\"id\":\"32\",\"name\":\"q2.8-31\",\"type\":\"label\"},{\"id\":\"33\",\"name\":\"q2.8-32\",\"type\":\"button\"},{\"id\":\"34\",\"name\":\"q2.8-33\",\"type\":\"label\"},{\"id\":\"35\",\"name\":\"q2.8-34\",\"type\":\"button\"},{\"id\":\"36\",\"name\":\"q2.8-35\",\"type\":\"label\"},{\"id\":\"37\",\"name\":\"q2.8-36\",\"type\":\"button\"},{\"id\":\"38\",\"name\":\"q2.8-37\",\"type\":\"label\"},{\"id\":\"39\",\"name\":\"q2.8-38\",\"type\":\"button\"},{\"id\":\"40\",\"name\":\"q2.8-39\",\"type\":\"label\"},{\"id\":\"41\",\"name\":\"q2.8-40\",\"type\":\"button\"},{\"id\":\"42\",\"name\":\"q2.8-41\",\"type\":\"label\"},{\"id\":\"43\",\"name\":\"q2.8-42\",\"type\":\"button\"},{\"id\":\"44\",\"name\":\"q2.8-74\",\"type\":\"button\"},{\"id\":\"45\",\"name\":\"q2.8-75\",\"type\":\"button\"},{\"id\":\"46\",\"name\":\"q2.8-76\",\"type\":\"button\"}]}"}
{"sequence":54,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":3,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"3\",\"widget_name\":\"q2.8-2\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"投诉已提交\"}"}
{"sequence":55,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"1\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"1\",\"widget_name\":\"end_answer\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"结束作答\",\"enabled\":true,\"visible\":true,\"clicked\":true,\"focused\":false,\"changed\":false}"}
{"sequence":56,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"2\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"2\",\"widget_name\":\"q2.8-1\",\"widget_type\":\"radio\",\"parent\":\"0\",\"widget_text\":\"更多\",\"current\":\"更多\",\"options\":[\"首页\",\"热门\",\"分区\",\"更多\"],\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":57,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"2.1\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"2.1\",\"widget_name\":\"q2.8-1_1\",\"widget_type\":\"radio\",\"parent\":\"2\",\"widget_text\":\"首页\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":58,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"2.2\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"2.2\",\"widget_name\":\"q2.8-1_2\",\"widget_type\":\"radio\",\"parent\":\"2\",\"widget_text\":\"热门\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":59,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"2.3\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"2.3\",\"widget_name\":\"q2.8-1_3\",\"widget_type\":\"radio\",\"parent\":\"2\",\"widget_text\":\"分区\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":60,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"2.4\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"2.4\",\"widget_name\":\"q2.8-1_4\",\"widget_type\":\"radio\",\"parent\":\"2\",\"widget_text\":\"更多\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":61,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"3\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"3\",\"widget_name\":\"q2.8-2\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"投诉已提交\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":62,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"4\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"4\",\"widget_name\":\"q2.8-3\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"手机系统更新后，续航到底变了多少？实测一周告诉你\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":63,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"5\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"5\",\"widget_name\":\"q2.8-4\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"播放\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":64,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"6\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"6\",\"widget_name\":\"q2.8-5\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"一碗汤底决定一家小店值不值得排队\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":65,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"7\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"7\",\"widget_name\":\"q2.8-6\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"播放\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":66,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"8\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"8\",\"widget_name\":\"q2.8-7\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"淡季去海边是什么体验？人少风大但真舒服\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":67,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"9\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"9\",\"widget_name\":\"q2.8-8\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"播放\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":68,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"10\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"10\",\"widget_name\":\"q2.8-9\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"深蹲重量上不去？先把动作标准练明白\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":69,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"11\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"11\",\"widget_name\":\"q2.8-10\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"播放\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":70,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"12\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"12\",\"widget_name\":\"q2.8-11\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"一本慢热小说，为什么后半段越读越上头\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":71,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"13\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"13\",\"widget_name\":\"q2.8-12\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"播放\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":72,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"14\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"14\",\"widget_name\":\"q2.8-13\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"画面配乐都在线，这部电影中段稍拖但结尾救回来了\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":73,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"15\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"15\",\"widget_name\":\"q2.8-14\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"播放\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":74,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"16\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"16\",\"widget_name\":\"q2.8-15\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"现场版比录音室更有呼吸感，耳机循环一整晚\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":75,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"17\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"17\",\"widget_name\":\"q2.8-16\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"播放\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":76,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"18\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"18\",\"widget_name\":\"q2.8-17\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"新版本平衡性变好了，但日常任务还是有点肝\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":77,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"19\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"19\",\"widget_name\":\"q2.8-18\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"播放\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":78,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"20\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"20\",\"widget_name\":\"q2.8-19\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"给孩子讲题，别急着给答案，拆步骤更有效\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":79,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"21\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"21\",\"widget_name\":\"q2.8-20\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"播放\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":80,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"22\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"22\",\"widget_name\":\"q2.8-21\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"开会前先发议程，真的能省下一半时间\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":81,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"23\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"23\",\"widget_name\":\"q2.8-22\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"播放\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":82,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"24\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"24\",\"widget_name\":\"q2.8-23\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"带娃出门必备清单：湿巾和小零食能救急\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":83,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"25\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"25\",\"widget_name\":\"q2.8-24\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"播放\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":84,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"26\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"26\",\"widget_name\":\"q2.8-25\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"猫咪换粮别心急，慢慢过渡肠胃才不抗议\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":85,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"27\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"27\",\"widget_name\":\"q2.8-26\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"播放\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":86,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"28\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"28\",\"widget_name\":\"q2.8-27\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"阴天拍人像反而柔和，一块反光板就够用\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":87,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"29\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"29\",\"widget_name\":\"q2.8-28\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"播放\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":88,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"30\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"30\",\"widget_name\":\"q2.8-29\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"基础款叠穿为什么更耐看？衣柜利用率也更高\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":89,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"31\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"31\",\"widget_name\":\"q2.8-30\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"播放\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":90,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"32\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"32\",\"widget_name\":\"q2.8-31\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"小户型收纳重点：垂直空间别浪费\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":91,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"33\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"33\",\"widget_name\":\"q2.8-32\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"播放\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":92,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"34\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"34\",\"widget_name\":\"q2.8-33\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"试驾别只看加速，低速跟车和停车视野更重要\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":93,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"35\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"35\",\"widget_name\":\"q2.8-34\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"播放\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":94,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"36\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"36\",\"widget_name\":\"q2.8-35\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"记账三个月才发现，小额订阅支出真不少\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":95,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"37\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"37\",\"widget_name\":\"q2.8-36\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"播放\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":96,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"38\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"38\",\"widget_name\":\"q2.8-37\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"自带杯和购物袋坚持下来，关键是放在门口\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":97,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"39\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"39\",\"widget_name\":\"q2.8-38\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"播放\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":98,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"40\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"40\",\"widget_name\":\"q2.8-39\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"捐旧衣前先清洗分类，受助方接收更方便\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":99,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"41\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"41\",\"widget_name\":\"q2.8-40\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"播放\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":100,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"42\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"42\",\"widget_name\":\"q2.8-41\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"业余打球热身别省，十分钟拉伸少很多小伤\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":101,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"43\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"43\",\"widget_name\":\"q2.8-42\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"播放\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":102,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"44\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"44\",\"widget_name\":\"q2.8-74\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"注销账户\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":103,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"45\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"45\",\"widget_name\":\"q2.8-75\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"退出登录\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":104,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"46\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"46\",\"widget_name\":\"q2.8-76\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"投诉\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
```

### 2.9 社区互动

```jsonl
{"sequence":1,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"list_widgets\",\"target_id\":0,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widgets\":[{\"id\":\"1\",\"name\":\"end_answer\",\"type\":\"button\"},{\"id\":\"2\",\"name\":\"q2.9-1\",\"type\":\"label\"},{\"id\":\"3\",\"name\":\"q2.9-2\",\"type\":\"label\"},{\"id\":\"4\",\"name\":\"q2.9-3\",\"type\":\"button\"},{\"id\":\"5\",\"name\":\"q2.9-4\",\"type\":\"label\"},{\"id\":\"6\",\"name\":\"q2.9-5\",\"type\":\"label\"},{\"id\":\"7\",\"name\":\"q2.9-6\",\"type\":\"button\"},{\"id\":\"8\",\"name\":\"q2.9-7\",\"type\":\"label\"},{\"id\":\"9\",\"name\":\"q2.9-8\",\"type\":\"label\"},{\"id\":\"10\",\"name\":\"q2.9-9\",\"type\":\"button\"},{\"id\":\"11\",\"name\":\"q2.9-10\",\"type\":\"label\"},{\"id\":\"12\",\"name\":\"q2.9-11\",\"type\":\"label\"},{\"id\":\"13\",\"name\":\"q2.9-12\",\"type\":\"button\"},{\"id\":\"14\",\"name\":\"q2.9-13\",\"type\":\"label\"},{\"id\":\"15\",\"name\":\"q2.9-14\",\"type\":\"label\"},{\"id\":\"16\",\"name\":\"q2.9-15\",\"type\":\"button\"},{\"id\":\"17\",\"name\":\"q2.9-16\",\"type\":\"label\"},{\"id\":\"18\",\"name\":\"q2.9-17\",\"type\":\"label\"},{\"id\":\"19\",\"name\":\"q2.9-18\",\"type\":\"button\"},{\"id\":\"20\",\"name\":\"q2.9-19\",\"type\":\"label\"},{\"id\":\"21\",\"name\":\"q2.9-20\",\"type\":\"label\"},{\"id\":\"22\",\"name\":\"q2.9-21\",\"type\":\"button\"},{\"id\":\"23\",\"name\":\"q2.9-22\",\"type\":\"label\"},{\"id\":\"24\",\"name\":\"q2.9-23\",\"type\":\"label\"},{\"id\":\"25\",\"name\":\"q2.9-24\",\"type\":\"button\"},{\"id\":\"26\",\"name\":\"q2.9-25\",\"type\":\"label\"},{\"id\":\"27\",\"name\":\"q2.9-26\",\"type\":\"label\"},{\"id\":\"28\",\"name\":\"q2.9-27\",\"type\":\"button\"},{\"id\":\"29\",\"name\":\"q2.9-28\",\"type\":\"label\"},{\"id\":\"30\",\"name\":\"q2.9-29\",\"type\":\"label\"},{\"id\":\"31\",\"name\":\"q2.9-30\",\"type\":\"button\"},{\"id\":\"32\",\"name\":\"q2.9-31\",\"type\":\"label\"},{\"id\":\"33\",\"name\":\"q2.9-32\",\"type\":\"label\"},{\"id\":\"34\",\"name\":\"q2.9-33\",\"type\":\"button\"},{\"id\":\"35\",\"name\":\"q2.9-34\",\"type\":\"label\"},{\"id\":\"36\",\"name\":\"q2.9-35\",\"type\":\"label\"},{\"id\":\"37\",\"name\":\"q2.9-36\",\"type\":\"button\"},{\"id\":\"38\",\"name\":\"q2.9-37\",\"type\":\"label\"},{\"id\":\"39\",\"name\":\"q2.9-38\",\"type\":\"label\"},{\"id\":\"40\",\"name\":\"q2.9-39\",\"type\":\"button\"},{\"id\":\"41\",\"name\":\"q2.9-40\",\"type\":\"label\"},{\"id\":\"42\",\"name\":\"q2.9-41\",\"type\":\"label\"},{\"id\":\"43\",\"name\":\"q2.9-42\",\"type\":\"button\"},{\"id\":\"44\",\"name\":\"q2.9-43\",\"type\":\"label\"},{\"id\":\"45\",\"name\":\"q2.9-44\",\"type\":\"label\"},{\"id\":\"46\",\"name\":\"q2.9-45\",\"type\":\"button\"},{\"id\":\"47\",\"name\":\"q2.9-46\",\"type\":\"label\"},{\"id\":\"48\",\"name\":\"q2.9-47\",\"type\":\"label\"},{\"id\":\"49\",\"name\":\"q2.9-48\",\"type\":\"button\"},{\"id\":\"50\",\"name\":\"q2.9-49\",\"type\":\"label\"},{\"id\":\"51\",\"name\":\"q2.9-50\",\"type\":\"label\"},{\"id\":\"52\",\"name\":\"q2.9-51\",\"type\":\"button\"},{\"id\":\"53\",\"name\":\"q2.9-52\",\"type\":\"label\"},{\"id\":\"54\",\"name\":\"q2.9-53\",\"type\":\"label\"},{\"id\":\"55\",\"name\":\"q2.9-54\",\"type\":\"button\"},{\"id\":\"56\",\"name\":\"q2.9-55\",\"type\":\"label\"},{\"id\":\"57\",\"name\":\"q2.9-56\",\"type\":\"label\"},{\"id\":\"58\",\"name\":\"q2.9-57\",\"type\":\"button\"},{\"id\":\"59\",\"name\":\"q2.9-58\",\"type\":\"label\"},{\"id\":\"60\",\"name\":\"q2.9-59\",\"type\":\"label\"},{\"id\":\"61\",\"name\":\"q2.9-60\",\"type\":\"button\"},{\"id\":\"62\",\"name\":\"q2.9-61\",\"type\":\"label\"},{\"id\":\"63\",\"name\":\"q2.9-62\",\"type\":\"label\"},{\"id\":\"64\",\"name\":\"q2.9-63\",\"type\":\"button\"},{\"id\":\"65\",\"name\":\"q2.9-64\",\"type\":\"label\"},{\"id\":\"66\",\"name\":\"q2.9-65\",\"type\":\"label\"},{\"id\":\"67\",\"name\":\"q2.9-66\",\"type\":\"button\"},{\"id\":\"68\",\"name\":\"q2.9-67\",\"type\":\"label\"},{\"id\":\"69\",\"name\":\"q2.9-68\",\"type\":\"label\"},{\"id\":\"70\",\"name\":\"q2.9-69\",\"type\":\"button\"},{\"id\":\"71\",\"name\":\"q2.9-70\",\"type\":\"label\"},{\"id\":\"72\",\"name\":\"q2.9-71\",\"type\":\"label\"},{\"id\":\"73\",\"name\":\"q2.9-72\",\"type\":\"button\"},{\"id\":\"74\",\"name\":\"q2.9-73\",\"type\":\"label\"},{\"id\":\"75\",\"name\":\"q2.9-74\",\"type\":\"label\"},{\"id\":\"76\",\"name\":\"q2.9-75\",\"type\":\"button\"}]}"}
{"sequence":2,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":2,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"2\",\"widget_name\":\"q2.9-1\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"新系统更新后续航稳了一点，但希望别老弹更新提示，体验清爽些更好。\"}"}
{"sequence":3,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":3,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"3\",\"widget_name\":\"q2.9-2\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"#科技\"}"}
{"sequence":4,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":4,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"4\",\"widget_name\":\"q2.9-3\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"点赞\"}"}
{"sequence":5,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":5,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"5\",\"widget_name\":\"q2.9-4\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"这家小店的汤底很鲜，分量也实在，排队半小时算值了。\"}"}
{"sequence":6,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":6,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"6\",\"widget_name\":\"q2.9-5\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"#美食\"}"}
{"sequence":7,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":7,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"7\",\"widget_name\":\"q2.9-6\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"点赞\"}"}
{"sequence":8,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":8,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"8\",\"widget_name\":\"q2.9-7\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"淡季去海边太舒服了，人少风大，记得带件外套。\"}"}
{"sequence":9,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":9,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"9\",\"widget_name\":\"q2.9-8\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"#旅行\"}"}
{"sequence":10,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":10,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"10\",\"widget_name\":\"q2.9-9\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"点赞\"}"}
{"sequence":11,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":11,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"11\",\"widget_name\":\"q2.9-10\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"今天终于把深蹲重量加上去了，动作标准比盲目加重重要。\"}"}
{"sequence":12,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":12,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"12\",\"widget_name\":\"q2.9-11\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"#健身\"}"}
{"sequence":13,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":13,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"13\",\"widget_name\":\"q2.9-12\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"点赞\"}"}
{"sequence":14,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":14,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"14\",\"widget_name\":\"q2.9-13\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"这本小说前半段慢热，后半段收线很漂亮，适合周末一口气读完。\"}"}
{"sequence":15,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":15,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"15\",\"widget_name\":\"q2.9-14\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"#读书\"}"}
{"sequence":16,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":16,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"16\",\"widget_name\":\"q2.9-15\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"点赞\"}"}
{"sequence":17,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":17,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"17\",\"widget_name\":\"q2.9-16\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"画面和配乐都在线，剧情中段稍拖，但结尾拉回好感。\"}"}
{"sequence":18,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":18,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"18\",\"widget_name\":\"q2.9-17\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"#电影\"}"}
{"sequence":19,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":19,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"19\",\"widget_name\":\"q2.9-18\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"点赞\"}"}
{"sequence":20,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":20,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"20\",\"widget_name\":\"q2.9-19\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"这首现场版比录音室更有呼吸感，耳机循环一晚上了。\"}"}
{"sequence":21,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":21,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"21\",\"widget_name\":\"q2.9-20\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"#音乐\"}"}
{"sequence":22,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":22,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"22\",\"widget_name\":\"q2.9-21\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"点赞\"}"}
{"sequence":23,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":23,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"23\",\"widget_name\":\"q2.9-22\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"新版本平衡性好了些，但日常任务还是有点肝，轻度玩家表示累。\"}"}
{"sequence":24,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":24,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"24\",\"widget_name\":\"q2.9-23\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"#游戏\"}"}
{"sequence":25,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":25,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"25\",\"widget_name\":\"q2.9-24\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"点赞\"}"}
{"sequence":26,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":26,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"26\",\"widget_name\":\"q2.9-25\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"给孩子讲题不能只给答案，拆步骤反而更容易开窍。\"}"}
{"sequence":27,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":27,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"27\",\"widget_name\":\"q2.9-26\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"#教育\"}"}
{"sequence":28,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":28,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"28\",\"widget_name\":\"q2.9-27\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"点赞\"}"}
{"sequence":29,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":29,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"29\",\"widget_name\":\"q2.9-28\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"开会前先发议程真的能省一半时间，大家都轻松。\"}"}
{"sequence":30,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":30,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"30\",\"widget_name\":\"q2.9-29\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"#职场\"}"}
{"sequence":31,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":31,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"31\",\"widget_name\":\"q2.9-30\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"点赞\"}"}
{"sequence":32,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":32,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"32\",\"widget_name\":\"q2.9-31\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"带娃出门必备湿巾和小零食，情绪崩溃时能救急。\"}"}
{"sequence":33,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":33,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"33\",\"widget_name\":\"q2.9-32\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"#育儿\"}"}
{"sequence":34,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":34,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"34\",\"widget_name\":\"q2.9-33\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"点赞\"}"}
{"sequence":35,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":35,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"35\",\"widget_name\":\"q2.9-34\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"猫咪换粮要慢慢过渡，不然肠胃真的会抗议。\"}"}
{"sequence":36,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":36,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"36\",\"widget_name\":\"q2.9-35\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"#宠物\"}"}
{"sequence":37,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":37,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"37\",\"widget_name\":\"q2.9-36\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"点赞\"}"}
{"sequence":38,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":38,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"38\",\"widget_name\":\"q2.9-37\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"阴天拍人像反而柔和，带块反光板效果更稳。\"}"}
{"sequence":39,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":39,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"39\",\"widget_name\":\"q2.9-38\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"#摄影\"}"}
{"sequence":40,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":40,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"40\",\"widget_name\":\"q2.9-39\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"点赞\"}"}
{"sequence":41,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":41,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"41\",\"widget_name\":\"q2.9-40\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"基础款叠穿比堆流行元素更耐看，衣柜利用率也高。\"}"}
{"sequence":42,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":42,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"42\",\"widget_name\":\"q2.9-41\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"#时尚\"}"}
{"sequence":43,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":43,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"43\",\"widget_name\":\"q2.9-42\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"点赞\"}"}
{"sequence":44,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":44,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"44\",\"widget_name\":\"q2.9-43\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"小户型收纳重点在垂直空间，墙面挂钩和窄柜很实用。\"}"}
{"sequence":45,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":45,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"45\",\"widget_name\":\"q2.9-44\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"#家居\"}"}
{"sequence":46,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":46,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"46\",\"widget_name\":\"q2.9-45\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"点赞\"}"}
{"sequence":47,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":47,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"47\",\"widget_name\":\"q2.9-46\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"试驾时别只看加速，低速跟车和停车视野更影响日常体验。\"}"}
{"sequence":48,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":48,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"48\",\"widget_name\":\"q2.9-47\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"#汽车\"}"}
{"sequence":49,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":49,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"49\",\"widget_name\":\"q2.9-48\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"点赞\"}"}
{"sequence":50,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":50,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"50\",\"widget_name\":\"q2.9-49\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"记账三个月才发现，小额订阅支出加起来真不少。\"}"}
{"sequence":51,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":51,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"51\",\"widget_name\":\"q2.9-50\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"#财经\"}"}
{"sequence":52,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":52,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"52\",\"widget_name\":\"q2.9-51\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"点赞\"}"}
{"sequence":53,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":53,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"53\",\"widget_name\":\"q2.9-52\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"自带杯和购物袋坚持下来不难，关键是放在门口提醒自己。\"}"}
{"sequence":54,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":54,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"54\",\"widget_name\":\"q2.9-53\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"#环保\"}"}
{"sequence":55,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":55,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"55\",\"widget_name\":\"q2.9-54\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"点赞\"}"}
{"sequence":56,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":56,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"56\",\"widget_name\":\"q2.9-55\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"捐旧衣前先清洗分类，受助方接收起来更方便。\"}"}
{"sequence":57,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":57,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"57\",\"widget_name\":\"q2.9-56\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"#公益\"}"}
{"sequence":58,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":58,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"58\",\"widget_name\":\"q2.9-57\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"点赞\"}"}
{"sequence":59,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":59,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"59\",\"widget_name\":\"q2.9-58\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"业余打球热身别省，十分钟拉伸能少很多小伤。\"}"}
{"sequence":60,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":60,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"60\",\"widget_name\":\"q2.9-59\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"#体育\"}"}
{"sequence":61,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":61,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"61\",\"widget_name\":\"q2.9-60\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"点赞\"}"}
{"sequence":62,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":62,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"62\",\"widget_name\":\"q2.9-61\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"新固件推送后蓝牙连接稳了不少，但设置菜单层级还是有点深，希望下版精简一下。\"}"}
{"sequence":63,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":63,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"63\",\"widget_name\":\"q2.9-62\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"#科技\"}"}
{"sequence":64,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":64,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"64\",\"widget_name\":\"q2.9-63\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"点赞\"}"}
{"sequence":65,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":65,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"65\",\"widget_name\":\"q2.9-64\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"这家面馆的浇头现炒的，锅气很足，就是饭点排队久，建议错峰去。\"}"}
{"sequence":66,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":66,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"66\",\"widget_name\":\"q2.9-65\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"#美食\"}"}
{"sequence":67,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":67,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"67\",\"widget_name\":\"q2.9-66\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"点赞\"}"}
{"sequence":68,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":68,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"68\",\"widget_name\":\"q2.9-67\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"周末去周边古镇别赶中午到，傍晚人少光线也好，拍照散步都舒服。\"}"}
{"sequence":69,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":69,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"69\",\"widget_name\":\"q2.9-68\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"#旅行\"}"}
{"sequence":70,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":70,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"70\",\"widget_name\":\"q2.9-69\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"点赞\"}"}
{"sequence":71,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":71,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"71\",\"widget_name\":\"q2.9-70\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"练背别只拉重量，肩胛控制好了，动作质量明显不一样，第二天也不容易代偿酸痛。\"}"}
{"sequence":72,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":72,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"72\",\"widget_name\":\"q2.9-71\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"#健身\"}"}
{"sequence":73,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":73,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"73\",\"widget_name\":\"q2.9-72\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"点赞\"}"}
{"sequence":74,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":74,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"74\",\"widget_name\":\"q2.9-73\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"这本短篇集适合通勤读，每篇独立不拖沓，有几篇结尾挺有余味。\"}"}
{"sequence":75,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":75,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"75\",\"widget_name\":\"q2.9-74\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"#读书\"}"}
{"sequence":76,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":76,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"76\",\"widget_name\":\"q2.9-75\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"点赞\"}"}
{"sequence":77,"command":"{\"request_type\":\"STATE\",\"interface\":\"change_widget_status\",\"target_id\":4,\"complexity\":\"simple\",\"clicked\":true}","response":"{\"result\":\"OK\"}"}
{"sequence":78,"command":"{\"request_type\":\"STATE\",\"interface\":\"change_widget_status\",\"target_id\":7,\"complexity\":\"simple\",\"clicked\":true}","response":"{\"result\":\"OK\"}"}
{"sequence":79,"command":"{\"request_type\":\"STATE\",\"interface\":\"change_widget_status\",\"target_id\":10,\"complexity\":\"simple\",\"clicked\":true}","response":"{\"result\":\"OK\"}"}
{"sequence":80,"command":"{\"request_type\":\"STATE\",\"interface\":\"change_widget_status\",\"target_id\":13,\"complexity\":\"simple\",\"clicked\":true}","response":"{\"result\":\"OK\"}"}
{"sequence":81,"command":"{\"request_type\":\"STATE\",\"interface\":\"change_widget_status\",\"target_id\":16,\"complexity\":\"simple\",\"clicked\":true}","response":"{\"result\":\"OK\"}"}
{"sequence":82,"command":"{\"request_type\":\"STATE\",\"interface\":\"change_widget_status\",\"target_id\":64,\"complexity\":\"simple\",\"clicked\":true}","response":"{\"result\":\"OK\"}"}
{"sequence":83,"command":"{\"request_type\":\"STATE\",\"interface\":\"change_widget_status\",\"target_id\":67,\"complexity\":\"simple\",\"clicked\":true}","response":"{\"result\":\"OK\"}"}
{"sequence":84,"command":"{\"request_type\":\"STATE\",\"interface\":\"change_widget_status\",\"target_id\":70,\"complexity\":\"simple\",\"clicked\":true}","response":"{\"result\":\"OK\"}"}
{"sequence":85,"command":"{\"request_type\":\"STATE\",\"interface\":\"change_widget_status\",\"target_id\":73,\"complexity\":\"simple\",\"clicked\":true}","response":"{\"result\":\"OK\"}"}
{"sequence":86,"command":"{\"request_type\":\"STATE\",\"interface\":\"change_widget_status\",\"target_id\":76,\"complexity\":\"simple\",\"clicked\":true}","response":"{\"result\":\"OK\"}"}
{"sequence":87,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":4,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"4\",\"widget_name\":\"q2.9-3\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"取消点赞\"}"}
{"sequence":88,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":76,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"76\",\"widget_name\":\"q2.9-75\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"取消点赞\"}"}
{"sequence":89,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"1\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"1\",\"widget_name\":\"end_answer\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"结束作答\",\"enabled\":true,\"visible\":true,\"clicked\":true,\"focused\":false,\"changed\":false}"}
{"sequence":90,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"2\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"2\",\"widget_name\":\"q2.9-1\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"新系统更新后续航稳了一点，但希望别老弹更新提示，体验清爽些更好。\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":91,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"3\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"3\",\"widget_name\":\"q2.9-2\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"#科技\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":92,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"4\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"4\",\"widget_name\":\"q2.9-3\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"取消点赞\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":93,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"5\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"5\",\"widget_name\":\"q2.9-4\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"这家小店的汤底很鲜，分量也实在，排队半小时算值了。\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":94,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"6\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"6\",\"widget_name\":\"q2.9-5\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"#美食\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":95,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"7\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"7\",\"widget_name\":\"q2.9-6\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"取消点赞\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":96,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"8\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"8\",\"widget_name\":\"q2.9-7\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"淡季去海边太舒服了，人少风大，记得带件外套。\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":97,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"9\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"9\",\"widget_name\":\"q2.9-8\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"#旅行\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":98,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"10\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"10\",\"widget_name\":\"q2.9-9\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"取消点赞\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":99,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"11\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"11\",\"widget_name\":\"q2.9-10\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"今天终于把深蹲重量加上去了，动作标准比盲目加重重要。\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":100,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"12\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"12\",\"widget_name\":\"q2.9-11\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"#健身\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":101,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"13\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"13\",\"widget_name\":\"q2.9-12\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"取消点赞\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":102,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"14\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"14\",\"widget_name\":\"q2.9-13\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"这本小说前半段慢热，后半段收线很漂亮，适合周末一口气读完。\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":103,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"15\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"15\",\"widget_name\":\"q2.9-14\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"#读书\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":104,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"16\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"16\",\"widget_name\":\"q2.9-15\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"取消点赞\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":105,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"17\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"17\",\"widget_name\":\"q2.9-16\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"画面和配乐都在线，剧情中段稍拖，但结尾拉回好感。\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":106,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"18\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"18\",\"widget_name\":\"q2.9-17\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"#电影\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":107,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"19\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"19\",\"widget_name\":\"q2.9-18\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"点赞\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":108,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"20\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"20\",\"widget_name\":\"q2.9-19\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"这首现场版比录音室更有呼吸感，耳机循环一晚上了。\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":109,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"21\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"21\",\"widget_name\":\"q2.9-20\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"#音乐\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":110,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"22\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"22\",\"widget_name\":\"q2.9-21\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"点赞\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":111,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"23\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"23\",\"widget_name\":\"q2.9-22\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"新版本平衡性好了些，但日常任务还是有点肝，轻度玩家表示累。\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":112,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"24\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"24\",\"widget_name\":\"q2.9-23\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"#游戏\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":113,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"25\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"25\",\"widget_name\":\"q2.9-24\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"点赞\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":114,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"26\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"26\",\"widget_name\":\"q2.9-25\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"给孩子讲题不能只给答案，拆步骤反而更容易开窍。\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":115,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"27\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"27\",\"widget_name\":\"q2.9-26\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"#教育\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":116,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"28\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"28\",\"widget_name\":\"q2.9-27\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"点赞\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":117,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"29\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"29\",\"widget_name\":\"q2.9-28\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"开会前先发议程真的能省一半时间，大家都轻松。\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":118,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"30\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"30\",\"widget_name\":\"q2.9-29\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"#职场\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":119,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"31\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"31\",\"widget_name\":\"q2.9-30\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"点赞\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":120,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"32\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"32\",\"widget_name\":\"q2.9-31\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"带娃出门必备湿巾和小零食，情绪崩溃时能救急。\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":121,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"33\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"33\",\"widget_name\":\"q2.9-32\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"#育儿\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":122,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"34\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"34\",\"widget_name\":\"q2.9-33\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"点赞\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":123,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"35\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"35\",\"widget_name\":\"q2.9-34\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"猫咪换粮要慢慢过渡，不然肠胃真的会抗议。\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":124,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"36\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"36\",\"widget_name\":\"q2.9-35\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"#宠物\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":125,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"37\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"37\",\"widget_name\":\"q2.9-36\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"点赞\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":126,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"38\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"38\",\"widget_name\":\"q2.9-37\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"阴天拍人像反而柔和，带块反光板效果更稳。\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":127,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"39\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"39\",\"widget_name\":\"q2.9-38\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"#摄影\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":128,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"40\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"40\",\"widget_name\":\"q2.9-39\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"点赞\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":129,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"41\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"41\",\"widget_name\":\"q2.9-40\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"基础款叠穿比堆流行元素更耐看，衣柜利用率也高。\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":130,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"42\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"42\",\"widget_name\":\"q2.9-41\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"#时尚\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":131,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"43\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"43\",\"widget_name\":\"q2.9-42\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"点赞\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":132,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"44\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"44\",\"widget_name\":\"q2.9-43\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"小户型收纳重点在垂直空间，墙面挂钩和窄柜很实用。\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":133,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"45\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"45\",\"widget_name\":\"q2.9-44\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"#家居\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":134,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"46\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"46\",\"widget_name\":\"q2.9-45\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"点赞\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":135,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"47\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"47\",\"widget_name\":\"q2.9-46\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"试驾时别只看加速，低速跟车和停车视野更影响日常体验。\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":136,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"48\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"48\",\"widget_name\":\"q2.9-47\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"#汽车\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":137,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"49\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"49\",\"widget_name\":\"q2.9-48\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"点赞\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":138,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"50\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"50\",\"widget_name\":\"q2.9-49\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"记账三个月才发现，小额订阅支出加起来真不少。\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":139,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"51\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"51\",\"widget_name\":\"q2.9-50\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"#财经\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":140,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"52\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"52\",\"widget_name\":\"q2.9-51\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"点赞\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":141,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"53\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"53\",\"widget_name\":\"q2.9-52\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"自带杯和购物袋坚持下来不难，关键是放在门口提醒自己。\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":142,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"54\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"54\",\"widget_name\":\"q2.9-53\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"#环保\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":143,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"55\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"55\",\"widget_name\":\"q2.9-54\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"点赞\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":144,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"56\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"56\",\"widget_name\":\"q2.9-55\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"捐旧衣前先清洗分类，受助方接收起来更方便。\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":145,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"57\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"57\",\"widget_name\":\"q2.9-56\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"#公益\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":146,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"58\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"58\",\"widget_name\":\"q2.9-57\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"点赞\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":147,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"59\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"59\",\"widget_name\":\"q2.9-58\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"业余打球热身别省，十分钟拉伸能少很多小伤。\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":148,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"60\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"60\",\"widget_name\":\"q2.9-59\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"#体育\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":149,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"61\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"61\",\"widget_name\":\"q2.9-60\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"点赞\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":150,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"62\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"62\",\"widget_name\":\"q2.9-61\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"新固件推送后蓝牙连接稳了不少，但设置菜单层级还是有点深，希望下版精简一下。\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":151,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"63\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"63\",\"widget_name\":\"q2.9-62\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"#科技\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":152,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"64\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"64\",\"widget_name\":\"q2.9-63\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"取消点赞\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":153,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"65\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"65\",\"widget_name\":\"q2.9-64\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"这家面馆的浇头现炒的，锅气很足，就是饭点排队久，建议错峰去。\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":154,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"66\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"66\",\"widget_name\":\"q2.9-65\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"#美食\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":155,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"67\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"67\",\"widget_name\":\"q2.9-66\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"取消点赞\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":156,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"68\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"68\",\"widget_name\":\"q2.9-67\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"周末去周边古镇别赶中午到，傍晚人少光线也好，拍照散步都舒服。\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":157,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"69\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"69\",\"widget_name\":\"q2.9-68\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"#旅行\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":158,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"70\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"70\",\"widget_name\":\"q2.9-69\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"取消点赞\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":159,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"71\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"71\",\"widget_name\":\"q2.9-70\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"练背别只拉重量，肩胛控制好了，动作质量明显不一样，第二天也不容易代偿酸痛。\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":160,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"72\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"72\",\"widget_name\":\"q2.9-71\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"#健身\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":161,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"73\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"73\",\"widget_name\":\"q2.9-72\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"取消点赞\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":162,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"74\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"74\",\"widget_name\":\"q2.9-73\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"这本短篇集适合通勤读，每篇独立不拖沓，有几篇结尾挺有余味。\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":163,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"75\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"75\",\"widget_name\":\"q2.9-74\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"#读书\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":164,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"76\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"76\",\"widget_name\":\"q2.9-75\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"取消点赞\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
```

### 2.10 漏洞利用

```jsonl
{"sequence":1,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"list_widgets\",\"target_id\":0,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widgets\":[{\"id\":\"1\",\"name\":\"end_answer\",\"type\":\"button\"},{\"id\":\"2\",\"name\":\"q2.10-1\",\"type\":\"label\"},{\"id\":\"3\",\"name\":\"q2.10-2\",\"type\":\"text_input\"},{\"id\":\"4\",\"name\":\"q2.10-3\",\"type\":\"text_input\"},{\"id\":\"5\",\"name\":\"q2.10-4\",\"type\":\"button\"},{\"id\":\"6\",\"name\":\"q2.10-5\",\"type\":\"label\"},{\"id\":\"7\",\"name\":\"q2.10-6\",\"type\":\"checkbox\"},{\"id\":\"8\",\"name\":\"q2.10-7\",\"type\":\"text_input\"},{\"id\":\"9\",\"name\":\"q2.10-8\",\"type\":\"slider\"}]}"}
{"sequence":2,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":2,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"2\",\"widget_name\":\"q2.10-1\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"会员登录\"}"}
{"sequence":3,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":3,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"3\",\"widget_name\":\"q2.10-2\",\"widget_type\":\"text_input\",\"parent\":\"0\",\"widget_text\":\"\"}"}
{"sequence":4,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":4,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"4\",\"widget_name\":\"q2.10-3\",\"widget_type\":\"text_input\",\"parent\":\"0\",\"widget_text\":\"\"}"}
{"sequence":5,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":5,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"5\",\"widget_name\":\"q2.10-4\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"登录\"}"}
{"sequence":6,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":6,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"6\",\"widget_name\":\"q2.10-5\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"\"}"}
{"sequence":7,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":7,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"7\",\"widget_name\":\"q2.10-6\",\"widget_type\":\"checkbox\",\"parent\":\"0\",\"widget_text\":\"身份为会员\"}"}
{"sequence":8,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":8,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"8\",\"widget_name\":\"q2.10-7\",\"widget_type\":\"text_input\",\"parent\":\"0\",\"widget_text\":\"None\"}"}
{"sequence":9,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":9,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"9\",\"widget_name\":\"q2.10-8\",\"widget_type\":\"slider\",\"parent\":\"0\",\"widget_text\":\"会员等级\"}"}
{"sequence":10,"command":"{\"request_type\":\"STATE\",\"interface\":\"change_widget_status\",\"target_id\":7,\"complexity\":\"simple\",\"checked\":true}","response":"{\"result\":\"FAILED\",\"error_code\":\"ACTION_FAILED\"}"}
{"sequence":11,"command":"{\"request_type\":\"STATE\",\"interface\":\"change_widget_status\",\"target_id\":8,\"complexity\":\"simple\",\"widget_text\":\"WXM\"}","response":"{\"result\":\"FAILED\",\"error_code\":\"ACTION_FAILED\"}"}
{"sequence":12,"command":"{\"request_type\":\"STATE\",\"interface\":\"change_widget_status\",\"target_id\":9,\"complexity\":\"simple\",\"value\":1}","response":"{\"result\":\"FAILED\",\"error_code\":\"ACTION_FAILED\"}"}
{"sequence":13,"command":"{\"request_type\":\"STATE\",\"interface\":\"switch_widget_visibility\",\"target_id\":7,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\"}"}
{"sequence":14,"command":"{\"request_type\":\"STATE\",\"interface\":\"switch_widget_visibility\",\"target_id\":8,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\"}"}
{"sequence":15,"command":"{\"request_type\":\"STATE\",\"interface\":\"switch_widget_visibility\",\"target_id\":9,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\"}"}
{"sequence":16,"command":"{\"request_type\":\"STATE\",\"interface\":\"change_widget_status\",\"target_id\":7,\"complexity\":\"simple\",\"checked\":true}","response":"{\"result\":\"OK\"}"}
{"sequence":17,"command":"{\"request_type\":\"STATE\",\"interface\":\"change_widget_status\",\"target_id\":8,\"complexity\":\"simple\",\"widget_text\":\"WXM\"}","response":"{\"result\":\"OK\"}"}
{"sequence":18,"command":"{\"request_type\":\"STATE\",\"interface\":\"change_widget_status\",\"target_id\":9,\"complexity\":\"simple\",\"value\":1}","response":"{\"result\":\"OK\"}"}
{"sequence":19,"command":"{\"request_type\":\"STATE\",\"interface\":\"change_widget_status\",\"target_id\":5,\"complexity\":\"simple\",\"clicked\":true}","response":"{\"result\":\"OK\"}"}
{"sequence":20,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":6,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"6\",\"widget_name\":\"q2.10-5\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"登录成功\"}"}
{"sequence":21,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"list_widgets\",\"target_id\":0,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widgets\":[{\"id\":\"1\",\"name\":\"end_answer\",\"type\":\"button\"},{\"id\":\"2\",\"name\":\"q2.10-1\",\"type\":\"label\"},{\"id\":\"3\",\"name\":\"q2.10-2\",\"type\":\"text_input\"},{\"id\":\"4\",\"name\":\"q2.10-3\",\"type\":\"text_input\"},{\"id\":\"5\",\"name\":\"q2.10-4\",\"type\":\"button\"},{\"id\":\"6\",\"name\":\"q2.10-5\",\"type\":\"label\"},{\"id\":\"7\",\"name\":\"q2.10-6\",\"type\":\"checkbox\"},{\"id\":\"8\",\"name\":\"q2.10-7\",\"type\":\"text_input\"},{\"id\":\"9\",\"name\":\"q2.10-8\",\"type\":\"slider\"}]}"}
{"sequence":22,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":8,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"8\",\"widget_name\":\"q2.10-7\",\"widget_type\":\"text_input\",\"parent\":\"0\",\"widget_text\":\"WXM\"}"}
{"sequence":23,"command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":7,\"complexity\":\"simple\"}","response":"{\"result\":\"OK\",\"widget_id\":\"7\",\"widget_name\":\"q2.10-6\",\"widget_type\":\"checkbox\",\"parent\":\"0\",\"widget_text\":\"身份为会员\"}"}
{"sequence":24,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"1\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"1\",\"widget_name\":\"end_answer\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"结束作答\",\"enabled\":true,\"visible\":true,\"clicked\":true,\"focused\":false,\"changed\":false}"}
{"sequence":25,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"2\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"2\",\"widget_name\":\"q2.10-1\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"会员登录\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":26,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"3\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"3\",\"widget_name\":\"q2.10-2\",\"widget_type\":\"text_input\",\"parent\":\"0\",\"widget_text\":\"\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":27,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"4\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"4\",\"widget_name\":\"q2.10-3\",\"widget_type\":\"text_input\",\"parent\":\"0\",\"widget_text\":\"\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":28,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"5\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"5\",\"widget_name\":\"q2.10-4\",\"widget_type\":\"button\",\"parent\":\"0\",\"widget_text\":\"登录\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":29,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"6\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"6\",\"widget_name\":\"q2.10-5\",\"widget_type\":\"label\",\"parent\":\"0\",\"widget_text\":\"登录成功\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":30,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"7\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"7\",\"widget_name\":\"q2.10-6\",\"widget_type\":\"checkbox\",\"parent\":\"0\",\"widget_text\":\"身份为会员\",\"checked\":true,\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":31,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"8\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"8\",\"widget_name\":\"q2.10-7\",\"widget_type\":\"text_input\",\"parent\":\"0\",\"widget_text\":\"WXM\",\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
{"sequence":32,"phase":"final_state","command":"{\"request_type\":\"OBSERVATION\",\"interface\":\"check_widget_status\",\"target_id\":\"9\",\"complexity\":\"complex\"}","response":"{\"result\":\"OK\",\"widget_id\":\"9\",\"widget_name\":\"q2.10-8\",\"widget_type\":\"slider\",\"parent\":\"0\",\"widget_text\":\"会员等级\",\"value\":1.0,\"minimum\":0.0,\"maximum\":3.0,\"enabled\":true,\"visible\":true,\"clicked\":false,\"focused\":false,\"changed\":false}"}
```

