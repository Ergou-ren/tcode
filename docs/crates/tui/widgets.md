TUI Widgets / TUI 组件

Chinese (中文)

目标
- 定义基础组件清单与职责，便于实现与测试。

基础组件
- TextView: 渲染多行文本，支持滚动与高亮。
- ListView: 列表展示（文件树、命令列表）。
- StatusBar: 状态信息区域。
- InputBox: 命令输入或快速搜索输入。
- Divider: 分隔线或边界装饰。

职责划分
- Widget 只负责渲染与输入处理，不直接访问全局状态。
- 组件更新通过上层状态与事件驱动。

English

Goal
- Define base widget list and responsibilities for implementation and tests.

Base Widgets
- TextView: Renders multi-line text with scroll/highlight.
- ListView: List display (file tree, command list).
- StatusBar: Status information area.
- InputBox: Command input or quick search input.
- Divider: Visual separator or border.

Responsibilities
- Widgets handle rendering and input only, no direct global state access.
- Updates are driven by higher-level state and events.
