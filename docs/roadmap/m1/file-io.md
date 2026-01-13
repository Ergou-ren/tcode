M1 Task: File Open/Save / M1 任务: 文件打开/保存

Chinese (中文)

任务目标
- 支持从磁盘加载文件并保存当前缓冲区。

范围
- 打开文件到缓冲区
- 保存缓冲区到文件
- 错误处理与提示

交付物
- 文件打开/保存命令
- 最小错误处理流程

参考
- docs/crates/tui/event-flow.md

实现记录
- Code: crates/core/src/lib.rs
- Code: crates/app/src/main.rs
- Doc: docs/crates/app/m1-2-file-io.md

注意
- 保存会创建缺失的父目录；打开不存在的文件会返回错误提示。

English

Goal
- Load file into buffer and save buffer back to disk.

Scope
- Open file into buffer
- Save buffer to file
- Error handling and messaging

Deliverables
- Open/save commands
- Minimal error handling flow

References
- docs/crates/tui/event-flow.md

Implementation
- Code: crates/core/src/lib.rs
- Code: crates/app/src/main.rs
- Doc: docs/crates/app/m1-2-file-io.md

Notes
- Save creates missing parent directories; opening a missing file returns an error message.
