M3 Task: Diagnostics / M3 任务: 诊断

Chinese (中文)

任务目标
- 接收并存储来自 LSP 的诊断信息。

范围
- Diagnostics 数据结构
- 更新与清理逻辑
- 与 UI 状态连接

交付物
- 诊断存储与更新流程
- 最小 UI 展示接口

参考
- docs/crates/tui/state-model.md
- docs/crates/tui/event-flow.md

实现记录
- Code: crates/core/src/lsp.rs
- Doc: docs/crates/core/lsp/diagnostics.md
- Doc: docs/crates/app/m3-2-diagnostics.md

诊断触发策略
- 当前: 保存时触发（didSave）
- 未来: 输入时触发（didChange + 节流）

诊断列表面板
- 打开: diaglist
- 关闭: diagclose
- 选择: diagnext/diagprev 或 j/k
- 跳转: diagopen 或 Enter
- 快捷: ]d / [d 直接跳转下一条/上一条

English

Goal
- Receive and store diagnostics from LSP.

Scope
- Diagnostics data structures
- Update and clear logic
- Wiring to UI state

Deliverables
- Diagnostics storage and update flow
- Minimal UI display interface

References
- docs/crates/tui/state-model.md
- docs/crates/tui/event-flow.md

Implementation
- Code: crates/core/src/lsp.rs
- Doc: docs/crates/core/lsp/diagnostics.md
- Doc: docs/crates/app/m3-2-diagnostics.md

Trigger Strategy
- Current: on save (didSave)
- Future: on type (didChange + throttling)

Diagnostics Panel
- Open: diaglist
- Close: diagclose
- Select: diagnext/diagprev or j/k
- Jump: diagopen or Enter
- Shortcut: ]d / [d jump next/previous directly
