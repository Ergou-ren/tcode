M1-2: File Open/Save / M1-2: 文件打开/保存

Chinese (中文)

目的
- 支持从磁盘加载文件并保存当前缓冲区。

实现位置
- 代码: crates/core/src/lib.rs
- 代码: crates/app/src/main.rs

运行方式
- cargo run -p ide_app -- path/to/file.txt

说明
- 启动参数可指定打开文件。
- Ctrl+S 保存（需要路径）。
- Ctrl+O 重新加载（需要路径）。
- 保存会在父目录不存在时自动创建目录。

English

Purpose
- Load a file from disk and save the current buffer.

Location
- Code: crates/core/src/lib.rs
- Code: crates/app/src/main.rs

How to run
- cargo run -p ide_app -- path/to/file.txt

Notes
- Startup arg sets the file to open.
- Ctrl+S saves (path required).
- Ctrl+O reloads (path required).
- Save will create parent directories if they do not exist.
