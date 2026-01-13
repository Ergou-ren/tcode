Module Event Contracts / 模块事件契约

Chinese (中文)

目标
- 约定模块事件类型与负载字段。

内容
- 事件名称与语义
- 负载字段定义
- 版本兼容策略

事件类型 (v1)
- Input: 输入事件（payload 为字符串）
- BufferChanged: 缓冲区变化（payload 为字符串摘要）
- Tick: 定时事件（payload 可为空）
- Custom: 自定义事件（payload 为字符串）

版本策略
- Event.version 初始为 1
- 只允许向后兼容的字段扩展

实现位置
- Code: crates/core/src/modules.rs

English

Goal
- Define module event types and payload fields.

Contents
- Event names and semantics
- Payload field definitions
- Version compatibility strategy

Event Types (v1)
- Input: input event (payload string)
- BufferChanged: buffer changed (payload summary)
- Tick: timer event (payload optional)
- Custom: custom event (payload string)

Versioning
- Event.version starts at 1
- Only backward-compatible field additions

Location
- Code: crates/core/src/modules.rs
