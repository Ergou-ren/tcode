M3-2: Diagnostics / M3-2: 诊断

Chinese (中文)

目的
- 验证诊断存储与最小 UI 展示通路。

实现位置
- 代码: crates/app/src/main.rs
- 依赖: crates/core/src/lsp.rs

命令
- diagadd: 添加一条示例诊断
- diagclear: 清空诊断
- diaglist: 打开诊断列表面板
- diagclose: 关闭诊断列表面板
- diagnext/diagprev: 选择下一条/上一条
- diagopen: 跳转到选中的诊断位置

说明
- 状态栏显示诊断数量。

English

Purpose
- Validate diagnostics storage and minimal UI surface.

Location
- Code: crates/app/src/main.rs
- Depends on: crates/core/src/lsp.rs

Commands
- diagadd: add a sample diagnostic
- diagclear: clear diagnostics

Notes
- Status bar shows diagnostics count.
- Diagnostic list panel supports selection and jump.
