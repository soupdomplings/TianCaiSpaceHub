#!/usr/bin/env bash
# Run on a fresh native GitHub runner, after building assets/remote-web.
set -euo pipefail
arch=${1:?expected amd64 or arm64}
cpu=$(uname -m)
case "$arch:$cpu" in
    amd64:x86_64)
        proto_cpu=x86_64
        proto_sha=3e866620c5be27664f3d2fa2d656b5f3e09b5152b42f1bedbf427b333e90021a
        cmake_sha=630615d8e98ac33eba7fbe472626dff5c899c85af3c024585ae109166a6909d0
        ;;
    arm64:aarch64)
        proto_cpu=aarch_64
        proto_sha=6427349140e01f06e049e707a58709a4f221ae73ab9a0425bc4a00c8d0e1ab32
        cmake_sha=609735983e3bdf24b6ab379d918458d64196fe72b98226f62dd5e9fe7b2997cc
        ;;
    *) echo "Unsupported native build: $arch on $cpu" >&2; exit 1 ;;
esac

test -s assets/remote-web/index.html
stage=$(mktemp -d "${RUNNER_TEMP:?}/hub-deb.XXXXXXXX")
out=$PWD/target/linux-deb
mkdir -p "$stage"/{cargo,tools/cmake,build} "$out"

rust=1.99.0
rustup toolchain install "$rust" --profile minimal --no-self-update
sysroot=$(rustup run "$rust" rustc --print sysroot)
CARGO_HOME="$stage/cargo" rustup run "$rust" cargo fetch --locked --target "$cpu-unknown-linux-gnu"

download() {
    curl --fail --location --silent --show-error --retry 3 --proto '=https' "$1" -o "$stage/$2"
    printf '%s  %s\n' "$3" "$stage/$2" | sha256sum -c -
}
download "https://github.com/protocolbuffers/protobuf/releases/download/v29.3/protoc-29.3-linux-$proto_cpu.zip" protoc.zip "$proto_sha"
unzip -q "$stage/protoc.zip" -d "$stage/tools/protoc"
chmod 755 "$stage/tools/protoc/bin/protoc"
download "https://github.com/Kitware/CMake/releases/download/v3.31.8/cmake-3.31.8-linux-$cpu.tar.gz" cmake.tar.gz "$cmake_sha"
tar -xzf "$stage/cmake.tar.gz" -C "$stage/tools/cmake" --strip-components=1

# Use exactly the source and checksum selected by the vendored GUI bindings.
wx_build=vendor/wxdragon/rust/wxdragon-sys/build.rs
wx_url=$(sed -n 's/^const WX_SRC_URL: &str = "\(.*\)";[[:space:]]*$/\1/p' "$wx_build")
wx_sha=$(sed -n 's/^const WX_SRC_URL_SHA256: &str = "\([a-f0-9]\{64\}\)";[[:space:]]*$/\1/p' "$wx_build")
test -n "$wx_sha"
download "$wx_url" wx.zip "$wx_sha"
unzip -q "$stage/wx.zip" -d "$stage/tools/wxWidgets"
test -s "$stage/tools/wxWidgets/CMakeLists.txt"
test -s "$stage/tools/wxWidgets/include/wx/version.h"

# Only the native toolchain and fetched sources cross the ABI boundary.
image="tcshub-deb:$arch"
docker build -t "$image" -f packaging/linux/Dockerfile packaging/linux
docker run --rm --network=none --user "$(id -u):$(id -g)" -e HOME=/tmp \
    -v "$PWD:/src:ro" -v "$sysroot:/rust:ro" -v "$stage/tools:/tools:ro" \
    -v "$stage/cargo:/cargo" -v "$stage/build:/build" -v "$out:/out" \
    "$image" bash scripts/package-linux-deb.sh "$arch"

# Give each download the verified DEB's own system, release and architecture.
for system in Kylin-V10 UOS-V20; do
    files=("$out"/TianCaiSpaceHub-*-"$system-$arch.deb")
    [[ ${#files[@]} == 1 && -s "${files[0]}" && -s "${files[0]}.sha256" ]]
    name=$(basename "${files[0]}" .deb)
    key=${system%%-*}
    printf '%s=%s\n' "${key,,}" "$name" >> "${GITHUB_OUTPUT:-/dev/stdout}"
done
