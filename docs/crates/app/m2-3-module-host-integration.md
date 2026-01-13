M2-3: Module Host Integration / M2-3: 模块宿主集成

Chinese (中文)

目的
- 在应用中挂载模块注册表与事件总线。

实现位置
- 代码: crates/app/src/main.rs

说明
- 启动时注册并启动示例模块。
- 输入与系统事件发布到 EventBus，再由 Registry 分发。
- 支持模块列表面板与启动/停止切换。

English

Purpose
- Wire module registry and event bus into the app.

Location
- Code: crates/app/src/main.rs

Notes
- Registers and starts a sample module at startup.
- Input/system events publish into EventBus and dispatch via Registry.
- Supports module list panel and start/stop toggling.
