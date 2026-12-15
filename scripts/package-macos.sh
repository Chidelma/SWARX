#!/usr/bin/env bash
set -euo pipefail
source "$(dirname "$0")/lib/steps.sh"

main() {
  cd "$(repository_root)"
  local version derived app archive
  version="$(workspace_version)"
  derived="${STATS_DERIVED_DATA:?set STATS_DERIVED_DATA}"
  app="${derived}/Build/Products/Release/Stats.app"
  archive="dist/Stats-${version}-macos-arm64.zip"
  mkdir -p dist
  rm -f "${archive}"
  run_step bridge env STATS_RUST_PROFILE=release scripts/macos-bridge.sh
  run_step project xcodegen generate --spec apps/macos/project.yml
  run_step release-build xcodebuild -project apps/macos/Stats.xcodeproj -scheme Stats -configuration Release \
    -destination 'platform=macOS,arch=arm64' -derivedDataPath "${derived}" build
  run_step verify codesign --verify --deep --strict --verbose=2 "${app}"
  run_step archive ditto -c -k --keepParent "${app}" "${archive}"
  ls -l "${archive}"
}

main "$@"
