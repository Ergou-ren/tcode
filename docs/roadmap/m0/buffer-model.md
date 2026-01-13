M0 Task: Buffer Model and Cursor Operations / M0 任务: 缓冲区模型与光标操作

Chinese (中文)

任务目标
- 验证最小缓冲区模型与基础编辑操作。

范围
- 插入、删除、移动
- 光标位置与行列计算

交付物
- 独立 buffer 逻辑
- 基础编辑测试样例

风险与关注点
- 大文件性能与后续 rope 结构选择

English

Goal
- Validate a minimal buffer model and basic edit operations.

Scope
- Insert/delete/move
- Cursor position and row/column calculation

Deliverables
- Standalone buffer logic
- Basic edit tests

Implementation
- Code: crates/core/src/lib.rs
- Doc: docs/crates/core/m0-3-buffer-model.md

Risks and Notes
- Large file performance and rope choice later
