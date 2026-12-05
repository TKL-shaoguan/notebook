# 记事本（Windows 11 复刻版，Rust + egui）

在 Linux 上运行的 Windows 11 记事本复刻：自绘标题栏、选项卡、Fluent 菜单、状态栏、
查找/替换浮出栏、设置页和字体对话框，全部用 Rust 写，不依赖 GTK/Qt。

## 运行

```bash
cargo run --release
```

系统要求：

- Linux（Wayland 或 X11 均可），需要 GPU/OpenGL 环境
- Rust 1.88 及以上
- fontconfig（用于查找系统字体；找不到时退回 egui 内置字体）

首次运行会在 `~/.config/notepad/session.json` 保存会话与设置。


## 安装到系统

```bash
./install.sh
```

安装内容（均为当前用户级，无需 root）：

- 可执行文件：`~/.local/bin/notepad`
- 桌面入口：`~/.local/share/applications/notepad.desktop`（名称「记事本」）
- 图标：`~/.local/share/icons/hicolor/{48,64,128,256}x.../apps/notepad.png` 与 `scalable/apps/notepad.svg`

安装后可以在应用启动器里搜索「记事本」打开，也可以在终端运行 `notepad` 或 `notepad 文件.txt`。
如果希望把记事本设为纯文本文件的默认打开方式，在文件管理器里右键选择「用其他应用打开」即可。

卸载：

```bash
rm -f ~/.local/bin/notepad ~/.local/share/applications/notepad.desktop
rm -f ~/.local/share/icons/hicolor/*/apps/notepad.*
update-desktop-database ~/.local/share/applications
```
## 功能

- 多选项卡：新建、切换（Ctrl+Tab / Ctrl+Shift+Tab）、关闭、修改标记（圆点）
- 文件：打开、保存、另存为、拖放文件打开、另存为覆盖确认
- 文本编辑：撤销/重做、剪切/复制/粘贴、全选、删除、Tab 缩进、鼠标选择
- 查找与替换：区分大小写、上一个/下一个、全部高亮、替换/全部替换
- 编码：UTF-8、带 BOM 的 UTF-8、UTF-16 LE/BE、ANSI（中文环境按 GBK 处理）
- 换行符：Windows (CRLF)、Unix (LF)、Macintosh (CR)
- 查看：自动换行、缩放（Ctrl+滚轮、Ctrl+加号/减号/0）、字体对话框
- 状态栏：行列号、缩放比例、换行符、编码，均可点击切换
- 设置页：主题（跟随系统/浅色/深色）、字体、自动换行、状态栏开关
- 会话恢复：退出前的选项卡与未保存内容会在下次启动时还原
- 打印：写入临时文件后调用 `lpr`

## 快捷键

| 快捷键 | 功能 |
| --- | --- |
| Ctrl+N / Ctrl+Shift+N | 新建选项卡 / 新建窗口 |
| Ctrl+O / Ctrl+S / Ctrl+Shift+S | 打开 / 保存 / 另存为 |
| Ctrl+W | 关闭选项卡 |
| Ctrl+F / Ctrl+H | 查找 / 替换 |
| F3 / Shift+F3 | 查找下一个 / 上一个 |
| Ctrl+G | 转到行 |
| Ctrl+Tab / Ctrl+Shift+Tab | 下一个 / 上一个选项卡 |
| Ctrl+Z / Ctrl+Y | 撤销 / 重做 |
| Ctrl+A / Ctrl+X / Ctrl+C / Ctrl+V | 全选 / 剪切 / 复制 / 粘贴 |
| Ctrl+加号 / Ctrl+减号 / Ctrl+0 | 放大 / 缩小 / 恢复默认缩放 |
| F5 | 插入时间日期 |
| Esc | 关闭对话框、菜单或查找栏 |

## 与 Windows 原版的差异

- 无法使用 Segoe UI、Consolas 等微软字体，界面字体按 Noto Sans → DejaVu Sans 回退，
  编辑器字体按 Consolas → Cascadia → Noto Sans Mono → DejaVu Sans Mono 回退
- Mica 材质、窗口投影与系统级圆角由桌面环境决定，这里用纯色与自绘圆角近似
- 打印直接调用系统 `lpr`；页面设置只给出提示
- 没有 Windows 的拼写检查与 Copilot 集成

## 截图自检

设置环境变量可以在无人值守的情况下截取指定界面后退出，便于比对样式：

```bash
NOTEPAD_SCENE=dark NOTEPAD_OPEN=README.md NOTEPAD_SHOT=/tmp/shot.png cargo run
```

可用场景：`menu`、`find`、`replace`、`settings`、`font`、`open`、`saveas`、
`goto`、`message`、`sample`、`dark`、`tabs`、`type`、`undo`、`quit`。

## 代码结构

| 文件 | 职责 |
| --- | --- |
| `src/app.rs` | 应用状态、布局、事件分发 |
| `src/titlebar.rs` | 自绘标题栏：选项卡与窗口按钮 |
| `src/menubar.rs` | 菜单栏与下拉菜单 |
| `src/editor.rs` | 文本编辑区、查找高亮、光标与滚动 |
| `src/findbar.rs` | 查找/替换浮出栏 |
| `src/statusbar.rs` | 状态栏与状态栏弹出菜单 |
| `src/dialogs.rs` | 提示框、打开/另存为、字体、转到行 |
| `src/document.rs` | 编码、换行符与文件读写 |
| `src/search.rs` | 查找算法（含单元测试） |
| `src/fonts.rs` | fontconfig 字体探测与字体族安装 |
| `src/session.rs` | 设置与会话持久化 |
| `src/theme.rs` / `src/icons.rs` / `src/widgets.rs` | 配色、矢量图标、通用控件 |

## 检查

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```
