Command System / 命令系统

Chinese (中文)

目标
- 定义命令注册、查找与执行的基本模型。

命令模型（建议）
- CommandId: 唯一命令标识（字符串或枚举）
- CommandContext: 执行上下文（App/Editor 状态引用）
- CommandHandler: 处理函数或 trait

执行流程
1) 输入映射为 CommandId
2) 从注册表查找 handler
3) 执行 handler，更新状态
4) 触发重绘

English

Goal
- Define the basic model for command registration, lookup, and execution.

Model (Proposed)
- CommandId: unique command identifier (string or enum)
- CommandContext: execution context (references to App/Editor state)
- CommandHandler: handler function or trait

Flow
1) Map input to CommandId
2) Lookup handler in registry
3) Execute handler and update state
4) Trigger redraw
