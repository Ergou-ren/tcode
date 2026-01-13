M3 Task: LSP JSON-RPC Transport / M3 任务: LSP JSON-RPC 传输

Chinese (中文)

任务目标
- 实现 JSON-RPC 传输与基础请求/响应。

范围
- 消息头部解析 (Content-Length)
- JSON-RPC 请求/响应结构
- initialize/shutdown/exit 流程

交付物
- 传输层与编码/解码
- 最小握手流程

参考
- docs/crates/core/lsp/overview.md
- docs/crates/tui/event-flow.md

实现记录
- Code: crates/core/src/lsp.rs
- Doc: docs/crates/core/lsp/transport.md

English

Goal
- Implement JSON-RPC transport and basic request/response flow.

Scope
- Header parsing (Content-Length)
- JSON-RPC request/response structure
- initialize/shutdown/exit flow

Deliverables
- Transport layer with encode/decode
- Minimal handshake flow

References
- docs/crates/core/lsp/overview.md
- docs/crates/tui/event-flow.md

Implementation
- Code: crates/core/src/lsp.rs
- Doc: docs/crates/core/lsp/transport.md
