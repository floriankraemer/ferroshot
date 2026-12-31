# syntax=docker/dockerfile:1

# ---------------------------------------------------------------------------
# base: pinned Rust toolchain via rustup plus common build tools.
# ---------------------------------------------------------------------------
# Ubuntu 22.04 (glibc 2.35) so the release binaries run on the oldest supported desktop distro.
FROM ubuntu:22.04@sha256:b000e69a50ff940390233025e7a337fb8469b509e2334fa4d018ac30f3e18cdb AS base

ENV DEBIAN_FRONTEND=noninteractive \
    RUSTUP_HOME=/usr/local/rustup \
    CARGO_HOME=/usr/local/cargo \
    PATH=/usr/local/cargo/bin:$PATH

ARG RUST_VERSION=1.100.0
ARG RUSTUP_VERSION=1.29.3
ARG RUSTUP_SHA256_X86_64=b1c8cb14e30889e7e2999e6b69e62d9e9b9ffc0f4df8180564d306d9680e6c55
ARG RUSTUP_SHA256_AARCH64=9f608c142e0e38a78957d0661ba1dfaf0b6fb37184cfaa4b9a0aa57af6184282
ARG SCCACHE_SHA256_X86_64=67c4a96dd237c1f518f6b36083f270f9976d516f1e57fce891755ea782e50006
ARG SCCACHE_SHA256_AARCH64=821a86343191aa1cbab74bd42f9e93c9a63bf85e4742945f40d3ae84193c1c77

RUN apt-get update && apt-get install -y --no-install-recommends \
        ca-certificates curl build-essential pkg-config git \
    && rm -rf /var/lib/apt/lists/*

RUN arch="$(uname -m)" \
    && case "$arch" in \
        x86_64) sha="$RUSTUP_SHA256_X86_64" ;; \
        aarch64) sha="$RUSTUP_SHA256_AARCH64" ;; \
        *) echo "unsupported arch $arch" >&2; exit 1 ;; \
    esac \
    && curl --proto '=https' --tlsv1.2 -fsSL -o /tmp/rustup-init \
        "https://static.rust-lang.org/rustup/archive/${RUSTUP_VERSION}/${arch}-unknown-linux-gnu/rustup-init" \
    && echo "$sha  /tmp/rustup-init" | sha256sum -c - \
    && chmod +x /tmp/rustup-init \
    && /tmp/rustup-init -y --no-modify-path --profile minimal \
        --default-toolchain "${RUST_VERSION}" \
        --component clippy,rustfmt \
    && rm /tmp/rustup-init \
    && rustc --version && cargo --version

# sccache is a compiler-output cache keyed on source, flags and the target
# directory path. A `cargo clean` rebuild at the same path hits it fully; a
# build at a different target path misses. Pinned binary release (x86_64 or
# aarch64, matching the build host), not
# `cargo install`, which would compile it from source on every image rebuild.
ARG SCCACHE_VERSION=0.17.0
RUN arch="$(uname -m)" \
    && case "$arch" in \
        x86_64) sha="$SCCACHE_SHA256_X86_64" ;; \
        aarch64) sha="$SCCACHE_SHA256_AARCH64" ;; \
        *) echo "unsupported arch $arch" >&2; exit 1 ;; \
    esac \
    && dir="sccache-v${SCCACHE_VERSION}-${arch}-unknown-linux-musl" \
    && curl --proto '=https' --tlsv1.2 -fsSL -o /tmp/sccache.tar.gz \
      "https://github.com/mozilla/sccache/releases/download/v${SCCACHE_VERSION}/${dir}.tar.gz" \
    && echo "$sha  /tmp/sccache.tar.gz" | sha256sum -c - \
    && tar -xzf /tmp/sccache.tar.gz -C /tmp \
    && mv "/tmp/${dir}/sccache" /usr/local/cargo/bin/sccache \
    && chmod +x /usr/local/cargo/bin/sccache \
    && rm -rf /tmp/sccache.tar.gz "/tmp/${dir}" \
    && sccache --version

# cargo-chef builds the dependencies alone, from a recipe without the sources
# and the workspace version, so that step is an ordinary cached layer.
ARG CARGO_CHEF_VERSION=0.1.79
ARG CARGO_CHEF_SHA256_X86_64=691dab93f98ca8d9008a2fa2968cb66fc536ccd62e3654ab798c147f7e0625f5
ARG CARGO_CHEF_SHA256_AARCH64=88e7cc098891895068489621dd2fb70612f4d1576fe20d8e97b9dc5932dfca17
RUN arch="$(uname -m)" \
    && case "$arch" in \
          x86_64) sha="$CARGO_CHEF_SHA256_X86_64" ;; \
          aarch64) sha="$CARGO_CHEF_SHA256_AARCH64" ;; \
          *) echo "no cargo-chef checksum for $arch" >&2; exit 1 ;; \
       esac \
    && dir="cargo-chef-${arch}-unknown-linux-musl" \
    && curl --proto '=https' --tlsv1.2 -fsSL -o /tmp/cargo-chef.tar.xz \
      "https://github.com/LukeMathWalker/cargo-chef/releases/download/v${CARGO_CHEF_VERSION}/${dir}.tar.xz" \
    && echo "${sha}  /tmp/cargo-chef.tar.xz" | sha256sum -c - \
    && tar -xJf /tmp/cargo-chef.tar.xz -C /tmp \
    && install -m 755 "/tmp/${dir}/cargo-chef" /usr/local/cargo/bin/cargo-chef \
    && rm -rf /tmp/cargo-chef.tar.xz "/tmp/${dir}" \
    && cargo chef --version

# sccache does not cache incremental compilation, and dev builds enable it, so
# turn it off for the cache to hit.
ENV RUSTC_WRAPPER=sccache \
    SCCACHE_DIR=/sccache \
    CARGO_INCREMENTAL=0

WORKDIR /workspace

# ---------------------------------------------------------------------------
# planner: reduces the workspace to its dependency recipe. It runs on every
# source change, but its output, and so every layer built from it, only changes
# with the dependencies.
# ---------------------------------------------------------------------------
FROM base AS planner

COPY . .
RUN cargo chef prepare --recipe-path recipe.json

# ---------------------------------------------------------------------------
# linux-builder: toolchain plus the runtime and dev libraries egui/winit need,
# and an X server so GUI tests can run headless.
# ---------------------------------------------------------------------------
FROM base AS linux-builder

RUN apt-get update && apt-get install -y --no-install-recommends \
        libxkbcommon-dev libxkbcommon-x11-0 \
        libwayland-dev libwayland-client0 \
        libx11-dev libxcursor-dev libxi-dev libxrandr-dev libxcb1-dev \
        libgl1 libgl1-mesa-dri libegl1 \
        xvfb xauth x11-xserver-utils xdotool imagemagick xxd \
        libgstreamer1.0-dev libgstreamer-plugins-base1.0-dev libpipewire-0.3-dev libclang-dev \
        gstreamer1.0-tools gstreamer1.0-plugins-base gstreamer1.0-plugins-good \
        gstreamer1.0-plugins-bad gstreamer1.0-plugins-ugly gstreamer1.0-libav gstreamer1.0-gl \
        gstreamer1.0-pipewire gstreamer1.0-pulseaudio \
    && rm -rf /var/lib/apt/lists/* \
    && groupadd --gid 2000 cargocache \
    && mkdir -p /usr/local/cargo/registry /usr/local/cargo/git /sccache /target \
    && chgrp cargocache /usr/local/cargo/registry /usr/local/cargo/git /sccache /target \
# Group write is intended: the unprivileged `make` user joins cargocache to fill the cache volumes.
    && chmod 2775 /usr/local/cargo/registry /usr/local/cargo/git /sccache /target # NOSONAR

ENV CARGO_TARGET_DIR=/workspace/target

# ---------------------------------------------------------------------------
# linux-artifact: release binaries, exported as dist/linux/.
# The dependencies are a layer, not a target cache mount: CI exports layers to
# the GitHub cache, but never cache mounts.
# ---------------------------------------------------------------------------
FROM linux-builder AS linux-deps

COPY --from=planner /workspace/recipe.json .
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/sccache \
    cargo chef cook --release --locked -p ferroshot-gui -p ferroshot-cli --features ferroshot-gui/gstreamer

FROM linux-deps AS linux-build

COPY . .
ARG FERROSHOT_GIT_HASH
ARG FERROSHOT_BUILD_DATE
ENV FERROSHOT_GIT_HASH=$FERROSHOT_GIT_HASH FERROSHOT_BUILD_DATE=$FERROSHOT_BUILD_DATE
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/sccache \
    cargo build --release --locked -p ferroshot-gui -p ferroshot-cli --features ferroshot-gui/gstreamer \
    && mkdir -p /out && cp target/release/ferroshot-gui target/release/ferroshot /out/

FROM scratch AS linux-artifact
COPY --from=linux-build /out/ /linux/
USER 65534:65534

# ---------------------------------------------------------------------------
# windows-builder: mingw-w64 cross toolchain for the windows-gnu target.
# ---------------------------------------------------------------------------
FROM base AS windows-builder

RUN apt-get update && apt-get install -y --no-install-recommends \
        mingw-w64 \
    && rm -rf /var/lib/apt/lists/* \
    && rustup target add x86_64-pc-windows-gnu

ENV CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER=x86_64-w64-mingw32-gcc

FROM windows-builder AS windows-deps

COPY --from=planner /workspace/recipe.json .
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/sccache \
    cargo chef cook --release --locked --target x86_64-pc-windows-gnu -p ferroshot-gui -p ferroshot-cli

FROM windows-deps AS windows-build

COPY . .
ARG FERROSHOT_GIT_HASH
ARG FERROSHOT_BUILD_DATE
ENV FERROSHOT_GIT_HASH=$FERROSHOT_GIT_HASH FERROSHOT_BUILD_DATE=$FERROSHOT_BUILD_DATE
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/sccache \
    cargo build --release --locked --target x86_64-pc-windows-gnu -p ferroshot-gui -p ferroshot-cli \
    && mkdir -p /out && cp target/x86_64-pc-windows-gnu/release/ferroshot-gui.exe target/x86_64-pc-windows-gnu/release/ferroshot.exe /out/

FROM scratch AS windows-artifact
COPY --from=windows-build /out/ /windows/
USER 65534:65534
