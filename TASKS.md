Tasks / 任务列表

Chinese (中文)

M0: 调研与原型

待办
- (空)

进行中
- M0-4 跨平台烟囱测试
  - 文档: docs/roadmap/m0/cross-platform-smoke.md
  - 验收: Linux/macOS/Windows 最小运行通过，记录差异

已完成
- M0-1 TUI 渲染循环原型
  - 文档: docs/roadmap/m0/tui-render-loop.md
  - 验收: 最小渲染循环可运行，含基础布局与刷新

- M0-2 输入处理与键位捕获
  - 文档: docs/roadmap/m0/input-handling.md
  - 验收: 可捕获键盘输入与组合键；支持退出流程

- M0-3 缓冲区模型与光标操作
  - 文档: docs/roadmap/m0/buffer-model.md
  - 验收: 支持插入/删除/移动，光标行列计算正确

M1: 最小核心

待办
- (空)

进行中
- (空)

已完成
- M1-1 编辑视图与缓冲区集成
  - 文档: docs/roadmap/m1/editor-view-buffer.md
  - 验收: 缓冲区内容与光标在主视图渲染

- M1-2 文件打开/保存
  - 文档: docs/roadmap/m1/file-io.md
  - 验收: 打开/保存命令可用，错误可提示

- M1-3 基础编辑命令
  - 文档: docs/roadmap/m1/editing-commands.md
  - 验收: 插入/删除/换行/移动与输入绑定

- M1-4 命令面板与键位配置
  - 文档: docs/roadmap/m1/command-palette-keymap.md
  - 验收: 命令注册可用，支持最小键位配置

- M1-5 状态栏
  - 文档: docs/roadmap/m1/status-bar.md
  - 验收: 展示文件名/光标位置/模式

- M1-6 Tree-sitter 高亮
  - 文档: docs/roadmap/m1/tree-sitter-highlighting.md
  - 验收: 至少 2-3 种语言高亮

- M1-7 多缓冲区标签
  - 文档: docs/roadmap/m1/multi-buffer-tabs.md
  - 验收: 顶部标签栏展示多个缓冲区并支持切换

- M1-8 文件树导航
  - 文档: docs/roadmap/m1/file-tree-navigation.md
  - 验收: 文件树可浏览目录并打开文件

M2: 模块系统 v1

待办
- (空)

进行中
- (空)

已完成
- M2-1 模块生命周期与注册
  - 文档: docs/roadmap/m2/module-lifecycle-registry.md
  - 验收: 模块 trait 与注册表 API 可用

- M2-2 事件总线 v1
  - 文档: docs/roadmap/m2/event-bus.md
  - 验收: 事件发布/订阅可用

- M2-4 模块事件契约
  - 文档: docs/roadmap/m2/module-event-contracts.md
  - 验收: 事件类型与负载契约清晰可用

- M2-3 模块宿主集成
  - 文档: docs/roadmap/m2/module-host-integration.md
  - 验收: 应用可加载模块并分发事件

M3: LSP v1

待办
- (空)

进行中
- (空)

已完成
- M3-1 LSP 客户端生命周期
  - 文档: docs/roadmap/m3/lsp-client-lifecycle.md
  - 验收: 客户端生命周期可启动/停止

- M3-2 诊断
  - 文档: docs/roadmap/m3/diagnostics.md
  - 验收: 诊断可接收与存储

- M3-3 跳转定义
  - 文档: docs/roadmap/m3/goto-definition.md
  - 验收: 可发起并处理跳转定义

- M3-4 LSP JSON-RPC 传输
  - 文档: docs/roadmap/m3/lsp-transport.md
  - 验收: JSON-RPC 传输与 initialize/shutdown 流程

- M3 诊断列表面板
  - 文档: docs/roadmap/m3/diagnostics.md
  - 验收: 诊断列表可浏览与跳转

M4: 稳定性与体验

待办
- (空)

进行中
- (空)

已完成
- M4-1 性能与渲染保护
  - 文档: docs/roadmap/m4/performance.md
  - 验收: 渲染节流与最小性能指标

- M4-2 大文件处理
  - 文档: docs/roadmap/m4/large-file-handling.md
  - 验收: 大文件模式与可配置阈值

- M4-3 体验打磨
  - 文档: docs/roadmap/m4/ux-polish.md
  - 验收: 清晰模式指示与错误显示

未来（低优先级）
- 大文件可编辑模式（>1GB）
  - 文档: docs/roadmap/m4/large-file-handling.md
  - 目标: 分块加载 + 行索引 + 局部编辑缓冲 + 增量保存

English

M0: Discovery and Prototyping

Todo
- (none)

In Progress
- M0-4 Cross-platform smoke tests
  - Doc: docs/roadmap/m0/cross-platform-smoke.md
  - Acceptance: Minimal run on Linux/macOS/Windows; differences recorded

Done
- M0-1 TUI render loop prototype
  - Doc: docs/roadmap/m0/tui-render-loop.md
  - Acceptance: Minimal render loop runs with basic layout and refresh

- M0-2 Input handling and key capture
  - Doc: docs/roadmap/m0/input-handling.md
  - Acceptance: Capture keyboard input and chords; exit flow works

- M0-3 Buffer model and cursor operations
  - Doc: docs/roadmap/m0/buffer-model.md
  - Acceptance: Insert/delete/move works; row/column correct

M1: Minimal Core

Todo
- (none)

In Progress
- (none)

Done
- M1-1 Editor view and buffer integration
  - Doc: docs/roadmap/m1/editor-view-buffer.md
  - Acceptance: Render buffer content and cursor in main view

- M1-2 File open/save
  - Doc: docs/roadmap/m1/file-io.md
  - Acceptance: Open/save commands work with error messaging

- M1-3 Basic editing commands
  - Doc: docs/roadmap/m1/editing-commands.md
  - Acceptance: Insert/delete/newline/move wired to input

- M1-4 Command palette and keymap
  - Doc: docs/roadmap/m1/command-palette-keymap.md
  - Acceptance: Command registry works with minimal keymap config

- M1-5 Status bar
  - Doc: docs/roadmap/m1/status-bar.md
  - Acceptance: Shows file name/cursor position/mode

- M1-6 Tree-sitter highlighting
  - Doc: docs/roadmap/m1/tree-sitter-highlighting.md
  - Acceptance: Highlight at least 2-3 languages

- M1-7 Multi-buffer tabs
  - Doc: docs/roadmap/m1/multi-buffer-tabs.md
  - Acceptance: Show multiple buffers in the top bar and support switching

- M1-8 File tree navigation
  - Doc: docs/roadmap/m1/file-tree-navigation.md
  - Acceptance: Browse directories and open files from the tree

M2: Module System v1

Todo
- (none)

In Progress
- (none)

Done
- M2-1 Module lifecycle and registry
  - Doc: docs/roadmap/m2/module-lifecycle-registry.md
  - Acceptance: Module trait and registry API available

- M2-2 Event bus v1
  - Doc: docs/roadmap/m2/event-bus.md
  - Acceptance: Publish/subscribe works

- M2-4 Module event contracts
  - Doc: docs/roadmap/m2/module-event-contracts.md
  - Acceptance: Clear event types and payload contracts

- M2-3 Module host integration
  - Doc: docs/roadmap/m2/module-host-integration.md
  - Acceptance: App loads modules and dispatches events

M3: LSP v1

Todo
- (none)

In Progress
- (none)

Done
- M3-1 LSP client lifecycle
  - Doc: docs/roadmap/m3/lsp-client-lifecycle.md
  - Acceptance: Client can start/stop

- M3-2 Diagnostics
  - Doc: docs/roadmap/m3/diagnostics.md
  - Acceptance: Diagnostics can be received and stored

- M3-3 Go-to definition
  - Doc: docs/roadmap/m3/goto-definition.md
  - Acceptance: Request/response flow works

- M3-4 LSP JSON-RPC transport
  - Doc: docs/roadmap/m3/lsp-transport.md
  - Acceptance: JSON-RPC transport with initialize/shutdown

- M3 Diagnostics panel
  - Doc: docs/roadmap/m3/diagnostics.md
  - Acceptance: Diagnostics list browse and jump

M4: Stability and UX

Todo
- (none)

In Progress
- (none)

Done
- M4-1 Performance and rendering safeguards
  - Doc: docs/roadmap/m4/performance.md
  - Acceptance: Render throttling and minimal metrics

- M4-2 Large file handling
  - Doc: docs/roadmap/m4/large-file-handling.md
  - Acceptance: Large-file mode with configurable threshold

- M4-3 UX polish
  - Doc: docs/roadmap/m4/ux-polish.md
  - Acceptance: Clear mode indicators and error display

Future (low priority)
- Editable large-file mode (>1GB)
  - Doc: docs/roadmap/m4/large-file-handling.md
  - Goal: chunked loading + line index + local edit buffer + incremental save
