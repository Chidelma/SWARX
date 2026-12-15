#!/usr/bin/env bash
set -euo pipefail
source "$(dirname "$0")/lib/steps.sh"

rust_profile() {
  echo "${STATS_RUST_PROFILE:-debug}"
}

build_library() {
  if [[ "$(rust_profile)" == release ]]; then
    cargo build -p stats-ffi --locked --release
    return
  fi
  cargo build -p stats-ffi --locked
}

generate_bindings() {
  local library="$1"
  local output="$2"
  rm -rf "${output}"
  mkdir -p "${output}/bindings" "${output}/lib"
  cargo run -p uniffi-bindgen --locked -- generate --library "${library}/libstats_ffi.dylib" \
    --language swift --out-dir "${output}/bindings"
  mv "${output}/bindings/stats_ffiFFI.modulemap" "${output}/bindings/module.modulemap"
  cp "${library}/libstats_ffi.a" "${output}/lib/"
}

main() {
  local root
  root="$(repository_root)"
  cd "${root}"
  build_library
  generate_bindings "${CARGO_TARGET_DIR:-${root}/target}/$(rust_profile)" "${root}/apps/macos/Generated"
}

main "$@"
