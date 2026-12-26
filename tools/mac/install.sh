#!/bin/bash
# Puts dist/mac/BoltTorrent.app into /Applications of this Mac and starts it.
#
#   tools/mac/install.sh               # replace the open BoltTorrent and start the new one
#   tools/mac/install.sh --no-start    # leave it closed if it was closed
#   tools/mac/install.sh <app>         # another copy of BoltTorrent.app
#
# The copy in dist/mac is gone afterwards: macOS would count it as a second BoltTorrent.
# The open BoltTorrent is asked to make way (crates/bolttorrent_winint/src/handover/mac.rs): it saves its list, stops
# announcing and lets go of its folder, and its window stands until the new one's is there. One that does not know how is
# asked to quit as its menu does. While it is still moving files nothing is replaced. The old copy comes back if anything
# fails. The list and the settings live in ~/Library/Application Support/BoltTorrent and are never touched.
set -euo pipefail

root=$(cd "$(dirname "$0")/../.." && pwd)
new=$root/dist/mac/BoltTorrent.app
start=1
while [ $# -gt 0 ]; do
    case $1 in
        --no-start) start= ;;
        *) new=$1 ;;
    esac
    shift
done
to=/Applications/BoltTorrent.app
exe=$to/Contents/MacOS/bolttorrent

say() { echo "== $*"; }
[ -x "$new/Contents/MacOS/bolttorrent" ] || { echo "install.sh: no app at $new (tools/mac/build.sh makes it)" >&2; exit 1; }
codesign --verify --strict --deep "$new"

# the processes of the installed app, by its path
running() { ps -axo pid=,comm= | awk -v e="$exe" '{ p = $1; $1 = ""; sub(/^ /, ""); if ($0 == e) print p }'; }

stage=/Applications/.BoltTorrent.app.new
old=/Applications/.BoltTorrent.app.old
rm -rf "$stage" "$old"
ditto "$new" "$stage"
codesign --verify --strict --deep "$stage"

sign() { echo "user.uid.$(id -u).dev.bolttorrent.$1.$pid"; }
kept() { notifyutil -g "$(sign "$1")" 2>/dev/null | awk '{ print $NF }'; }
left() { ! kill -0 "$pid" 2>/dev/null || [ "$(kept let-go)" = 2 ]; }

was=$(running)
beside=
if [ -n "$was" ]; then
    pid=$(echo $was | awk '{ print $1 }')
    if [ "$(kept make-way)" = 1 ]; then
        say "asking the open BoltTorrent to make way (PID $pid)"
        notifyutil -s "$(sign make-way)" 2 -p "$(sign make-way)" >/dev/null
    else
        say "asking the open BoltTorrent to quit (PID $pid)"
        "$exe" --do quit >/dev/null 2>&1 || true
    fi
    for _ in $(seq 1 1200); do
        ! left || break
        sleep 0.05
    done
    if ! left; then
        echo "install.sh: BoltTorrent is still closing. Nothing was replaced: let it finish its file moves and try again" >&2
        rm -rf "$stage"
        exit 1
    fi
    if kill -0 "$pid" 2>/dev/null; then beside=1; fi
fi

if [ -d "$to" ]; then mv "$to" "$old"; fi
if ! mv "$stage" "$to"; then
    if [ -d "$old" ]; then mv "$old" "$to"; fi
    [ -z "$beside" ] || open -n -g "$to"
    echo "install.sh: the new copy could not take its place, the old one stays" >&2
    exit 1
fi
lsregister=/System/Library/Frameworks/CoreServices.framework/Frameworks/LaunchServices.framework/Support/lsregister
if [ -n "$beside" ]; then
    # The new one comes up behind the window that stands, which goes then.
    "$lsregister" -f "$to" || true
    open -n -g "$to"
fi
rm -rf "$old"

# macOS learns what it opens: .torrent files and magnet links
if [ -x "$lsregister" ]; then
    # One BoltTorrent on this Mac: with a second copy around, a link could open that one.
    if [ "$new" = "$root/dist/mac/BoltTorrent.app" ]; then
        "$lsregister" -u "$new" >/dev/null 2>&1 || true
        rm -rf "$new"
    fi
    "$lsregister" -f "$to" || true
fi
version=$(plutil -extract CFBundleShortVersionString raw "$to/Contents/Info.plist")
commit=$(plutil -extract BoltTorrentCommit raw "$to/Contents/Info.plist" 2>/dev/null || true)
say "installed: $to  $version ($commit)"

if [ -n "$start" ] || [ -n "$was" ]; then
    [ -n "$beside" ] || open "$to"
    # One that stood goes when the new one's window is there.
    for _ in $(seq 1 180); do
        now=$(running)
        if [ -n "$now" ] && [ "$(echo $now)" != "${pid:-}" ] && [ "$(echo $now | wc -w)" -eq 1 ]; then break; fi
        sleep 0.25
    done
    sleep 3
    pid=$(running)
    [ -n "$pid" ] || { echo "install.sh: BoltTorrent did not start, or ended at once" >&2; exit 1; }
    say "started (PID $(echo $pid))"
fi
