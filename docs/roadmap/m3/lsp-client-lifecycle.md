M3 Task: LSP Client Lifecycle / M3 任务: LSP 客户端生命周期

Chinese (中文)

任务目标
- 启动/停止语言服务器并管理会话状态。

范围
- 进程启动与退出
- 初始化/关闭流程
- 最小状态机

交付物
- LSP 客户端状态管理
- 生命周期流程文档

参考
- docs/crates/tui/event-flow.md
- docs/crates/tui/state-model.md

目标服务器
- rust-analyzer (Rust)
- clangd (C/C++)

策略
- 自动启动: 打开支持文件类型时默认启动

实现记录
- Code: crates/core/src/lsp.rs
- Doc: docs/crates/core/lsp/client-lifecycle.md
- Doc: docs/crates/app/m3-1-lsp-client-lifecycle.md

English

Goal
- Start/stop language server and manage session state.

Scope
- Process startup and shutdown
- Initialize/exit flow
- Minimal state machine

Deliverables
- LSP client state management
- Lifecycle flow documentation

References
- docs/crates/tui/event-flow.md
- docs/crates/tui/state-model.md

Target servers
- rust-analyzer (Rust)
- clangd (C/C++)

Policy
- Auto-start when opening supported file types

Implementation
- Code: crates/core/src/lsp.rs
- Doc: docs/crates/core/lsp/client-lifecycle.md
- Doc: docs/crates/app/m3-1-lsp-client-lifecycle.md
