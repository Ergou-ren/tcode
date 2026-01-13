M0-4: Cross-Platform Smoke Tests / M0-4: 跨平台烟囱测试

Chinese (中文)

目的
- 记录各平台的最小运行结果与兼容性问题。

执行清单
- cargo run -p ide_app
- 按 q 或 Esc 退出
- 键盘输入、鼠标移动、窗口调整

记录
平台: Linux (Ubuntu 22.04.1)
环境: kernel 6.8.0-1041-oracle, arch aarch64, TERM=xterm-256color
结果: 通过
问题与备注:
- 无
截图或日志:
- 本地手动验证 TUI 启动与输入事件显示正常

English

Purpose
- Record minimal run results and compatibility issues across platforms.

Checklist
- cargo run -p ide_app
- Press q or Esc to exit
- Keyboard input, mouse movement, window resize

Record
Platform: Linux (Ubuntu 22.04.1)
Environment: kernel 6.8.0-1041-oracle, arch aarch64, TERM=xterm-256color
Result: pass
Issues/Notes:
- none
Screenshots or logs:
- Manual verification: TUI starts and input events display correctly
