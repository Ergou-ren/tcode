M3-3: Go-to Definition / M3-3: 跳转定义

Chinese (中文)

目的
- 验证跳转定义的最小链路（命令 -> 目标 -> UI）。

实现位置
- 代码: crates/app/src/main.rs
- 依赖: crates/core/src/lsp.rs

命令
- gotodef: 记录一个示例跳转目标
- gotoclear: 清除跳转目标

说明
- 跳转会打开目标文件并定位光标。

English

Purpose
- Validate minimal go-to definition flow (command -> target -> UI).

Location
- Code: crates/app/src/main.rs
- Depends on: crates/core/src/lsp.rs

Commands
- gotodef: record a sample target
- gotoclear: clear target

Notes
- Jump opens the target file and moves the cursor.
