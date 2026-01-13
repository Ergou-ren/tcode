M1-4: Command Palette and Keymap / M1-4: 命令面板与键位配置

Chinese (中文)

目的
- 提供命令输入面板与最小键位配置入口。

实现位置
- 代码: crates/app/src/main.rs

运行方式
- cargo run -p ide_app -- path/to/file.txt

命令面板
- 默认触发: Normal 模式按 ':' 进入 Command 模式
- 命令: q (退出), w (保存), wq (保存并退出), e (重新加载), lspstart, lspstop, diagadd, diagclear, diaglist, diagclose, diagnext, diagprev, diagopen, modulelist, moduleclose, modulenext, moduleprev, moduletoggle, treeopen, treeclose, treetoggle, treehidden, treefilter (进入过滤输入模式或接受文本), treeclear, gotodef, gotoclear, bopen <path>, bnew, bnext, bprev, buflist, bufclose, buftoggle
- 历史: 在命令面板用 ↑/↓ 浏览历史命令
- Esc 退出命令输入

键位配置
- 可选文件: keymap.conf
- 格式: command_palette=<键位>
- 示例:
  - command_palette=Ctrl+P
  - command_palette=:

English

Purpose
- Provide a command palette and a minimal keymap configuration entry.

Location
- Code: crates/app/src/main.rs

How to run
- cargo run -p ide_app -- path/to/file.txt

Command Palette
- Default trigger: Normal mode ':' enters Command mode
- Commands: q (quit), w (save), wq (save and quit), e (reload), lspstart, lspstop, diagadd, diagclear, diaglist, diagclose, diagnext, diagprev, diagopen, modulelist, moduleclose, modulenext, moduleprev, moduletoggle, treeopen, treeclose, treetoggle, treehidden, treefilter (enter filter input or accept text), treeclear, gotodef, gotoclear, bopen <path>, bnew, bnext, bprev, buflist, bufclose, buftoggle
- History: use Up/Down to cycle command history
- Esc exits command input

Keymap Config
- Optional file: keymap.conf
- Format: command_palette=<key>
- Examples:
  - command_palette=Ctrl+P
  - command_palette=:
