M0 Task: Cross-Platform Smoke Tests / M0 任务: 跨平台烟囱测试

Chinese (中文)

任务目标
- 在 Linux/macOS/Windows 完成最小可运行验证。

范围
- 启动与退出
- 基础输入与渲染

交付物
- 平台兼容性记录
- 初步问题清单与处理建议

风险与关注点
- 终端兼容层差异

执行清单
- 构建与启动
  - cargo run -p ide_app
- 退出路径
  - 按 q 或 Esc 退出
- 输入事件
  - 键盘输入
  - 鼠标移动
  - 窗口尺寸变化

记录模板
平台: (Linux/macOS/Windows)
环境: (终端类型/版本)
结果: (通过/失败)
问题与备注:
- 
截图或日志:
- 

实现记录
- Doc: docs/crates/app/m0-4-cross-platform-smoke.md

English

Goal
- Validate minimal run on Linux/macOS/Windows.

Scope
- Startup and exit
- Basic input and rendering

Deliverables
- Platform compatibility notes
- Initial issue list with suggested fixes

Risks and Notes
- Terminal compatibility layer differences

Execution Checklist
- Build and run
  - cargo run -p ide_app
- Exit flow
  - Press q or Esc to exit
- Input events
  - Keyboard input
  - Mouse movement
  - Window resize

Record Template
Platform: (Linux/macOS/Windows)
Environment: (terminal type/version)
Result: (pass/fail)
Issues/Notes:
- 
Screenshots or logs:
- 

Record File
- Doc: docs/crates/app/m0-4-cross-platform-smoke.md
