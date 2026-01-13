LSP Client Lifecycle / LSP 客户端生命周期

Chinese (中文)

目标
- 定义 LSP 客户端的启动与停止流程。

接口
- start(): 启动语言服务器进程
- stop(): 停止语言服务器进程
- state(): 获取当前状态

实现位置
- Code: crates/core/src/lsp.rs

English

Goal
- Define LSP client start/stop lifecycle.

API
- start(): start language server process
- stop(): stop language server process
- state(): get current state

Location
- Code: crates/core/src/lsp.rs
