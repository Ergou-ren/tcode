Large File Editing Design / 大文件编辑设计

Chinese (中文)

目标
- 支持超大文件（>1GB）可编辑，同时保持打开/滚动/保存的可用性与稳定性。

核心原则
- 不一次性加载全文件到内存
- 视窗化渲染，只处理可见区域附近数据
- 编辑写入采用增量与分段策略

架构概览
- FileBackend
  - 负责文件读取与分块缓存
  - 提供按偏移读取的接口
- LineIndex
  - 行首偏移稀疏索引
  - 支持逐步构建与后台更新
- EditBuffer
  - 只记录修改片段（插入/删除）
  - 与原始文件块进行合成视图
- MergeView
  - 提供“合并后的虚拟视图”给渲染与编辑
  - 仅在局部计算

模块职责
- core/buffer: 提供分块读取与局部编辑接口
- tui/editor: 负责窗口渲染与滚动映射
- io/save: 负责增量保存与安全写回

数据流（简化）
1) 打开文件 -> 初始化 FileBackend
2) 读取窗口块 -> 构建局部行索引
3) 用户编辑 -> 记录 EditBuffer
4) 渲染 -> MergeView 合成输出
5) 保存 -> 按块写入新文件（或增量覆盖）

关键策略
- 分块大小: 1-4MB（可配置）
- 索引稀疏度: 每 N 行或每 X 字节
- 缓存策略: LRU，限制内存上限
- 保存策略: 生成新文件并替换（安全性优先）

风险与对策
- 大量随机编辑导致索引碎片
  - 对策: 定期重建索引
- 保存耗时过长
  - 对策: 后台保存 + 进度提示
- 崩溃导致数据丢失
  - 对策: 增量快照/临时文件

里程碑建议
1) 只读大文件（已完成）
2) 局部编辑（局部插入/删除）
3) 可保存的增量写入
4) 后台保存与进度 UI

English

Goal
- Enable editable ultra-large files (>1GB) while keeping open/scroll/save usable and stable.

Core Principles
- Never load the entire file into memory
- Windowed rendering, process only visible region
- Incremental, segmented edits

Architecture Overview
- FileBackend
  - Chunked reads with caching
  - Offset-based read API
- LineIndex
  - Sparse line-start index
  - Incremental/background updates
- EditBuffer
  - Stores edit fragments (insert/delete)
  - Composes with original chunks
- MergeView
  - Virtual merged view for rendering/editing
  - Localized computation only

Module Responsibilities
- core/buffer: chunked IO and local edit API
- tui/editor: window rendering and scroll mapping
- io/save: incremental save and safe writeback

Flow (simplified)
1) Open file -> init FileBackend
2) Read window -> build local line index
3) User edits -> record in EditBuffer
4) Render -> MergeView output
5) Save -> write new file by chunks (or incremental)

Key Strategies
- Chunk size: 1-4MB (configurable)
- Sparse index: every N lines or X bytes
- Cache: LRU with memory cap
- Save: write new file then replace (safety first)

Risks and Mitigations
- Many random edits fragment index
  - Mitigation: periodic rebuild
- Slow saves
  - Mitigation: background save + progress UI
- Crash/data loss
  - Mitigation: incremental snapshots/temp files

Milestones
1) Read-only large file (done)
2) Local edits (insert/delete)
3) Incremental save
4) Background save with progress UI
