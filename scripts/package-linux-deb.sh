#!/usr/bin/env bash
# Container entry point; no network, desktop session or host credential store.
set -euo pipefail
umask 022
arch=${1:?expected native DEB architecture}
case "$arch:$(dpkg --print-architecture)" in
    amd64:amd64|arm64:arm64) ;;
    *) echo "Wrong DEB builder for $arch" >&2; exit 1 ;;
esac
version=$(cargo metadata --locked --offline --no-deps --format-version 1 |
    python3 -c 'import json,sys; print(next(p["version"] for p in json.load(sys.stdin)["packages"] if p["name"] == "tiancaispacehub"))')
[[ $version =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]]
pkg=tiancaispacehub
app=TianCaiSpaceHub
work=$(mktemp -d /build/deb.XXXXXXXX)

# Avoid a direct libjpeg.so.62 dependency: Kylin and UOS use different SONAMEs.
mkdir "$work/lib"
ln -s "$(gcc -print-file-name=libjpeg.a)" "$work/lib/libjpeg.a"
test -s "$work/lib/libjpeg.a"
# Static wxGTK archives do not propagate their private libraries to rustc.
export RUSTFLAGS="-L native=$work/lib -C link-arg=-lpcre2-32 -C link-arg=-lz -C link-arg=-lGL"

args=(--offline --locked --release --features desktop-runtime-only --bin "$app")
tests=(
    linux_desktop::tests::
    nvwa::secrets::linux::tests::
    linux_codex_provider_round_trip
    linux_desktop_destinations
    remote_models_tests::
    workbuddy_config::tests::context_window_round_trips_and_preserves_other_model_settings
    gui::request_browser::tests::
)
cargo test "${args[@]}" -- "${tests[@]}" --test-threads=1 --format pretty | tee "$work/tests.log"
for name in "${tests[@]}"; do
    grep -Eq "^test .*${name}.* \.\.\. ok$" "$work/tests.log"
done
cargo build "${args[@]}"

root=$work/root
doc=$root/usr/share/doc/$pkg
icon=$root/usr/share/icons/hicolor/256x256/apps/$pkg.png
mkdir -p "$root/DEBIAN" "$work/debian" "$doc"
strip -o "$work/$app" "$CARGO_TARGET_DIR/release/$app"
install -Dm755 "$work/$app" "$root/usr/bin/$app"
install -Dm644 packaging/linux/TianCaiSpaceHub-deb.desktop "$root/usr/share/applications/$pkg.desktop"
install -Dm644 packaging/icons/dolphin-rounded-256.png "$icon"
install -m644 LICENSE "$doc/copyright"
install -m644 README.md THIRD_PARTY_NOTICES.md "$doc/"
install -m644 /usr/share/doc/libjpeg62-turbo/copyright "$doc/libjpeg-turbo.copyright"
cat > "$work/debian/control" <<EOF
Source: $pkg
Section: utils
Priority: optional
Maintainer: TianCaiSpaceHub contributors <noreply@github.com>

Package: $pkg
Architecture: any
Description: TianCaiSpaceHub desktop
EOF
shlibs=$(cd "$work" && dpkg-shlibdeps -O -e"root/usr/bin/$app")
[[ $shlibs == shlibs:Depends=?* ]]
depends="${shlibs#shlibs:Depends=}, libsecret-tools, xdg-utils, lsof, procps"

for system in Kylin-V10 UOS-V20; do
    file="$app-$version-$system-$arch.deb"
    test ! -e "/out/$file"
    cat > "$root/DEBIAN/control" <<EOF
Package: $pkg
Version: $version
Section: utils
Priority: optional
Architecture: $arch
Maintainer: TianCaiSpaceHub contributors <noreply@github.com>
Installed-Size: $(du -sk "$root/usr" | cut -f1)
Depends: $depends
X-TianCai-Target: $system
Description: TianCaiSpaceHub for $system desktop ($arch)
 AI Gateway, request logs and desktop client configuration.
EOF
    sed -e "s/@SYSTEM@/$system/g" -e "s/@ARCH@/$arch/g" packaging/linux/preinst.in > "$root/DEBIAN/preinst"
    chmod 755 "$root/DEBIAN/preinst"
    dpkg-deb --build --root-owner-group -Zxz "$root" "/out/$file"
    python3 scripts/verify-linux-deb.py "/out/$file" "$work/$app" "$version" "$system" "$arch"
    (cd /out && sha256sum "$file" > "$file.sha256")
done
