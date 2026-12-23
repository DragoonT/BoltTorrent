#!/bin/bash
# Compiles BoltTorrent inside the old base (base.Containerfile) and puts what every package is made of into $CARGO_TARGET_DIR/stage:
# the program and the libraries that not every desktop has. Started by tools/linux/build-packages.sh; PROFILE says how.
set -euo pipefail
cd "$(dirname "$0")/../../.."
profile=${PROFILE:-release}
stage=$CARGO_TARGET_DIR/stage

# The program looks for its libraries beside itself first, and theirs too: DT_RPATH, which DT_RUNPATH would not do.
export RUSTFLAGS="${RUSTFLAGS:-} -C link-arg=-Wl,-rpath,\$ORIGIN/../lib/bolttorrent -C link-arg=-Wl,--disable-new-dtags"
cargo build --locked --profile "$profile" -p bolttorrent-desktop

rm -rf "$stage"
mkdir -p "$stage/lib"
cp "$CARGO_TARGET_DIR/$profile/bolttorrent" "$stage/bolttorrent"

# Not on every desktop, so they travel along (all three are MIT). Always ours, never one of ours beside one of the
# computer's: libxkbcommon-x11 hands its insides to libxkbcommon, and two versions of them would not fit together.
for lib in /opt/xkbcommon/lib/libxkbcommon.so.0 /opt/xkbcommon/lib/libxkbcommon-x11.so.0 /usr/lib64/libxcb-xkb.so.1; do
    cp -L "$lib" "$stage/lib/"
    chmod 755 "$stage/lib/${lib##*/}"
    strip --strip-unneeded "$stage/lib/${lib##*/}"
done
mkdir -p "$stage/licenses"
cp /opt/xkbcommon/LICENSE "$stage/licenses/LICENSE-libxkbcommon.txt"
# The distribution leaves this one out: https://gitlab.freedesktop.org/xorg/lib/libxcb/-/blob/master/COPYING
cp tools/linux/pack/LICENSE-libxcb.txt "$stage/licenses/"
