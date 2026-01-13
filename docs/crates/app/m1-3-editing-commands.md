M1-3: Basic Editing Commands / M1-3: 基础编辑命令

Chinese (中文)

目的
- 将基础编辑操作绑定到输入事件。

实现位置
- 代码: crates/app/src/main.rs
- 依赖: crates/core/src/lib.rs (Buffer)

运行方式
- cargo run -p ide_app

键位
- 模式: Normal/Insert/Visual
- Normal: i 进入 Insert，v 进入 Visual，Esc 回 Normal
- Insert: 普通字符插入，Backspace 删除，Enter 换行
- 移动: 方向键（Normal/Insert/Visual 都可用）

English

Purpose
- Wire basic editing operations to input events.

Location
- Code: crates/app/src/main.rs
- Depends on: crates/core/src/lib.rs (Buffer)

How to run
- cargo run -p ide_app

Keys
- Modes: Normal/Insert/Visual
- Normal: i to Insert, v to Visual, Esc to Normal
- Insert: normal characters, Backspace delete, Enter newline
- Move: arrow keys (Normal/Insert/Visual)
