#!/usr/bin/env bash
# Local (no-root) install: binary, hicolor icons, .desktop entry.
set -euo pipefail
cd "$(dirname "$0")"

BIN=target/release/dioxus-app
NAME=embedded-systems-learner

if [ ! -x "$BIN" ]; then
    echo "building release binary..."
    cargo build --release
fi

PREFIX="${HOME}/.local"
install -Dm755 "$BIN" "$PREFIX/bin/$NAME"

for s in 16 32 48 64 128 256 512; do
    src="assets/icon_${s}.png"
    [ "$s" = 512 ] && src="assets/icon.png"
    install -Dm644 "$src" "$PREFIX/share/icons/hicolor/${s}x${s}/apps/${NAME}.png"
done

install -Dm644 /dev/stdin "$PREFIX/share/applications/${NAME}.desktop" <<EOF
[Desktop Entry]
Type=Application
Version=1.0
Name=Embedded Systems Learner
GenericName=Embedded Systems Tutor
Comment=Learn embedded systems: lessons, diagrams, quizzes, flashcards, AI tutor
Exec=env WEBKIT_DISABLE_DMABUF_RENDERER=1 $PREFIX/bin/$NAME
Icon=$NAME
Terminal=false
Categories=Education;
Keywords=embedded;electronics;microcontroller;rust;learning;
StartupWMClass=Embedded Systems Learner
EOF

command -v update-desktop-database >/dev/null && update-desktop-database "$PREFIX/share/applications" || true
echo "installed: $PREFIX/bin/$NAME"
echo "launcher:  $PREFIX/share/applications/${NAME}.desktop"
