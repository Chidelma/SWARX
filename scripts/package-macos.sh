#!/usr/bin/env bash
set -euo pipefail
source "$(dirname "$0")/lib/steps.sh"

LAUNCH_WAIT_SECONDS=3

launch_check() {
  local app=$1 pid
  "${app}/Contents/MacOS/Stats" &
  pid=$!
  sleep "${LAUNCH_WAIT_SECONDS}"
  if ! kill -0 "${pid}" 2>/dev/null; then
    echo "Stats.app stopped right after it started"
    return 1
  fi
  kill "${pid}"
}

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
    -destination 'platform=macOS,arch=arm64' -derivedDataPath "${derived}" ENABLE_HARDENED_RUNTIME=NO build
  run_step verify codesign --verify --deep --strict --verbose=2 "${app}"
  run_step launch launch_check "${app}"
  run_step archive ditto -c -k --keepParent "${app}" "${archive}"
  ls -l "${archive}"
}

main "$@"
