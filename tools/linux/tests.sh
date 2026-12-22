#!/bin/bash
# Builds the tests once and runs their programs several at a time; says at the end what failed.
#
#   tools/linux/tests.sh                              # everything that exists on Linux
#   tools/linux/tests.sh -p bolttorrent-core          # one crate; more -p for more
#   tools/linux/tests.sh -p bolttorrent-core -- adapter   # only tests with this in their name
#   AT_ONCE=2 tools/linux/tests.sh                    # programs at a time (4)
#
# From Windows: tools/linux/wsl.sh 'tools/linux/tests.sh -p bolttorrent-core'. Each program's output stays in
# $CARGO_TARGET_DIR/test-logs. Runs on the network of the computer it is started on: the tests use loopback only.
set -euo pipefail
cd "$(dirname "$0")/../.."
which=()
while [ $# -gt 0 ] && [ "$1" != -- ]; do which+=("$1"); shift; done
[ $# -eq 0 ] || shift
# What only Windows has: the first window, the installer, the registry.
[ ${#which[@]} -gt 0 ] || which=(--workspace --exclude bolttorrent --exclude bolttorrent-setup --exclude bolttorrent-winint)

logs=${CARGO_TARGET_DIR:-target}/test-logs
rm -rf "$logs"; mkdir -p "$logs"
cargo test --locked --no-run --message-format=json-render-diagnostics "${which[@]}" > "$logs/build.json" 2> >(grep -vE '^ *(Compiling|Downloaded|Downloading|Executable) ' >&2)
jq -r 'select(.reason == "compiler-artifact" and .executable != null and .profile.test)
    | [.executable, (.manifest_path | sub("/Cargo.toml$"; "")), .target.name] | @tsv' "$logs/build.json" > "$logs/programs"

run() {
    IFS=$'\t' read -r exe dir name <<< "$1"
    out=$logs/$(basename "$dir")-$name.txt
    (cd "$dir" && CARGO_MANIFEST_DIR=$dir timeout 900 "$exe" "${@:2}") > "$out" 2>&1 && ok=ok || ok=FAILED
    echo "$ok  $(basename "$dir") $name: $(grep -E '^test result' "$out" | sed 's/; 0 measured.*in /; /' || tail -1 "$out")"
}
export -f run; export logs
start=$SECONDS
tr '\n' '\0' < "$logs/programs" | xargs -0 -P "${AT_ONCE:-4}" -I{} bash -c 'run "$@"' _ {} "$@" | sort | tee "$logs/summary"
echo "== $(wc -l < "$logs/programs") programs in $((SECONDS - start)) s"
grep -hE '^test .* \.\.\. FAILED$' "$logs"/*.txt | sort -u || true
! grep -q ^FAILED "$logs/summary"
