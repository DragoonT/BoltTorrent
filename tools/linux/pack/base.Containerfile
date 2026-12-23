# Where the packages for Linux are compiled: AlmaLinux 8. Its glibc is 2.28 (2018), and a program made with it starts on
# everything newer: Ubuntu 20.04, Debian 10, RHEL 8, and all that came after. It gets security updates until 2029.
#
# The image and rustup are pinned by checksum. A newer image: `podman pull almalinux:8`, `podman image inspect … .Digest`.
FROM docker.io/library/almalinux:8@sha256:768bedc30fe0a536adb0a65d2eddb7caad364e514fbddd0ae9e026975f590342

RUN dnf -y -q install --setopt=install_weak_deps=False --enablerepo=powertools \
        gcc gcc-c++ make cmake perl pkgconf-pkg-config findutils diffutils binutils xz tar gzip \
        libxkbcommon-devel libxkbcommon-x11-devel libxcb-devel wayland-devel fontconfig-devel freetype-devel \
    && dnf clean all

ENV RUSTUP_HOME=/opt/rustup CARGO_HOME=/opt/cargo PATH=/opt/cargo/bin:/usr/local/bin:/usr/bin:/bin
ARG RUSTUP=1.29.4
ARG RUST=1.100.0
RUN set -eu; arch=$(uname -m); \
    case $arch in \
        x86_64)  sum=dd881cd289f588cae10e098b675fe77e2dc66cba7246a2ef2381f33a0f363c13 ;; \
        aarch64) sum=62688ed6e38d7331725d3d7d6029811188350be85d74f07f6edf22929a8a9125 ;; \
        *) echo "no rustup for $arch" >&2; exit 1 ;; \
    esac; \
    curl -fsSL --retry 3 -o /tmp/rustup-init "https://static.rust-lang.org/rustup/archive/$RUSTUP/$arch-unknown-linux-gnu/rustup-init"; \
    echo "$sum  /tmp/rustup-init" | sha256sum -c -; \
    chmod 755 /tmp/rustup-init; \
    /tmp/rustup-init -y -q --profile minimal --no-modify-path --default-toolchain "$RUST"; \
    rm /tmp/rustup-init; chmod -R a+rX /opt/rustup /opt/cargo
