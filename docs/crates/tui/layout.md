TUI Layout / TUI 布局

Chinese (中文)

目标
- 规定默认布局与区域职责，便于后续可配置化与模块化。

默认布局（建议）
- Top: Buffers 栏（预留用于多 buffer 标签）
- Left: 文件树（可折叠）
- Center: 编辑视图（主区域）
- Bottom: 状态栏（全宽）
- Optional: 命令面板（覆盖或底部弹出）

布局规则
- Panel 负责边界与尺寸管理，Widget 只在其区域内渲染。
- Editor View 在 Center Panel 内，支持滚动与光标定位。
- Status Bar 永远可见，避免被其他面板遮挡。

窗口与分屏（预留）
- 初期只支持单编辑区。
- 后续可扩展为水平/垂直分屏（多个 Editor Panel）。

English

Goal
- Define default layout and area responsibilities for future configurability.

Default Layout (Proposed)
- Top: Buffers bar (reserved for multi-buffer tabs)
- Left: File tree (collapsible)
- Center: Editor view (primary)
- Bottom: Status bar (full width)
- Optional: Command palette (overlay or bottom pop-up)

Layout Rules
- Panels manage bounds and size; widgets only render within their panel.
- Editor view lives in the center panel with scroll and cursor.
- Status bar is always visible and not occluded.

Windows and Splits (Reserved)
- Initial phase supports a single editor area.
- Later add horizontal/vertical splits (multiple editor panels).
