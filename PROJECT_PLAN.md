Terminal IDE Project Plan (Rust) / 终端 IDE 项目计划书（Rust）

Chinese (中文)

1) 愿景与目标
- 构建轻量、模块化的终端 IDE，功能可比 Neovim，但核心更小、更可控。
- 核心稳定且文档完善，非核心功能全部模块化。
- 支持 Linux / macOS / Windows 跨平台。

2) 非目标
- 短期内替代所有 Neovim 功能。
- 在核心不稳定时扩张插件生态。
- 早期支持 GUI。

3) 技术栈（已选）
- 语言: Rust（stable）
- TUI: ratatui + crossterm
- 语法解析: tree-sitter（增量解析）
- LSP: 兼容 rust-analyzer 的客户端（使用 lsp-types，后期推进）
- 配置: TOML 为主；必要时可选 Lua 或 WASM 扩展
- 异步: 仅在 LSP 与后台任务需要时引入 Tokio

4) 架构概览
- 核心
  - 缓冲区模型、rope 文本存储、撤销/重做
  - 渲染循环、输入处理、命令路由
  - 事件总线用于模块通信
  - 配置与键位管理
- 模块（隔离）
  - 文件树、搜索、诊断、LSP、终端面板
  - 生命周期: init/start/stop/dispose
  - 通过事件与命令通信，避免直接调用
- 插件模型
  - 阶段 1: 进程内模块（Rust crate）快速迭代
  - 阶段 2: 可选进程外插件（RPC）隔离崩溃与性能风险

5) 文档体系（长期跟踪）
- 文档按功能/模块组织；每个任务都有对应文档，便于长期维护。
- 中英文双语文档，存放于同文件或相邻文件，清晰分段。
- 文档路径镜像代码路径，例如 src/tui 对应 docs/tui。
- docs/00-roadmap.md: 里程碑与阶段路线
- docs/01-architecture.md: 核心设计与数据流
- docs/modules/: 模块规格说明
- docs/implementation/: 设计决策与实现细节
- docs/user/: 使用、配置、键位、FAQ
- docs/dev/: 构建、贡献、发布流程
- docs/testing/: 测试与基准
- TASKS.md: 任务列表（待办/进行/完成，含责任人和链接）

6) 里程碑（阶段）
M0: 调研与原型
- 验证 TUI 循环、输入处理、基础缓冲区模型
- Linux/macOS/Windows 烟囱测试

M1: 最小核心（MVP）
- 文件打开/保存、缓冲区、光标、选择、基础编辑
- 命令面板、键位配置、基础状态栏
- 基于 tree-sitter 的语法高亮（2-3 种语言）

M2: 模块系统 v1
- 事件总线、模块生命周期、模块注册
- 文件树与搜索模块

M3: LSP v1
- LSP 生命周期、诊断、跳转定义
- 后台任务管理与取消

M4: 稳定性与体验
- 性能调优、大文件处理、UI 细节打磨
- 文档与上手流程完善

M5: 插件隔离（可选）
- 进程外插件宿主与 RPC 协议
- 插件沙箱与故障隔离

7) 仓库结构（建议）
- crates/core/         (缓冲区、事件、配置)
- crates/tui/          (渲染、组件)
- crates/modules/      (file-tree, search, lsp)
- crates/app/          (可执行程序与装配)
- docs/               (设计、实现、使用)
- TASKS.md

8) 风险与对策
- 跨平台输入行为不一致
  - 对策: 尽早在 Windows 上测试，抽象兼容层
- 插件稳定性与隔离
  - 对策: 分阶段插件模型，后期引入 RPC
- 大文件性能
  - 对策: rope 缓冲区、增量解析、基准测试

9) 近期下一步
- 建立初始仓库结构与 M0 原型
- 按规则创建 docs/00-roadmap.md 和 TASKS.md

English

1) Vision and Goals
- Build a lightweight, modular terminal IDE comparable to Neovim in power, but with a smaller, more controlled core.
- Keep the core minimal, stable, and well documented; move optional features to modules.
- Ensure cross-platform support for Linux, macOS, and Windows.

2) Non-Goals
- Replacing every Neovim feature out of the gate.
- A massive plugin ecosystem before the core stabilizes.
- GUI support in the early phases.

3) Tech Stack (Chosen)
- Language: Rust (stable toolchain)
- TUI: ratatui + crossterm
- Syntax: tree-sitter (incremental parsing)
- LSP: rust-analyzer compatible client using lsp-types (later phase)
- Config: TOML for baseline; optional Lua or WASM later if needed
- Async: Tokio only if needed for LSP and background tasks

4) Architecture Overview
- Core
  - Buffer model, rope/text storage, undo/redo
  - Rendering loop, input handling, command router
  - Event bus for module communication
  - Configuration and keymap management
- Modules (isolated)
  - File tree, search, diagnostics, LSP, terminal panel
  - Lifecycle: init/start/stop/dispose
  - Communicate via events and commands, not direct calls
- Plugin Model
  - Phase 1: in-process modules as Rust crates for rapid development
  - Phase 2: optional out-of-process plugins via RPC for safety and isolation

5) Documentation System (Tracked and Long-Term)
- Docs are organized by feature/module. Each task has a corresponding doc for long-term maintenance.
- Docs are bilingual (Chinese + English) stored together or side-by-side with clear sections.
- Docs mirror code paths under docs/. Example: code at src/tui has docs at docs/tui.
- docs/00-roadmap.md: multi-phase roadmap and milestones
- docs/01-architecture.md: core design and data flow diagrams
- docs/modules/: module specs (one file per module)
- docs/implementation/: deep dives, decisions, tradeoffs
- docs/user/: usage, config, keymaps, FAQ
- docs/dev/: build, contribute, release process
- docs/testing/: testing strategy and benchmarks
- TASKS.md: backlog, in-progress, done, with owners and links

6) Milestones (Phased)
M0: Discovery and Prototyping
- Validate TUI loop, input handling, basic buffer model
- Smoke test on Linux/macOS/Windows

M1: Minimal Core (MVP)
- File open/save, buffer, cursor, selection, basic editing
- Command palette, keymap config, basic status bar
- tree-sitter-based highlighting for 2-3 languages

M2: Module System v1
- Event bus, module lifecycle, module registry
- File tree and search modules

M3: LSP v1
- Language server lifecycle, diagnostics, go-to definition
- Background task management and cancellation

M4: Stability and UX
- Performance tuning, big file handling, UI polish
- Documentation and onboarding flow

M5: Plugin Isolation (Optional)
- Out-of-process plugin host and RPC protocol
- Sandboxed plugins and failure isolation

7) Repository Structure (Proposed)
- crates/core/         (buffer, events, config)
- crates/tui/          (rendering, widgets)
- crates/modules/      (file-tree, search, lsp)
- crates/app/          (binary, wiring)
- docs/               (design, implementation, user)
- TASKS.md

8) Key Risks and Mitigations
- Cross-platform input inconsistencies
  - Mitigation: early Windows testing, small compatibility layer
- Plugin stability and crash isolation
  - Mitigation: phased plugin model, RPC in later phase
- Performance regressions with large files
  - Mitigation: rope buffer, incremental parsing, benchmarks

9) Next Step (Immediate)
- Create initial repo structure and M0 prototype
- Draft docs/00-roadmap.md and TASKS.md based on this plan
