#!/bin/bash
# Collects clues when BoltTorrent.app does not start on a Mac (issue #18: the Dock icon
# bounces, the main thread never leaves _dyld_start). Read only: it starts nothing, writes nothing
# but a temporary file of `sample` (removed at the end), changes no setting and needs no sudo.
#
#   tools/mac/diagnose-launch.sh                     # /Applications/BoltTorrent.app and its processes
#   tools/mac/diagnose-launch.sh --app <path>        # another copy of BoltTorrent.app
#   tools/mac/diagnose-launch.sh --pid <pid>         # the stuck process, when it is not found by its path
#   tools/mac/diagnose-launch.sh --sample            # also a 1 s sample of every stuck process
#   tools/mac/diagnose-launch.sh --log               # also what syspolicyd, amfid, XProtect and the
#                                                    # kernel said about bolttorrent in the last 15 minutes
#   tools/mac/diagnose-launch.sh --extensions        # also the system extensions (antivirus and the like
#                                                    # can hold every new process until they allow it)
#   tools/mac/diagnose-launch.sh --all               # all three
#
# It runs on the bash of macOS (3.2) and on a Mac without Xcode: tools that would ask to install the
# command line developer tools (otool, lipo) are used only when they are installed. Review the
# output for personal paths, log messages and extension names before sharing it.
set -uo pipefail

app=/Applications/BoltTorrent.app
pids= sample= log= extensions=
while [ $# -gt 0 ]; do
    case $1 in
        --app) [ -n "${2-}" ] || { echo "--app needs a path" >&2; exit 2; }; app=${2%/}; shift ;;
        --pid)
            case ${2-} in ""|0*|*[!0-9]*) echo "--pid needs a positive process ID" >&2; exit 2 ;; esac
            pids="$pids $2"; shift ;;
        --sample) sample=1 ;;
        --log) log=1 ;;
        --extensions) extensions=1 ;;
        --all) sample=1 log=1 extensions=1 ;;
        -h | --help) sed -n '2,19p' "$0"; exit 0 ;;
        *) echo "diagnose-launch.sh: what is $1?" >&2; exit 2 ;;
    esac
    shift
done
[ "$(uname)" = Darwin ] || { echo "diagnose-launch.sh runs on a Mac" >&2; exit 1; }

section() { printf '\n## %s\n' "$*"; }
indent() { sed 's/^/    /'; }
devtools=
xcode-select -p >/dev/null 2>&1 && devtools=1

section "this Mac"
sw_vers | indent
echo "    machine: $(uname -m), $(sysctl -n machdep.cpu.brand_string 2>/dev/null)"
[ "$(sysctl -n sysctl.proc_translated 2>/dev/null)" = 1 ] && echo "    this shell runs under Rosetta"
echo "    Gatekeeper: $(spctl --status 2>&1)"

section "the app: $app"
plist=$app/Contents/Info.plist
if [ ! -f "$plist" ]; then
    echo "    no Info.plist there: is the app at this path? (--app <path>)"
    exit 1
fi
case $app in */AppTranslocation/*) echo "    runs from a translocated copy (macOS moved it to a random folder)" ;; esac
key() { plutil -extract "$1" raw "$plist" 2>/dev/null || echo "?"; }
exe=$app/Contents/MacOS/$(key CFBundleExecutable)
echo "    version $(key CFBundleShortVersionString), build $(key CFBundleVersion), commit $(key BoltTorrentCommit)"
echo "    identifier $(key CFBundleIdentifier), needs macOS $(key LSMinimumSystemVersion)"
echo "    executable: $(file -b "$exe" 2>&1 | head -3 | tr '\n' ' ')"
echo "    size: $(stat -f %z "$exe" 2>/dev/null) bytes, owner $(stat -f %Su "$exe" 2>/dev/null), mode $(stat -f %Sp "$exe" 2>/dev/null)"

section "quarantine mark (flags;time;agent; 0x40 in the flags = the user allowed it)"
for f in "$app" "$exe"; do
    q=$(xattr -p com.apple.quarantine "$f" 2>/dev/null) || q=
    if [ -n "$q" ]; then
        flags=${q%%;*}
        approved=no
        case $flags in
            "" | *[!0-9a-fA-F]*) approved="? (flags not hexadecimal)" ;;
            *) [ $((0x$flags & 0x40)) -ne 0 ] && approved=yes ;;
        esac
        echo "    ${f#"$app"/}: $(echo "$q" | cut -d';' -f1-3)  (user allowed: $approved)"
    else
        echo "    ${f#"$app"/}: none"
    fi
done
others=$(xattr "$exe" 2>/dev/null | grep -v '^com.apple.quarantine$' | tr '\n' ' ')
[ -n "$others" ] && echo "    other attributes of the executable: $others"

section "signature"
archs=$(file -b "$exe" | grep -o -E 'arm64e?|x86_64' | sort -u)
for a in $archs; do
    echo "    [$a]"
    codesign -dvvv --arch "$a" "$app" 2>&1 \
        | grep -E '^(Identifier|Format|CodeDirectory|CDHash|Authority|TeamIdentifier|Runtime Version|Signature)' | indent
done
echo "    entitlements:"
codesign -d --entitlements - --xml "$app" 2>/dev/null | plutil -p - 2>/dev/null | indent
echo "    verify:"
codesign --verify --strict --deep -vv "$app" 2>&1 | indent
echo "    Gatekeeper's verdict for this copy:"
spctl --assess -vv --type execute "$app" 2>&1 | indent
if [ -n "$devtools" ]; then
    echo "    built for (LC_BUILD_VERSION):"
    for a in $archs; do
        printf '    [%s] ' "$a"
        otool -arch "$a" -l "$exe" 2>/dev/null | awk '/LC_BUILD_VERSION/ { b = 1 } b && /minos|sdk/ { printf "%s %s  ", $1, $2 } b && /sdk/ { exit }'
        echo
    done
fi

section "processes of this app"
# by path, ignoring case: started from Terminal as .../MacOS/BoltTorrent it is the same file
found=$(ps -axo pid=,comm= | awk -v e="$exe" '{ p = $1; $1 = ""; sub(/^ /, ""); if (tolower($0) == tolower(e)) print p }')
pids=$(printf '%s\n' "$pids" "$found" | tr ' ' '\n' | grep -E '^[1-9][0-9]*$' | sort -un | tr '\n' ' ')
if [ -z "${pids// /}" ]; then
    echo "    none running (start it the usual way, wait until it hangs, then run this again)"
else
    echo "    PID   PPID  STAT  ELAPSED      (STAT T = stopped; U = waiting in the kernel; E = exiting)"
    for p in $pids; do
        ps -o pid=,ppid=,stat=,etime= -p "$p" 2>/dev/null | indent || echo "    $p is gone"
        parent=$(ps -o ppid= -p "$p" 2>/dev/null | tr -d ' ')
        [ -n "$parent" ] && echo "      parent: $(ps -o comm= -p "$parent" 2>/dev/null)"
        echo "      threads: $(ps -M -p "$p" 2>/dev/null | tail -n +2 | wc -l | tr -d ' ')"
    done
fi
if [ -n "$sample" ] && [ -n "${pids// /}" ]; then
    tmp=$(mktemp -d) || exit 1
    trap 'rm -f -- "$tmp"/*.txt; rmdir "$tmp"' EXIT
    for p in $pids; do
        section "sample of $p (1 s)"
        if sample "$p" 1 -mayDie -file "$tmp/$p.txt" >/dev/null 2>&1; then
            sed -n '/^Call graph:/,/^Total number in stack/p' "$tmp/$p.txt" | head -40 | indent
            grep -E '^(Process|Path|Code Type|Parent Process|OS Version|Launch Time):' "$tmp/$p.txt" \
                | sed 's#/Users/[^/]*/#~/#' | indent
        else
            echo "    sample could not attach to $p"
        fi
    done
fi

if [ -n "$extensions" ]; then
    section "system extensions (endpoint security clients can hold a process before its first instruction)"
    systemextensionsctl list 2>&1 | indent
fi

if [ -n "$log" ]; then
    section "log of the last 15 minutes about bolttorrent (syspolicyd, amfid, XProtect, kernel, launchd, runningboardd)"
    log show --last 15m --style compact --predicate '(process == "syspolicyd" OR process == "amfid"
        OR process BEGINSWITH "XProtect" OR process == "kernel" OR process == "launchd" OR process == "runningboardd"
        OR process == "trustd") AND (eventMessage CONTAINS[c] "bolttorrent")' 2>&1 \
        | sed 's#/Users/[^/ ]*/#~/#g' | tail -n 120 | indent
fi
echo
