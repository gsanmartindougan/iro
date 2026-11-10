#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$(dirname "$(realpath "$0")")")"
APP_VERSION="$(awk -F '"' '/^version = / { print $2; exit }' Cargo.toml)"
test -n "$APP_VERSION"

docker build -t iro-builder:bionic -f packaging/Dockerfile .
docker run --rm -v iro-cargo-registry:/root/.cargo/registry -v "$PWD:/src" -w /src iro-builder:bionic \
  bash -lc 'CARGO_TARGET_DIR=target/bionic cargo build --locked --release'

rm -rf AppDir
install -Dm755 target/bionic/release/iro AppDir/usr/bin/iro
install -Dm755 packaging/AppRun AppDir/AppRun
install -Dm644 packaging/org.iro.palette.desktop AppDir/org.iro.palette.desktop
install -Dm644 packaging/org.iro.palette.desktop AppDir/usr/share/applications/org.iro.palette.desktop
install -Dm644 packaging/iro.png AppDir/iro.png
install -Dm644 packaging/iro.png AppDir/usr/share/icons/hicolor/256x256/apps/iro.png
install -Dm644 packaging/iro.svg AppDir/iro.svg
install -Dm644 packaging/iro.svg AppDir/usr/share/icons/hicolor/scalable/apps/iro.svg
ln -s iro.png AppDir/.DirIcon
rm -f "IRO-${APP_VERSION}-x86_64.AppImage"

docker run --rm --user "$(id -u):$(id -g)" -e HOME=/tmp -e ARCH=x86_64 -v "$PWD:/src" -w /src iro-builder:bionic \
  appimagetool --no-appstream /src/AppDir "/src/IRO-${APP_VERSION}-x86_64.AppImage"
