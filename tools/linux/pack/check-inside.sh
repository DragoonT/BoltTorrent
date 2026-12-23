#!/bin/bash
# Inside a container of tools/linux/check-packages.sh: starts one package and says whether its window came.
#   check-inside.sh appimage|unpacked|tar|package <where the picture and the words go>
set -euo pipefail
kind=$1 to=$2
fail() { echo "   FAIL  $kind: $*"; [ ! -s "$to.txt" ] || tail -8 "$to.txt" | sed 's/^/         /'; exit 1; }
: > "$to.txt"
export HOME=/tmp/home XDG_RUNTIME_DIR=/tmp/run LANG=C.UTF-8
mkdir -p "$HOME" "$XDG_RUNTIME_DIR"; chmod 700 "$XDG_RUNTIME_DIR"
case $kind in
    appimage | unpacked)
        app=/tmp/BoltTorrent.AppImage
        cp /p/*.AppImage "$app"
        [ "$kind" = appimage ] || export APPIMAGE_EXTRACT_AND_RUN=1 ;;
    tar)
        tar -C /tmp -xzf /p/*.tar.gz
        /tmp/bolttorrent-*/install.sh > "$to.txt"
        app=$HOME/.local/bin/bolttorrent
        desktop-file-validate "$HOME/.local/share/applications/bolttorrent.desktop"
        grep -q "^application/x-bittorrent:bolttorrent-file$" "$HOME/.local/share/mime/icons" || fail "a .torrent has no picture" ;;
    package)
        app=$(command -v bolttorrent) || fail "it is not there"
        grep -q "^application/x-bittorrent:bolttorrent-file$" /usr/share/mime/icons || fail "a .torrent has no picture"
        grep -q "bolttorrent.desktop" /usr/share/applications/mimeinfo.cache || fail "it opens no links" ;;
esac
"$app" --help > "$to.txt" 2>&1 || fail "it does not start"
grep -q -- --offscreen "$to.txt" || fail "it says something else"

# The frame of the screen lies in a file.
mkdir -p /tmp/frame
Xvfb :7 -screen 0 1280x860x24 -fbdir /tmp/frame > /dev/null 2>&1 &
screen=$!
for _ in $(seq 100); do [ ! -e /tmp/.X11-unix/X7 ] || break; sleep 0.1; done
export DISPLAY=:7
unset WAYLAND_DISPLAY
"$app" --demo --lang en --theme dark --size 1200x800 --config /tmp/config.toml > "$to.txt" 2>&1 &
pid=$!
came= drawn=
for _ in $(seq 240); do
    kill -0 $pid 2>/dev/null || break
    if xwininfo -root -tree 2>/dev/null | grep -q '"BoltTorrent'; then
        came=1
        # A black window packs into 8 KB, the first page of BoltTorrent into 53.
        size=$(gzip -c /tmp/frame/Xvfb_screen0 | wc -c)
        if [ "$size" -gt 30000 ]; then drawn=1; break; fi
    fi
    sleep 0.25
done
sleep 1
cp /tmp/frame/Xvfb_screen0 "$to.xwd"
alive=; kill -0 $pid 2>/dev/null && alive=1
kill $pid 2>/dev/null || true
wait $pid 2>/dev/null || true
kill $screen 2>/dev/null || true
[ -n "$came" ] || fail "no window came"
[ -n "$drawn" ] || fail "the window stayed black"
[ -n "$alive" ] || fail "it ended by itself"
echo "   ok    $kind"
if [ "$kind" = tar ]; then
    /tmp/bolttorrent-*/install.sh --remove >> "$to.txt"
    left=$(find "$HOME/.local" -name '*bolttorrent*' ! -path '*/share/bolttorrent*' | head -3)
    [ -z "$left" ] || fail "install.sh --remove leaves $left"
    echo "   ok    install.sh takes it away again"
fi
