#!/usr/bin/env bash
set -euo pipefail
source "$(dirname "$0")/lib/steps.sh"

stage_files() {
  local root="$1"
  local target="$2"
  install -Dm755 "${target}/release/swarx" "${root}/usr/bin/swarx"
  install -Dm644 packaging/linux/com.chidelma.Swarx.desktop \
    "${root}/usr/share/applications/com.chidelma.Swarx.desktop"
  install -Dm644 packaging/linux/com.chidelma.Swarx.svg \
    "${root}/usr/share/icons/hicolor/scalable/apps/com.chidelma.Swarx.svg"
}

write_control() {
  local root="$1"
  local version="$2"
  local architecture="$3"
  mkdir -p "${root}/DEBIAN"
  sed -e "s/@VERSION@/${version}/" -e "s/@ARCHITECTURE@/${architecture}/" packaging/linux/control \
    > "${root}/DEBIAN/control"
}

main() {
  cd "$(repository_root)"
  local version architecture target root package
  version="$(workspace_version)"
  architecture="$(dpkg --print-architecture)"
  target="${CARGO_TARGET_DIR:-target}"
  root="dist/linux/swarx_${version}_${architecture}"
  package="dist/swarx_${version}_${architecture}.deb"
  rm -rf "${root}" "${package}"
  run_step release-build cargo build --release --locked -p swarx-gtk --bin swarx
  run_step stage stage_files "${root}" "${target}"
  run_step control write_control "${root}" "${version}" "${architecture}"
  run_step deb dpkg-deb --build --root-owner-group "${root}" "${package}"
  run_step check dpkg-deb --info "${package}"
  dpkg-deb --contents "${package}"
}

main "$@"
