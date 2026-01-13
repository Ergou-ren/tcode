M0-1: TUI Render Loop Prototype / M0-1: TUI 渲染循环原型

Chinese (中文)

目的
- 完成最小可运行的 TUI 渲染循环，并可退出。

实现位置
- 代码: crates/app/src/main.rs

运行方式
- cargo run -p ide_app

说明
- 使用 ratatui + crossterm 进行渲染与输入事件轮询。
- 按 q 或 Esc 退出。

English

Purpose
- Implement a minimal runnable TUI render loop with exit flow.

Location
- Code: crates/app/src/main.rs

How to run
- cargo run -p ide_app

Notes
- Uses ratatui + crossterm for rendering and input polling.
- Press q or Esc to exit.
