#!/usr/bin/env bash
# Turns Wheelie off: stops the daemon, removes the Alt+Tab shortcut and
# autostart entry, and gives Alt+Tab back to GNOME's own switcher.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
STATE="${XDG_STATE_HOME:-$HOME/.local/state}/wheelie"
BACKUP="$STATE/gnome-switcher-backup.txt"
AUTOSTART="${XDG_CONFIG_HOME:-$HOME/.config}/autostart/wheelie-daemon.desktop"
if [ -f "$ROOT/Cargo.toml" ]; then
  WHEELIE="$ROOT/target/release/wheelie" # running from the source code
else
  WHEELIE="$ROOT/bin/wheelie" # running from a downloaded release
fi
WM=org.gnome.desktop.wm.keybindings
KEYS=(switch-applications switch-applications-backward switch-windows switch-windows-backward)
MEDIA=org.gnome.settings-daemon.plugins.media-keys
SLOT=/org/gnome/settings-daemon/plugins/media-keys/custom-keybindings/wheelie/

# 1. Stop the daemon.
if "$WHEELIE" quit >/dev/null 2>&1; then
  echo "Daemon stopped."
elif pkill -x wheelie-daemon; then
  echo "Daemon stopped."
else
  echo "Daemon wasn't running."
fi

# 2. Remove the custom Alt+Tab shortcut.
list="$(gsettings get "$MEDIA" custom-keybindings)"
new="$(python3 -c '
import ast, sys
paths = ast.literal_eval(sys.argv[1].removeprefix("@as "))
print([p for p in paths if p != sys.argv[2]])' "$list" "$SLOT")"
gsettings set "$MEDIA" custom-keybindings "$new"
for field in name command binding; do
  gsettings reset "$MEDIA.custom-keybinding:$SLOT" "$field"
done

# 3. Give GNOME its switcher shortcuts back.
if [ -f "$BACKUP" ]; then
  while read -r key value; do
    gsettings set "$WM" "$key" "$value"
  done <"$BACKUP"
  rm "$BACKUP"
else
  for key in "${KEYS[@]}"; do
    gsettings reset "$WM" "$key"
  done
fi

# 4. Remove the autostart entry, if present.
if [ -f "$AUTOSTART" ]; then
  rm "$AUTOSTART"
  echo "Autostart removed."
fi

echo "Wheelie is off: Alt+Tab is GNOME's switcher again."