#!/usr/bin/env bash
# Turns Wheelie on: builds it, starts the daemon, binds Alt+Tab, and adds a
# login autostart entry (pass --no-autostart to skip autostart). Undo
# everything with scripts/wheelie-off.sh.
set -euo pipefail

ENABLE_AUTOSTART=1
if [ "${1:-}" = "--no-autostart" ]; then
  ENABLE_AUTOSTART=0
elif [ "$#" -gt 0 ]; then
  echo "Usage: $0 [--no-autostart]" >&2
  exit 2
fi

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
STATE="${XDG_STATE_HOME:-$HOME/.local/state}/wheelie"
BACKUP="$STATE/gnome-switcher-backup.txt"
LOG="$STATE/daemon.log"
AUTOSTART="${XDG_CONFIG_HOME:-$HOME/.config}/autostart/wheelie-daemon.desktop"
if [ -f "$ROOT/Cargo.toml" ]; then
  BIN="$ROOT/target/release" # running from the source code
else
  BIN="$ROOT/bin" # running from a downloaded release
fi
WHEELIE="$BIN/wheelie"
DAEMON="$BIN/wheelie-daemon"
WM=org.gnome.desktop.wm.keybindings
KEYS=(switch-applications switch-applications-backward switch-windows switch-windows-backward)
MEDIA=org.gnome.settings-daemon.plugins.media-keys
SLOT=/org/gnome/settings-daemon/plugins/media-keys/custom-keybindings/wheelie/

if [ "${XDG_SESSION_TYPE:-}" != "x11" ]; then
  echo "Wheelie needs the Xorg session (log in with 'Ubuntu on Xorg')." >&2
  exit 1
fi
mkdir -p "$STATE"

if [ -f "$ROOT/Cargo.toml" ]; then
  echo "Building Wheelie (release)..."
  cargo build --release --quiet --manifest-path "$ROOT/Cargo.toml"
fi

# 1. Start the daemon, unless it's already running.
if "$WHEELIE" status >/dev/null 2>&1; then
  echo "Daemon already running."
else
  GSK_RENDERER=cairo nohup "$DAEMON" >"$LOG" 2>&1 &
  sleep 1
  if ! "$WHEELIE" status >/dev/null 2>&1; then
    echo "The daemon didn't start. See $LOG" >&2
    exit 1
  fi
  echo "Daemon started (log: $LOG)."
fi

# 2. Save GNOME's own switcher shortcuts (only the first time), then
#    turn them off so Alt+Tab is free.
if [ ! -f "$BACKUP" ]; then
  for key in "${KEYS[@]}"; do
    echo "$key $(gsettings get "$WM" "$key")"
  done >"$BACKUP"
fi
for key in "${KEYS[@]}"; do
  gsettings set "$WM" "$key" "[]"
done

# 3. Add a custom shortcut: Alt+Tab runs `wheelie show`.
gsettings set "$MEDIA.custom-keybinding:$SLOT" name "'Wheelie'"
gsettings set "$MEDIA.custom-keybinding:$SLOT" command "'$WHEELIE show'"
gsettings set "$MEDIA.custom-keybinding:$SLOT" binding "'<Alt>Tab'"
list="$(gsettings get "$MEDIA" custom-keybindings)"
if [[ "$list" != *"$SLOT"* ]]; then
  new="$(python3 -c '
import ast, sys
paths = ast.literal_eval(sys.argv[1].removeprefix("@as "))
paths.append(sys.argv[2])
print(paths)' "$list" "$SLOT")"
  gsettings set "$MEDIA" custom-keybindings "$new"
fi

# 4. Start the daemon automatically on future logins (unless skipped).
if [ "$ENABLE_AUTOSTART" -eq 1 ]; then
  mkdir -p "$(dirname "$AUTOSTART")"
  cat >"$AUTOSTART" <<EOF
[Desktop Entry]
Type=Application
Name=Wheelie Daemon
Comment=Radial window switcher daemon
Exec=env GSK_RENDERER=cairo "$DAEMON"
X-GNOME-Autostart-enabled=true
EOF
  echo "Autostart enabled ($AUTOSTART)."
fi

echo "Wheelie is on: hold Alt and press Tab. Turn it off with scripts/wheelie-off.sh"