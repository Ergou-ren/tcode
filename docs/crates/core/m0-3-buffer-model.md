M0-3: Buffer Model and Cursor Operations / M0-3: 缓冲区模型与光标操作

Chinese (中文)

目的
- 提供最小缓冲区模型，支持插入、删除与光标移动。

实现位置
- 代码: crates/core/src/lib.rs

运行方式
- cargo test -p ide_core

说明
- 使用 Vec<String> 存储行，支持换行拆分与回退合并。
- 光标移动会自动裁剪到当前行长度。

English

Purpose
- Provide a minimal buffer model with insert, delete, and cursor moves.

Location
- Code: crates/core/src/lib.rs

How to run
- cargo test -p ide_core

Notes
- Uses Vec<String> per line; newline splits and backspace merges.
- Cursor movement clamps to current line length.
