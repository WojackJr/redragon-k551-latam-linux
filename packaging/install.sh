#!/usr/bin/env bash
set -euo pipefail

DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

mkdir -p "$HOME/.local/bin" \
         "$HOME/.local/share/applications" \
         "$HOME/.local/share/icons/hicolor/256x256/apps"

install -m 755 "$DIR/redragon-k551" "$HOME/.local/bin/redragon-k551"
install -m 644 "$DIR/icon.png" "$HOME/.local/share/icons/hicolor/256x256/apps/redragon-k551.png"
install -m 644 "$DIR/redragon-k551.desktop" "$HOME/.local/share/applications/redragon-k551.desktop"

if command -v update-desktop-database >/dev/null 2>&1; then
  update-desktop-database "$HOME/.local/share/applications" || true
fi
if command -v gtk-update-icon-cache >/dev/null 2>&1; then
  gtk-update-icon-cache -f -t "$HOME/.local/share/icons/hicolor" || true
fi

echo "Instalado en:"
echo "  - $HOME/.local/bin/redragon-k551"
echo "  - $HOME/.local/share/applications/redragon-k551.desktop"
echo "  - $HOME/.local/share/icons/hicolor/256x256/apps/redragon-k551.png"
echo ""
echo "Si tu teclado aún pide permisos USB HID, ejecutá:"
echo "  sudo cp \"$DIR/99-redragon-k551.rules\" /etc/udev/rules.d/ && sudo udevadm control --reload-rules && sudo udevadm trigger"
