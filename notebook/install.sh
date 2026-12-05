#!/usr/bin/env bash
# 把记事本安装到当前用户目录：可执行文件、图标和桌面入口。
set -euo pipefail
cd "$(dirname "$0")"

BIN_DIR="${BIN_DIR:-$HOME/.local/bin}"
APP_DIR="$HOME/.local/share/applications"
ICON_DIR="$HOME/.local/share/icons/hicolor"

if [[ ! -x target/release/notepad ]]; then
    cargo build --release
fi

install -Dm755 target/release/notepad "$BIN_DIR/notepad"
install -Dm644 assets/notepad.svg "$ICON_DIR/scalable/apps/notepad.svg"

if command -v rsvg-convert >/dev/null 2>&1; then
    for size in 48 64 128 256; do
        mkdir -p "$ICON_DIR/${size}x${size}/apps"
        rsvg-convert -w "$size" -h "$size" assets/notepad.svg \
            -o "$ICON_DIR/${size}x${size}/apps/notepad.png"
    done
fi

cat > "$APP_DIR/notepad.desktop" <<EOF
[Desktop Entry]
Type=Application
Version=1.0
Name=记事本
Name[en]=Notepad
GenericName=文本编辑器
Comment=Windows 11 风格的记事本
Exec=$BIN_DIR/notepad %f
Icon=notepad
Terminal=false
Categories=Utility;TextEditor;
Keywords=notepad;text;editor;文本;
StartupNotify=true
StartupWMClass=notepad
MimeType=text/plain;
Actions=NewWindow;

[Desktop Action NewWindow]
Name=新建窗口
Exec=$BIN_DIR/notepad
EOF

command -v update-desktop-database >/dev/null 2>&1 && update-desktop-database "$APP_DIR" || true
command -v gtk-update-icon-cache >/dev/null 2>&1 && gtk-update-icon-cache -f -t "$ICON_DIR" || true
echo "已安装：$BIN_DIR/notepad"
