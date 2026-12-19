# Use the same old libc + libstdc++ for both architectures; newer host libraries
# must never be linked into a V20 desktop build. This image is a builder only.
FROM debian:buster-slim@sha256:bb3dc79fddbca7e8903248ab916bb775c96ec61014b3d02b4f06043b604726dc
# The pinned slim image includes security updates. Keep matching headers and
# development libraries available from the same signed security archive.
# bindgen requires Clang >= 9; Buster's unversioned clang points to 7.
RUN echo 'deb [check-valid-until=no] http://archive.debian.org/debian buster main' > /etc/apt/sources.list \
    && echo 'deb [check-valid-until=no] http://archive.debian.org/debian-security buster/updates main' >> /etc/apt/sources.list \
    && apt-get update \
    && DEBIAN_FRONTEND=noninteractive apt-get install -y --no-install-recommends \
        build-essential ca-certificates clang-11 libclang-11-dev desktop-file-utils dpkg-dev \
        file python3 pkg-config ninja-build xz-utils libdbus-1-dev libexpat1-dev \
        libgl1-mesa-dev libglu1-mesa-dev libgtk-3-dev libjpeg-dev libpcre2-dev libpng-dev \
        librsvg2-dev libssl-dev libtiff-dev libwayland-dev libwebkit2gtk-4.0-dev \
        libx11-dev libxkbcommon-dev libxtst-dev zlib1g-dev libsecret-tools xdg-utils lsof procps \
    && apt-get clean
ENV LC_ALL=C.UTF-8 \
    CARGO_HOME=/cargo \
    CARGO_TARGET_DIR=/build \
    PATH=/rust/bin:/tools/cmake/bin:/tools/protoc/bin:/usr/lib/llvm-11/bin:/usr/local/bin:/usr/bin:/bin \
    LIBCLANG_PATH=/usr/lib/llvm-11/lib \
    PROTOC=/tools/protoc/bin/protoc \
    PROTOC_INCLUDE=/tools/protoc/include \
    WXWIDGETS_DIR=/tools/wxWidgets \
    CMAKE_BUILD_PARALLEL_LEVEL=2 \
    CARGO_BUILD_JOBS=2
WORKDIR /src
