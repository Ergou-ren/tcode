M1-8: File Tree Navigation / M1-8: 文件树导航

Chinese (中文)

目的
- 让左侧文件树支持目录浏览与打开文件。

实现位置
- 代码: crates/app/src/main.rs

使用方式
- Normal 模式下，文件树聚焦时用 `j/k` 上下移动
- `Enter` 进入目录或打开文件
- `l` 展开/折叠目录，`h` 折叠或返回上级目录
- `..` 表示上级目录
- `treeopen`/`treeclose`/`treetoggle` 控制文件树显示
- `Space+e` 切换文件树焦点（如文件树隐藏会打开并聚焦）
- `treehidden` 切换是否显示隐藏文件
- `treefilter` 进入过滤输入模式（实时过滤，可直接输入文本），`treeclear` 清除过滤

行为说明
- 目录项以 `/` 结尾
- 打开文件会加入缓冲区列表并切换当前缓冲区
- 文件树标题在聚焦时显示 `Files *`，状态栏显示 `tree:focus`/`tree:off`
- `l` 展开/折叠目录，`h` 折叠或返回上级目录
- `treehidden` 控制隐藏文件显示
- `treefilter` 进入过滤输入模式（实时过滤，可直接输入文本），`treeclear` 清除过滤

English

Purpose
- Allow the left file tree to browse directories and open files.

Location
- Code: crates/app/src/main.rs

Usage
- In Normal mode with tree focus on, use `j/k` to move
- `Enter` enters a directory or opens a file
- `l` expands/collapses directories; `h` collapses or moves to parent
- `..` represents the parent directory
- `treeopen`/`treeclose`/`treetoggle` control visibility
- `Space+e` toggles tree focus (opens and focuses if hidden)
- `treehidden` toggles hidden files
- `treefilter` enters filter input mode (live filtering or accepts text); `treeclear` clears it

Behavior
- Directories are shown with a trailing `/`
- Opening a file adds it to the buffer list and switches to it
- The tree title shows `Files *` when focused; status bar shows `tree:focus`/`tree:off`
- `l` expands/collapses directories; `h` collapses or moves to parent
- Hidden files are controlled by `treehidden`
- Filtering uses `treefilter` live input (or direct text) and `treeclear`
