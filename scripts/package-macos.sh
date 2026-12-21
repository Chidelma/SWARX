#!/usr/bin/env bash
set -euo pipefail
source "$(dirname "$0")/lib/steps.sh"

LAUNCH_WAIT_SECONDS=3
PACKAGE_IDENTIFIER=com.chidelma.Swarx

launch_check() {
  local app=$1 pid
  "${app}/Contents/MacOS/Swarx" &
  pid=$!
  sleep "${LAUNCH_WAIT_SECONDS}"
  if ! kill -0 "${pid}" 2>/dev/null; then
    echo "Swarx.app stopped right after it started"
    return 1
  fi
  kill "${pid}"
}

check_architectures() {
  local binary=$1
  lipo -verify_arch arm64 x86_64 "${binary}"
  lipo -archs "${binary}"
}

stage_app() {
  local app=$1 work=$2
  rm -rf "${work}"
  mkdir -p "${work}/root"
  ditto "${app}" "${work}/root/Swarx.app"
  pkgbuild --analyze --root "${work}/root" "${work}/components.plist"
  plutil -replace 0.BundleIsRelocatable -bool NO "${work}/components.plist"
  plutil -replace 0.BundleIsVersionChecked -bool NO "${work}/components.plist"
}

build_component() {
  local work=$1 version=$2
  pkgbuild --root "${work}/root" --component-plist "${work}/components.plist" \
    --identifier "${PACKAGE_IDENTIFIER}" --version "${version}" --install-location /Applications \
    "${work}/Swarx-component.pkg"
}

build_product() {
  local work=$1 version=$2 package=$3
  sed "s/@VERSION@/${version}/" packaging/macos/distribution.xml > "${work}/distribution.xml"
  productbuild --distribution "${work}/distribution.xml" --package-path "${work}" "${package}"
}

check_package() {
  local package=$1
  pkgutil --payload-files "${package}" | grep -x './Swarx.app/Contents/MacOS/Swarx'
}

main() {
  cd "$(repository_root)"
  local version marketing derived app work package
  version="$(release_version)"
  marketing="$(numeric_version "${version}")"
  derived="${SWARX_DERIVED_DATA:?set SWARX_DERIVED_DATA}"
  app="${derived}/Build/Products/Release/Swarx.app"
  work="dist/macos"
  package="dist/Swarx-v${version}-macos-universal.pkg"
  mkdir -p dist
  rm -f "${package}"
  run_step bridge env SWARX_RUST_PROFILE=release SWARX_UNIVERSAL=1 scripts/macos-bridge.sh
  run_step project xcodegen generate --spec apps/macos/project.yml
  run_step release-build xcodebuild -project apps/macos/Swarx.xcodeproj -scheme Swarx -configuration Release \
    -destination 'generic/platform=macOS' -derivedDataPath "${derived}" ARCHS='arm64 x86_64' ONLY_ACTIVE_ARCH=NO \
    MARKETING_VERSION="${marketing}" CURRENT_PROJECT_VERSION="${SWARX_BUILD_NUMBER:-1}" \
    ENABLE_HARDENED_RUNTIME=NO build
  run_step architectures check_architectures "${app}/Contents/MacOS/Swarx"
  run_step verify codesign --verify --deep --strict --verbose=2 "${app}"
  run_step launch launch_check "${app}"
  run_step stage stage_app "${app}" "${work}"
  run_step component build_component "${work}" "${version}"
  run_step product build_product "${work}" "${version}" "${package}"
  run_step check check_package "${package}"
  ls -l "${package}"
}

main "$@"
