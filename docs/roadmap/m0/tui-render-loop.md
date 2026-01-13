M0 Task: TUI Render Loop Prototype / M0 任务: TUI 渲染循环原型

Chinese (中文)

任务目标
- 验证 ratatui + crossterm 的最小渲染循环可运行。

范围
- 初始化终端 raw mode
- 绘制基础布局
- 固定帧率或事件驱动刷新

交付物
- 可执行原型
- 简要运行说明

风险与关注点
- Windows 控制台兼容性

English

Goal
- Validate a minimal render loop using ratatui + crossterm.

Scope
- Initialize terminal raw mode
- Draw a basic layout
- Fixed-rate or event-driven refresh

Deliverables
- Runnable prototype
- Short run instructions

Implementation
- Code: crates/app/src/main.rs
- Doc: docs/crates/app/m0-1-tui-render-loop.md

Risks and Notes
- Windows console compatibility
