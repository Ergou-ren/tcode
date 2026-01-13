Core LSP Overview / 核心 LSP 概览

Chinese (中文)

目标
- 定义核心 LSP 客户端的职责与边界。

组成
- LspClient: 负责语言服务器进程生命周期
- LspState: 客户端状态机
- Servers: rust-analyzer (Rust), clangd (C/C++)

English

Goal
- Define responsibilities and boundaries of the core LSP client.

Components
- LspClient: manages language server process lifecycle
- LspState: client state machine
- Servers: rust-analyzer (Rust), clangd (C/C++)
