M1-6: Tree-sitter Highlighting / M1-6: Tree-sitter 高亮

Chinese (中文)

目的
- 使用 tree-sitter 进行基础语法高亮（最小管线）。

实现位置
- 代码: crates/app/src/main.rs

运行方式
- cargo run -p ide_app -- path/to/file.rs
- cargo run -p ide_app -- path/to/file.py

说明
- 语言支持: Rust (.rs), Python (.py), C (.c/.h), C++ (.cpp/.cc/.cxx/.hpp)
- 高亮范围: 注释、字符串、关键字/内置标识（最小实现）
- 通过 tree-sitter 解析语法树，并对非注释/字符串区域进行关键字扫描

English

Purpose
- Provide minimal syntax highlighting using tree-sitter.

Location
- Code: crates/app/src/main.rs

How to run
- cargo run -p ide_app -- path/to/file.rs
- cargo run -p ide_app -- path/to/file.py

Notes
- Languages: Rust (.rs), Python (.py), C (.c/.h), C++ (.cpp/.cc/.cxx/.hpp)
- Highlights: comments, strings, keywords/builtins (minimal)
- Uses tree-sitter parse tree, then scans keywords outside comment/string ranges
