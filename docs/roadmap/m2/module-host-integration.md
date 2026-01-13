M2 Task: Module Host Integration / M2 任务: 模块宿主集成

Chinese (中文)

任务目标
- 在应用启动与运行时挂载模块系统并分发事件。

范围
- 应用启动加载模块
- 运行时事件分发
- 模块生命周期管理

交付物
- App 侧模块加载与事件分发
- 最小模块示例联通

参考
- docs/roadmap/m2/module-lifecycle-registry.md
- docs/roadmap/m2/event-bus.md

实现记录
- Code: crates/app/src/main.rs
- Doc: docs/crates/app/m2-3-module-host-integration.md

模块面板
- 打开: modulelist
- 关闭: moduleclose
- 选择: modulenext/moduleprev 或 j/k
- 切换: moduletoggle 或 Enter

English

Goal
- Integrate module system into app startup and runtime event dispatch.

Scope
- Module loading at startup
- Runtime event dispatch
- Module lifecycle management

Deliverables
- App-side module loading and event dispatch
- Minimal module example wired through

References
- docs/roadmap/m2/module-lifecycle-registry.md
- docs/roadmap/m2/event-bus.md

Implementation
- Code: crates/app/src/main.rs
- Doc: docs/crates/app/m2-3-module-host-integration.md

Module Panel
- Open: modulelist
- Close: moduleclose
- Select: modulenext/moduleprev or j/k
- Toggle: moduletoggle or Enter
