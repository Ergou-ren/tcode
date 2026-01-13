Roadmap / 路线图

Chinese (中文)

M0: 调研与原型（任务拆分）

目标: 验证最小可运行的终端 IDE 核心环节，为后续模块化奠定基础。

任务列表
1) TUI 渲染循环原型
- 说明: 证明 ratatui + crossterm 的最小渲染循环可行。
- 产出: 可运行的 demo，展示基本布局和刷新逻辑。
- 对应文档: docs/roadmap/m0/tui-render-loop.md

2) 输入处理与键位捕获
- 说明: 完成键盘输入、组合键解析、退出逻辑的最小样例。
- 产出: 输入事件记录与基础键位映射示例。
- 对应文档: docs/roadmap/m0/input-handling.md

3) 缓冲区模型与光标操作
- 说明: 验证最小文本缓冲区（插入、删除、移动）逻辑。
- 产出: 独立的 buffer 逻辑与基础编辑测试样例。
- 对应文档: docs/roadmap/m0/buffer-model.md

4) 跨平台烟囱测试
- 说明: 在 Linux/macOS/Windows 上进行最小运行验证。
- 产出: 兼容性问题记录与初步处理方案。
- 对应文档: docs/roadmap/m0/cross-platform-smoke.md

M1: 最小核心（任务拆分）

目标: 提供可用的最小编辑核心与基础 UI 组件。

任务列表
1) 编辑视图与缓冲区集成
- 说明: 渲染缓冲区内容与光标。
- 产出: 连接 Buffer 模型的编辑视图。
- 对应文档: docs/roadmap/m1/editor-view-buffer.md

2) 文件打开/保存
- 说明: 文件加载到缓冲区并写回磁盘。
- 产出: 打开/保存命令与错误处理。
- 对应文档: docs/roadmap/m1/file-io.md

3) 基础编辑命令
- 说明: 插入/删除/换行/移动与输入绑定。
- 产出: 核心编辑动作的键位映射。
- 对应文档: docs/roadmap/m1/editing-commands.md

4) 命令面板与键位配置
- 说明: 最小命令注册与可配置键位。
- 产出: 命令面板 UI 与键位配置文件。
- 对应文档: docs/roadmap/m1/command-palette-keymap.md

5) 状态栏
- 说明: 显示文件名、光标位置与模式。
- 产出: 状态栏组件与更新逻辑。
- 对应文档: docs/roadmap/m1/status-bar.md

6) Tree-sitter 高亮
- 说明: 使用 tree-sitter 为 2-3 种语言高亮。
- 产出: 编辑视图内的语法高亮管线。
- 对应文档: docs/roadmap/m1/tree-sitter-highlighting.md

M2: 模块系统 v1（任务拆分）

目标: 提供最小稳定模块系统，包含生命周期与事件通信。

任务列表
1) 模块生命周期与注册
- 说明: 定义模块 trait、生命周期与注册表。
- 产出: 核心模块接口与注册 API。
- 对应文档: docs/roadmap/m2/module-lifecycle-registry.md

2) 事件总线 v1
- 说明: 实现最小事件总线用于模块通信。
- 产出: 事件类型与发布/订阅 API。
- 对应文档: docs/roadmap/m2/event-bus.md

3) 模块宿主集成
- 说明: 在应用启动与运行中挂载模块系统。
- 产出: 应用加载模块并分发事件。
- 对应文档: docs/roadmap/m2/module-host-integration.md

4) 模块事件契约
- 说明: 规范模块事件类型与负载格式。
- 产出: 事件契约与兼容性规则。
- 对应文档: docs/roadmap/m2/module-event-contracts.md

M3: LSP v1（任务拆分）

目标: 提供最小 LSP 客户端，支持诊断与跳转。

任务列表
1) LSP 客户端生命周期
- 说明: 启动/停止语言服务器并管理会话状态。
- 产出: LSP 客户端状态机与进程管理。
- 对应文档: docs/roadmap/m3/lsp-client-lifecycle.md

2) 诊断
- 说明: 接收并存储来自服务器的诊断信息。
- 产出: 诊断存储与更新流程。
- 对应文档: docs/roadmap/m3/diagnostics.md

3) 跳转定义
- 说明: 发送并处理定义跳转请求。
- 产出: 最小跳转定义流程。
- 对应文档: docs/roadmap/m3/goto-definition.md

4) LSP JSON-RPC 传输
- 说明: 实现 JSON-RPC 消息传输与基础方法调用。
- 产出: 传输层与 initialize/shutdown 流程。
- 对应文档: docs/roadmap/m3/lsp-transport.md

M4: 稳定性与体验（任务拆分）

目标: 改善性能、大文件处理与用户体验打磨。

任务列表
1) 性能与渲染保护
- 说明: 增加节流并避免昂贵重绘。
- 产出: 渲染节流与基础性能钩子。
- 对应文档: docs/roadmap/m4/performance.md

2) 大文件处理
- 说明: 避免大缓冲区导致卡顿。
- 产出: 大文件模式（降级特性）与限制策略。
- 对应文档: docs/roadmap/m4/large-file-handling.md

3) 体验打磨
- 说明: 改善状态栏、错误展示与模式指示。
- 产出: 清晰的模式展示、错误 UI、快捷键一致性。
- 对应文档: docs/roadmap/m4/ux-polish.md

English

M0: Discovery and Prototyping (Task Breakdown)

Goal: Validate the minimal runnable core loop for a terminal IDE to support later modularization.

Task List
1) TUI render loop prototype
- Summary: Prove a minimal render loop using ratatui + crossterm.
- Output: Runnable demo showing basic layout and refresh logic.
- Doc: docs/roadmap/m0/tui-render-loop.md

2) Input handling and key capture
- Summary: Implement keyboard input, chord parsing, and exit flow.
- Output: Input event log and a basic keymap example.
- Doc: docs/roadmap/m0/input-handling.md

3) Buffer model and cursor operations
- Summary: Validate minimal text buffer (insert/delete/move).
- Output: Standalone buffer logic with basic edit tests.
- Doc: docs/roadmap/m0/buffer-model.md

4) Cross-platform smoke tests
- Summary: Minimal run validation on Linux/macOS/Windows.
- Output: Compatibility notes and initial fixes.
- Doc: docs/roadmap/m0/cross-platform-smoke.md

M1: Minimal Core (Task Breakdown)

Goal: Deliver a usable minimal editor core with basic UX elements.

Task List
1) Editor view and buffer integration
- Summary: Render buffer content and cursor in the main view.
- Output: Basic editor view wired to Buffer model.
- Doc: docs/roadmap/m1/editor-view-buffer.md

2) File open/save
- Summary: Load file into buffer and write buffer to disk.
- Output: Open/save commands and error handling.
- Doc: docs/roadmap/m1/file-io.md

3) Basic editing commands
- Summary: Insert/delete/newline and movement wired to input.
- Output: Keymap for core editing actions.
- Doc: docs/roadmap/m1/editing-commands.md

4) Command palette and keymap config
- Summary: Minimal command registry and configurable key bindings.
- Output: Command palette UI and a keymap file.
- Doc: docs/roadmap/m1/command-palette-keymap.md

5) Status bar
- Summary: Show file name, cursor position, and mode.
- Output: Status bar widget and update hooks.
- Doc: docs/roadmap/m1/status-bar.md

6) Tree-sitter highlighting
- Summary: Highlight 2-3 languages using tree-sitter.
- Output: Syntax highlighting pipeline in editor view.
- Doc: docs/roadmap/m1/tree-sitter-highlighting.md

M2: Module System v1 (Task Breakdown)

Goal: Introduce a minimal, stable module system with lifecycle and events.

Task List
1) Module lifecycle and registry
- Summary: Define module trait, lifecycle, and registry.
- Output: Core module interfaces and registry API.
- Doc: docs/roadmap/m2/module-lifecycle-registry.md

2) Event bus v1
- Summary: Implement a minimal event bus for module communication.
- Output: Event types and publish/subscribe API.
- Doc: docs/roadmap/m2/event-bus.md

3) Module host integration
- Summary: Wire the module system into app startup and runtime.
- Output: App bootstraps modules and dispatches events.
- Doc: docs/roadmap/m2/module-host-integration.md

4) Module event contracts
- Summary: Define event types and payload contracts for modules.
- Output: Event contract spec and compatibility rules.
- Doc: docs/roadmap/m2/module-event-contracts.md

M3: LSP v1 (Task Breakdown)

Goal: Provide a minimal LSP client with diagnostics and navigation.

Task List
1) LSP client lifecycle
- Summary: Start/stop language server and manage session state.
- Output: LSP client state machine and process management.
- Doc: docs/roadmap/m3/lsp-client-lifecycle.md

2) Diagnostics
- Summary: Receive and store diagnostics from the server.
- Output: Diagnostics storage and update flow.
- Doc: docs/roadmap/m3/diagnostics.md

3) Go-to definition
- Summary: Request and handle definition navigation.
- Output: Minimal go-to definition flow.
- Doc: docs/roadmap/m3/goto-definition.md

4) LSP JSON-RPC transport
- Summary: Implement JSON-RPC transport and basic method calls.
- Output: Transport layer with initialize/shutdown flow.
- Doc: docs/roadmap/m3/lsp-transport.md

M4: Stability and UX (Task Breakdown)

Goal: Improve performance, large-file handling, and user experience polish.

Task List
1) Performance and rendering safeguards
- Summary: Add throttling and avoid expensive redraws.
- Output: Render throttling and basic profiling hooks.
- Doc: docs/roadmap/m4/performance.md

2) Large file handling
- Summary: Prevent slowdowns on large buffers.
- Output: Large-file mode (reduced features) and limits.
- Doc: docs/roadmap/m4/large-file-handling.md

3) UX polish
- Summary: Improve status bar, errors, and mode indicators.
- Output: Clear mode status, errors in UI, consistent shortcuts.
- Doc: docs/roadmap/m4/ux-polish.md
