M1 Task: Multi-Buffer Tabs / M1 任务: 多缓冲区标签

Chinese (中文)

任务目标
- 支持多个缓冲区并在顶部标签栏显示当前激活项。

范围
- 缓冲区集合与当前索引
- 顶部标签栏显示与切换
- 命令面板切换缓冲区

交付物
- 多缓冲区数据结构与渲染
- bnext/bprev 命令

实现记录
- Code: crates/app/src/main.rs
- Doc: docs/crates/app/m1-7-multi-buffer-tabs.md

参考
- docs/crates/tui/layout.md

English

Goal
- Support multiple buffers and show active tabs in the top bar.

Scope
- Buffer collection and current index
- Tab bar rendering and switching
- Buffer switching via command palette

Deliverables
- Multi-buffer data structure and rendering
- bnext/bprev commands

Implementation
- Code: crates/app/src/main.rs
- Doc: docs/crates/app/m1-7-multi-buffer-tabs.md

References
- docs/crates/tui/layout.md
