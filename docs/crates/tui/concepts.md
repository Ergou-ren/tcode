TUI Concepts / TUI 概念

Chinese (中文)

目标
- 定义 TUI 的核心概念与职责边界，指导后续实现与模块化。

概念清单
- App: 应用级状态与事件路由中心，持有全局配置与打开的工作区。
- Workspace: 一组窗口与面板的集合，代表一次会话布局。
- Panel: 布局中的固定区域（如文件树、编辑区、状态栏），负责承载 Widget。
- Widget: 最小 UI 组件（如列表、文本视图、状态栏条目），只负责渲染与输入处理。
- Buffer: 文本数据模型，不关心 UI；可被多个视图共享。
- View (Editor View): Buffer 的一个可视化窗口，包含光标位置、滚动偏移。
- Mode: 输入模式状态（Normal/Insert/Visual），决定按键语义。
- File Tree: 文件系统导航面板，展示目录与文件列表。
- Status Bar: 展示状态信息（文件名、光标位置、模式、诊断）。
- Command Palette: 命令输入与筛选 UI，触发动作。

关系说明
- 一个 Buffer 可被多个 View 使用。
- View 由 Panel 承载，Panel 由 Workspace 布局管理。
- 命令与事件由 App 统一路由。

模式（初版）
- Normal: 默认模式，移动与进入其他模式。
- Insert: 文本输入模式。
- Visual: 选择模式（后续扩展选区行为）。
- Command: 命令输入模式（命令面板）。

English

Goal
- Define core TUI concepts and boundaries to guide implementation and modularity.

Concept List
- App: Global state and event routing, owns config and workspaces.
- Workspace: A layout session containing panels and windows.
- Panel: A fixed layout area (file tree, editor, status bar) hosting widgets.
- Widget: Smallest UI component, responsible for rendering and input.
- Buffer: Text data model, UI-agnostic; shared across views.
- View (Editor View): Visual window of a buffer with cursor and scroll state.
- Mode: Input mode state (Normal/Insert/Visual) that defines key semantics.
- File Tree: File system navigator panel.
- Status Bar: Displays status info (file, cursor, mode, diagnostics).
- Command Palette: Command input/filter UI to trigger actions.

Relationships
- One Buffer can be used by multiple Views.
- Views live inside Panels; Panels are arranged by Workspace.
- Commands and events are routed by the App.

Modes (initial)
- Normal: default mode for movement and mode switches.
- Insert: text input mode.
- Visual: selection mode (selection behavior added later).
- Command: command input mode (command palette).
