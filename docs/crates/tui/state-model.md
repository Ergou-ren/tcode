TUI State Model / TUI 状态模型

Chinese (中文)

目标
- 定义最小状态层级，便于扩展与测试。

状态层级
- AppState: 全局状态（配置、工作区集合、命令注册）
- WorkspaceState: 当前布局与面板集合
- EditorState: 当前编辑上下文（Buffer、View、模式）
- ViewState: 光标、滚动偏移、选区

状态更新原则
- 只能通过命令更新状态，不允许 Widget 直接修改。
- 渲染只读状态，不改变状态。

English

Goal
- Define minimal state hierarchy for extensibility and testability.

State Layers
- AppState: global state (config, workspaces, command registry)
- WorkspaceState: current layout and panels
- EditorState: editing context (Buffer, View, mode)
- ViewState: cursor, scroll offset, selection

Update Rules
- State changes only via commands; widgets never mutate directly.
- Rendering is read-only.
