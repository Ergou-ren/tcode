M2 Task: Module Lifecycle and Registry / M2 任务: 模块生命周期与注册

Chinese (中文)

任务目标
- 定义模块 trait、生命周期与注册表接口。

范围
- Module trait: init/start/stop/dispose
- Registry: 注册、启用、禁用、查询
- 基础错误处理

交付物
- 模块接口与注册表 API
- 最小示例模块（可选）

参考
- docs/crates/tui/state-model.md
- docs/crates/tui/event-flow.md

实现记录
- Code: crates/core/src/modules.rs
- Doc: docs/crates/core/modules/registry.md

English

Goal
- Define module trait, lifecycle, and registry interface.

Scope
- Module trait: init/start/stop/dispose
- Registry: register, enable, disable, lookup
- Basic error handling

Deliverables
- Module interfaces and registry API
- Minimal example module (optional)

References
- docs/crates/tui/state-model.md
- docs/crates/tui/event-flow.md

Implementation
- Code: crates/core/src/modules.rs
- Doc: docs/crates/core/modules/registry.md
