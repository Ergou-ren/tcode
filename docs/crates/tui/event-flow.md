TUI Event Flow / TUI 事件流

Chinese (中文)

目标
- 定义从输入到渲染的事件流与状态更新路径。

事件流（建议）
1) Input: 捕获键盘/鼠标/窗口变化事件
2) Command: 输入映射为命令（如插入、移动、保存）
3) State Update: 更新 Buffer/View/App 状态
4) Render: 根据状态重绘 Panel 与 Widget

事件来源
- 终端输入（键盘、鼠标）
- 系统事件（窗口尺寸变化）
- 内部事件（计时器、后台任务）

原则
- 事件与命令解耦，输入只做映射，不直接改状态。
- 状态变更集中在 Editor/App 层，Widget 只消费状态。

English

Goal
- Define the flow from input to rendering and state updates.

Flow (Proposed)
1) Input: capture keyboard/mouse/resize events
2) Command: map input into commands (insert, move, save)
3) State Update: update Buffer/View/App state
4) Render: redraw panels and widgets based on state

Event Sources
- Terminal input (keyboard, mouse)
- System events (resize)
- Internal events (timers, background tasks)

Principles
- Decouple events from commands; input only maps, does not mutate state.
- State changes live in Editor/App; widgets consume state only.
