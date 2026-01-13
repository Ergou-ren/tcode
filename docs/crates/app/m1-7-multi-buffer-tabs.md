M1-7: Multi-Buffer Tabs / M1-7: 多缓冲区标签

Chinese (中文)

目的
- 在顶部缓冲区栏显示多个缓冲区，并支持切换当前缓冲区。

实现位置
- 代码: crates/app/src/main.rs

使用方式
- 在命令面板输入 `bopen <path>` 打开新缓冲区
- 在命令面板输入 `bnew` 创建空缓冲区
- 在命令面板输入 `bnext` 切换到下一个缓冲区
- 在命令面板输入 `bprev` 切换到上一个缓冲区
- Normal 模式下可用 `]b` / `[b` 快速切换
- 在命令面板输入 `buflist` 打开缓冲区列表面板
- 在命令面板输入 `bufclose` 关闭当前缓冲区
- 在命令面板输入 `buftoggle` 切换缓冲区列表面板

行为说明
- 顶部栏显示当前缓冲区为 `[name]` 形式
- goto definition 打开新文件时会自动加入缓冲区列表并切换到该缓冲区
- 未保存缓冲区名称后追加 `*`
- 缓冲区列表标题显示 `x/y` 位置提示

English

Purpose
- Show multiple buffers in the top bar and support switching the active buffer.

Location
- Code: crates/app/src/main.rs

Usage
- Use `bopen <path>` in the command palette to open a new buffer
- Use `bnew` in the command palette to create an empty buffer
- Use `bnext` in the command palette to move to the next buffer
- Use `bprev` in the command palette to move to the previous buffer
- In Normal mode, use `]b` / `[b` to switch quickly
- Use `buflist` in the command palette to open the buffer list panel
- Use `bufclose` in the command palette to close the current buffer
- Use `buftoggle` in the command palette to toggle the buffer list panel

Behavior
- The active buffer is shown as `[name]` in the top bar
- Go-to-definition opens the target file in a new buffer and switches to it
- Unsaved buffers append `*` to the label
- Buffer list title shows an `x/y` position hint
