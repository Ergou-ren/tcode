M0-2: Input Handling and Key Capture / M0-2: 输入处理与键位捕获

Chinese (中文)

目的
- 记录输入事件并展示最后一次输入信息。

实现位置
- 代码: crates/app/src/main.rs

运行方式
- cargo run -p ide_app

说明
- 捕获键盘、窗口尺寸变化、鼠标事件并记录。
- 事件计数与最后输入显示在界面顶部。
- 按 q 或 Esc 退出。

English

Purpose
- Log input events and display the last input info.

Location
- Code: crates/app/src/main.rs

How to run
- cargo run -p ide_app

Notes
- Captures keyboard, resize, and mouse events.
- Event count and last input are shown at the top.
- Press q or Esc to exit.
