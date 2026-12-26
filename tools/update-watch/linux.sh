#!/bin/bash
# One BoltTorrent takes the place of another on the desktops of Linux, all of them drawn into memory (nothing of it is seen).
#
#   tools/linux/wsl.sh 'tools/update-watch/linux.sh --out /tmp/swap'                     # all of them, three at a time
#   … linux.sh --on "gnome kde" --times 12 --out /tmp/swap                               # twelve in a row in one session
#
#   --on     gnome kde tile float server x11 (the last four are those of tools/linux/desktop.sh)
#   --bin    the program (~/target/<worktree>/local/bolttorrent; build it with --profile local, a debug one is slow)
#   --times  so many swaps, one after the other
#   --first  what is done with the window before: maximize, move
#   --no-film
#
# For each desktop <out>/<name>.txt says where the window stood before and after, how long the pictures show none, and the signs of
# the handover as they came; <out>/<name>/ has the pictures. `linux.py` does the work. GNOME and KDE: apt install gnome-shell
# kwin-wayland python3-gi.
set -uo pipefail
here=$(cd "$(dirname "$0")" && pwd)
on="gnome kde tile float server x11" bin=${CARGO_TARGET_DIR:-target}/local/bolttorrent out=/tmp/bolttorrent-swap pass=()
while [ $# -gt 0 ]; do
    case $1 in
        --on) on=$2 ;;
        --bin) bin=$2 ;;
        --out) out=$2 ;;
        --times | --first) pass+=("$1" "$2") ;;
        --no-film) pass+=("$1"); shift; continue ;;
        *) sed -n '2,16p' "$0" >&2; exit 2 ;;
    esac
    shift 2
done
[ -x "$bin" ] || { echo "linux.sh: no program $bin" >&2; exit 2; }
bin=$(realpath "$bin")
mkdir -p "$out"; out=$(realpath "$out")

# in_session <desktop> <command…>: a session of its own, with GNOME or KDE in it.
in_session() {
    local T; T=$(mktemp -d "/tmp/bt-$1.XXXX"); mkdir -m 700 "$T/run"; mkdir -p "$T/home"
    env -i PATH="$PATH" HOME="$T/home" T="$T" XDG_RUNTIME_DIR="$T/run" LANG=C.UTF-8 USER="$(id -un)" LIBGL_ALWAYS_SOFTWARE=1 \
        VK_DRIVER_FILES="$(ls /usr/share/vulkan/icd.d/lvp_icd*.json | head -1)" \
        KWIN_SCREENSHOT_NO_PERMISSION_CHECKS=1 QT_FORCE_STDERR_LOGGING=1 QT_LOGGING_RULES='kwin_scripting*=true;js*=true;*.info=true' \
        dbus-run-session -- bash -c '
            what=$1; shift; export WAYLAND_DISPLAY=wayland-bt
            case $what in
                gnome) export DBUS_SYSTEM_BUS_ADDRESS=$DBUS_SESSION_BUS_ADDRESS GNOME_SHELL_SESSION_MODE=user XDG_CURRENT_DESKTOP=GNOME
                    gnome-shell --headless --virtual-monitor 1600x1000 --unsafe-mode --wayland --wayland-display=wayland-bt --no-x11 ;;
                kde) export XDG_CURRENT_DESKTOP=KDE
                    kwin_wayland --virtual --width 1600 --height 1000 --socket wayland-bt --no-lockscreen ;;
            esac > "$T/shell.log" 2>&1 & shell=$!
            for i in $(seq 100); do [ -S "$XDG_RUNTIME_DIR/wayland-bt" ] && break; sleep 0.1; done
            sleep 1; "$@" --shell $shell 2>&1
            kill $shell; sleep 0.5; kill -9 $shell' _ "$@" 2>/dev/null
    [ -z "${LOG:-}" ] || tail -"$LOG" "$T/shell.log"
    fusermount3 -u "$T/run/doc" 2>/dev/null   # a portal's
    rm -rf "$T"
}

n=0
for d in $on; do
    rm -rf "${out:?}/$d"
    run=(python3 "$here/linux.py" --on "$d" --bin "$bin" --out "$out/$d" "${pass[@]}")
    case $d in
        gnome | kde) in_session "$d" "${run[@]}" > "$out/$d.txt" 2>&1 & ;;
        *) "$here/../linux/desktop.sh" --on "$d" --bin "$bin" run "$out" "${run[*]}" > "$out/$d.txt" 2>&1 & ;;
    esac
    n=$((n + 1)); [ $((n % 3)) -ne 0 ] || wait
done
wait
failed=0
for d in $on; do
    echo "== $d"; cat "$out/$d.txt"
    grep -q '^all of it is right' "$out/$d.txt" || failed=1
done
exit $failed
