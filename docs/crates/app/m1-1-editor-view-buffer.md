M1-1: Editor View and Buffer Integration / M1-1: 编辑视图与缓冲区集成

Chinese (中文)

目的
- 在 TUI 主视图渲染 Buffer 内容与光标位置。

实现位置
- 代码: crates/app/src/main.rs
- 依赖: crates/core/src/lib.rs (Buffer)

运行方式
- cargo run -p ide_app

说明
- 顶部显示输入事件日志，下面渲染缓冲区文本。
- 光标位置根据 Buffer 光标设置。

English

Purpose
- Render Buffer content and cursor position in the TUI main view.

Location
- Code: crates/app/src/main.rs
- Depends on: crates/core/src/lib.rs (Buffer)

How to run
- cargo run -p ide_app

Notes
- Top area shows input event log; below renders buffer text.
- Cursor position is set from Buffer cursor.
