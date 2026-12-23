#!/bin/bash
# Builds a self-contained x86_64 AppImage for BoltTorrent.
#
#   tools/linux/build-appimage.sh                  # dist/linux/bolttorrent-<version>-linux-x86_64.AppImage
#   tools/linux/build-appimage.sh --local          # builds with the local Cargo profile (faster incremental rebuilds)
#   tools/linux/build-appimage.sh --no-build       # packages the binary that is already built
#   tools/linux/build-appimage.sh --out <dir>      # output directory (default: dist/linux)
#   tools/linux/build-appimage.sh --appimagetool <path>  # use a specific appimagetool binary
#
# Leaves host system libraries (glibc, Wayland, X11, Vulkan, OpenGL, D-Bus) provided by the
# target distribution so the AppImage stays small and runs across Arch/Omarchy, Ubuntu and Fedora.
# Note: the produced AppImage requires the build host's glibc version or newer (build on Ubuntu
# 22.04 / glibc 2.35 or older for broad distribution compatibility).
set -euo pipefail

root=$(cd "$(dirname "$0")/../.." && pwd)
here=$root/tools/linux
out=$root/dist/linux
build=1
profile=release
appimagetool=

while [ $# -gt 0 ]; do
    case $1 in
        --local) profile=local ;;
        --no-build) build= ;;
        --out) out=$2; shift ;;
        --appimagetool) appimagetool=$2; shift ;;
        *) echo "build-appimage.sh: unknown option $1" >&2; exit 2 ;;
    esac
    shift
done

say() { echo "== $*"; }
[ "$(uname -s)" = Linux ] || { echo "build-appimage.sh runs on Linux" >&2; exit 1; }
arch=$(uname -m)
[ "$arch" = x86_64 ] || { echo "build-appimage.sh currently supports x86_64 (got $arch)" >&2; exit 1; }

command -v cargo >/dev/null || PATH=$HOME/.cargo/bin:$PATH
command -v cargo >/dev/null || { echo "Rust is not installed: https://rustup.rs" >&2; exit 1; }

target=${CARGO_TARGET_DIR:-$root/target}
version=$(sed -n 's/^version *= *"\([^"]*\)".*/\1/p' "$root/crates/bolttorrent_desktop/Cargo.toml" | head -1)

# ---- build binary --------------------------------------------------------------------------------
if [ -n "$build" ]; then
    say "bolttorrent $version ($arch, $profile)"
    cd "$root"
    cargo build --locked --profile "$profile" -p bolttorrent-desktop
fi

binary=$target/$profile/bolttorrent
[ -x "$binary" ] || { echo "build-appimage.sh: binary not found at $binary" >&2; exit 1; }

# ---- assemble AppDir -----------------------------------------------------------------------------
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
appdir=$work/BoltTorrent.AppDir

mkdir -p \
    "$appdir/usr/bin" \
    "$appdir/usr/share/applications" \
    "$appdir/usr/share/icons/hicolor/256x256/apps" \
    "$appdir/usr/share/licenses/bolttorrent"

cp "$binary" "$appdir/usr/bin/bolttorrent"
chmod 0755 "$appdir/usr/bin/bolttorrent"

cp "$here/bolttorrent.desktop" "$appdir/bolttorrent.desktop"
cp "$here/bolttorrent.desktop" "$appdir/usr/share/applications/bolttorrent.desktop"

icon=$root/crates/bolttorrent_services/icons/icon.png
cp "$icon" "$appdir/bolttorrent.png"
cp "$icon" "$appdir/.DirIcon"
cp "$icon" "$appdir/usr/share/icons/hicolor/256x256/apps/bolttorrent.png"

cp "$root/LICENSE" "$root/NOTICE" "$root/THIRD-PARTY-NOTICES.md" \
    "$appdir/usr/share/licenses/bolttorrent/"

cat > "$appdir/AppRun" <<'EOF'
#!/bin/sh
HERE=$(dirname "$(readlink -f "$0")")
export PATH="$HERE/usr/bin:$PATH"
exec "$HERE/usr/bin/bolttorrent" "$@"
EOF
chmod 0755 "$appdir/AppRun"

# ---- locate or fetch appimagetool ----------------------------------------------------------------
APPIMAGETOOL_VERSION=1.9.1
APPIMAGETOOL_SHA256=ed4ce84f0d9caff66f50bcca6ff6f35aae54ce8135408b3fa33abfc3cb384eb0

if [ -z "$appimagetool" ]; then
    if command -v appimagetool >/dev/null 2>&1; then
        appimagetool=$(command -v appimagetool)
    else
        tools_dir=$target/appimage-tools
        appimagetool=$tools_dir/appimagetool-${APPIMAGETOOL_VERSION}-x86_64.AppImage
        if [ ! -x "$appimagetool" ]; then
            mkdir -p "$tools_dir"
            say "downloading appimagetool ${APPIMAGETOOL_VERSION} (x86_64)"
            curl -fsSL \
                "https://github.com/AppImage/appimagetool/releases/download/${APPIMAGETOOL_VERSION}/appimagetool-x86_64.AppImage" \
                -o "$appimagetool.tmp"
            printf '%s  %s\n' "$APPIMAGETOOL_SHA256" "$appimagetool.tmp" | sha256sum -c - >/dev/null
            chmod 0755 "$appimagetool.tmp"
            mv "$appimagetool.tmp" "$appimagetool"
        fi
    fi
fi

# ---- pack AppImage -------------------------------------------------------------------------------
mkdir -p "$out"
image=$out/bolttorrent-$version-linux-$arch.AppImage
say "packing $image"
ARCH=$arch APPIMAGE_EXTRACT_AND_RUN=1 "$appimagetool" --no-appstream "$appdir" "$image"
chmod 0755 "$image"
say "$image  $(du -h "$image" | cut -f1)"
