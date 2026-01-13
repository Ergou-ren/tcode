M3 Task: Go-to Definition / M3 任务: 跳转定义

Chinese (中文)

任务目标
- 发送并处理跳转定义请求。

范围
- 请求与响应处理
- 跳转目标解析
- 与编辑视图联动

交付物
- 最小跳转定义流程
- 跳转结果处理

参考
- docs/crates/tui/event-flow.md
- docs/crates/tui/command-system.md

实现记录
- Code: crates/core/src/lsp.rs
- Doc: docs/crates/core/lsp/goto-definition.md
- Doc: docs/crates/app/m3-3-goto-definition.md

当前行为
- 打开目标文件并定位光标

English

Goal
- Request and handle go-to definition.

Scope
- Request/response handling
- Target resolution
- Editor view navigation wiring

Deliverables
- Minimal go-to definition flow
- Target handling

References
- docs/crates/tui/event-flow.md
- docs/crates/tui/command-system.md

Implementation
- Code: crates/core/src/lsp.rs
- Doc: docs/crates/core/lsp/goto-definition.md
- Doc: docs/crates/app/m3-3-goto-definition.md

Current Behavior
- Opens target file and moves cursor
