M3-1: LSP Client Lifecycle / M3-1: LSP 客户端生命周期

Chinese (中文)

目的
- 通过命令面板启动/停止 LSP 客户端。

实现位置
- 代码: crates/app/src/main.rs
- 依赖: crates/core/src/lsp.rs

命令
- lspstart: 启动 LSP（根据文件类型选择 rust-analyzer/clangd）
- lspstop: 停止 LSP

自动启动
- 打开支持的文件类型时默认启动 LSP

English

Purpose
- Start/stop the LSP client via the command palette.

Location
- Code: crates/app/src/main.rs
- Depends on: crates/core/src/lsp.rs

Commands
- lspstart: start LSP (select rust-analyzer/clangd by file type)
- lspstop: stop LSP

Auto Start
- LSP starts by default when opening supported file types
