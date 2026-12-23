#!/bin/bash
# Starts the packages of dist/linux where people will: in containers of other distributions, with no network. In each the
# program has to say its --help, open its window and draw it, on a desktop that only draws into memory.
#
#   tools/linux/check-packages.sh                                  # every distribution below
#   tools/linux/check-packages.sh docker.io/library/debian:12      # only that one
#   tools/linux/check-packages.sh --dir <packages> --out <dir>     # what is looked at; where the pictures go
#
# The AppImage and the archive are tried everywhere, the .deb and .rpm where they belong. Needs podman or docker.
set -euo pipefail
root=$(cd "$(dirname "$0")/../.." && pwd)
dir=$root/dist/linux out=
where=()
while [ $# -gt 0 ]; do
    case $1 in
        --dir) dir=$2; shift ;;
        --out) out=$2; shift ;;
        -h | --help) sed -n '2,9p' "$0"; exit 0 ;;
        -*) echo "check-packages.sh: unknown option $1" >&2; exit 2 ;;
        *) where+=("$1") ;;
    esac
    shift
done
dir=$(cd "$dir" && pwd)
out=${out:-$dir/check}
mkdir -p "$out"; out=$(cd "$out" && pwd)
if [ ${#where[@]} -eq 0 ]; then
    # The oldest that are still in use, and the newest of two others. AlmaLinux 9 is RHEL 9.
    where=(docker.io/library/ubuntu:22.04 docker.io/library/debian:12 docker.io/library/almalinux:9 docker.io/library/fedora:latest)
    # Arch has no image for ARM.
    [ "$(uname -m)" != x86_64 ] || where+=(docker.io/library/archlinux:base)
fi
own=()
if command -v podman >/dev/null; then
    engine=(sudo podman) own=(--cgroups=disabled --security-opt label=disable)
elif command -v docker >/dev/null; then
    engine=(docker)
else
    echo "check-packages.sh needs podman or docker" >&2; exit 1
fi

failed=()
for image in "${where[@]}"; do
    name=$(basename "$image" | tr : -)
    echo "== $name"
    # What a desktop has, both ways to draw among it, and one that draws into memory with a processor for a graphics card.
    # Kept for the next time. BoltTorrent takes the way a person would get: in the two oldest the Vulkan for computers without a
    # graphics card leaves a window black on X11, and it has to see that by itself (sys/linux/start.rs). Debian has no font at all.
    case $name in
        ubuntu* | debian*) font=fonts-dejavu-core; [ "$name" != debian-12 ] || font=
            get='apt-get update -qq && DEBIAN_FRONTEND=noninteractive apt-get install -y -qq --no-install-recommends xvfb x11-utils '"$font"' libegl1 libgl1-mesa-dri libvulkan1 mesa-vulkan-drivers fuse3 desktop-file-utils shared-mime-info hicolor-icon-theme >/dev/null' ;;
        almalinux*) get='dnf -y -q install --setopt=install_weak_deps=False xorg-x11-server-Xvfb /usr/bin/xwininfo mesa-libEGL mesa-dri-drivers vulkan-loader mesa-vulkan-drivers dejavu-sans-fonts fuse3 desktop-file-utils shared-mime-info hicolor-icon-theme findutils >/dev/null' ;;
        fedora*) get='dnf -y -q install --setopt=install_weak_deps=False xorg-x11-server-Xvfb /usr/bin/xwininfo mesa-libEGL mesa-dri-drivers vulkan-loader mesa-vulkan-drivers dejavu-sans-fonts fuse3 desktop-file-utils shared-mime-info hicolor-icon-theme findutils >/dev/null' ;;
        archlinux*) get='pacman -Syu --noconfirm --needed xorg-server-xvfb xorg-xwininfo mesa vulkan-icd-loader vulkan-swrast ttf-dejavu fuse3 desktop-file-utils shared-mime-info hicolor-icon-theme >/dev/null' ;;
        *) echo "check-packages.sh does not know $image" >&2; exit 2 ;;
    esac
    printf 'FROM %s\nRUN %s\n' "$image" "$get" | "${engine[@]}" build -q -t "bolttorrent-check:$name" - >/dev/null
    # The package's own dependencies come from the network, before the start without one.
    case $name in
        ubuntu* | debian*) file=$(find "$dir" -maxdepth 1 -name '*.deb') install='apt-get update -qq && apt-get install -y -qq --no-install-recommends /p/*.deb' ;;
        fedora* | almalinux*) file=$(find "$dir" -maxdepth 1 -name '*.rpm') install='dnf -y -q install --setopt=install_weak_deps=False /p/*.rpm' ;;
        *) file= install= ;;
    esac
    kinds=(appimage unpacked tar)
    if [ -n "$file" ]; then
        kinds+=(package)
        box=bolttorrent-check-$$
        if "${engine[@]}" run "${own[@]}" --name "$box" -v "$dir:/p:ro" "bolttorrent-check:$name" sh -c "$install" > "$out/$name-install.txt" 2>&1; then
            "${engine[@]}" commit -q "$box" "bolttorrent-check:$name-package" >/dev/null
        else
            echo "   FAIL  the package does not install:"; tail -5 "$out/$name-install.txt" | sed 's/^/         /'
            failed+=("$name package"); kinds=(appimage unpacked tar)
        fi
        "${engine[@]}" rm -f "$box" >/dev/null
    fi
    for kind in "${kinds[@]}"; do
        tag=$name; [ "$kind" != package ] || tag=$name-package
        # An AppImage mounts itself; "unpacked" is a computer that does not let it.
        fuse=(); [ "$kind" != appimage ] || fuse=(--device /dev/fuse --cap-add SYS_ADMIN --security-opt apparmor=unconfined)
        if "${engine[@]}" run --rm "${own[@]}" "${fuse[@]}" --network=none -v "$dir:/p:ro" -v "$root/tools/linux/pack:/t:ro" -v "$out:/out" \
            "bolttorrent-check:$tag" bash /t/check-inside.sh "$kind" "/out/$name-$kind"; then :; else failed+=("$name $kind"); fi
    done
done
echo
[ ${#failed[@]} -eq 0 ] || { printf 'FAILED: %s\n' "${failed[@]}"; echo "what they said: $out"; exit 1; }
echo "All start. The pictures: $out"
