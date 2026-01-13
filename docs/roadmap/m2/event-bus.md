M2 Task: Event Bus v1 / M2 任务: 事件总线 v1

Chinese (中文)

任务目标
- 提供最小事件发布/订阅能力，用于模块间通信。

范围
- Event 类型定义
- 订阅/发布 API
- 同步事件分发（初版）

交付物
- Event 类型与总线接口
- 最小订阅/发布示例

参考
- docs/crates/tui/event-flow.md
- docs/crates/tui/command-system.md

实现记录
- Code: crates/core/src/modules.rs
- Doc: docs/crates/core/modules/event-bus.md

English

Goal
- Provide minimal publish/subscribe capability for module communication.

Scope
- Event type definitions
- Subscribe/publish API
- Synchronous dispatch (initial)

Deliverables
- Event types and bus interface
- Minimal subscribe/publish example

References
- docs/crates/tui/event-flow.md
- docs/crates/tui/command-system.md

Implementation
- Code: crates/core/src/modules.rs
- Doc: docs/crates/core/modules/event-bus.md
