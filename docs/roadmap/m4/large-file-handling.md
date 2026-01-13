M4 Task: Large File Handling / M4 任务: 大文件处理

Chinese (中文)

任务目标
- 在大文件下保持响应性。

范围
- 文件大小阈值
- 降级高亮/解析
- 分页/窗口渲染

交付物
- 大文件模式策略
- 可配置阈值（当前固定 1_000_000 字节）

实现记录
- Code: crates/core/src/lib.rs
- Code: crates/app/src/main.rs

后续方向（低优先级）
- 可编辑大文件（>1GB）模式
- 思路: 分块加载 + 行索引 + 局部编辑缓冲 + 增量保存
- 设计文档: docs/roadmap/m4/large-file-editing-design.md

English

Goal
- Keep the editor responsive for large files.

Scope
- File size thresholds
- Degraded highlighting/parsing
- Paging/windowed rendering

Deliverables
- Large-file mode strategy
- Configurable thresholds (currently fixed at 1_000_000 bytes)

Implementation
- Code: crates/core/src/lib.rs
- Code: crates/app/src/main.rs

Future (low priority)
- Editable large-file mode (>1GB)
- Approach: chunked loading + line index + local edit buffer + incremental save
- Design: docs/roadmap/m4/large-file-editing-design.md
