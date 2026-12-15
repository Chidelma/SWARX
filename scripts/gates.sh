#!/usr/bin/env bash
set -euo pipefail

run_step() {
  local name="$1"
  shift
  local status=0
  echo "=== ${name} $(date '+%F %T')"
  "$@" || status=$?
  echo "=== ${name} rc=${status}"
  return "${status}"
}

main() {
  run_step fmt cargo fmt --all --check
  run_step clippy cargo clippy --workspace --all-targets --locked -- -D warnings
  run_step test cargo nextest run --workspace --locked --no-fail-fast
  run_step doc env RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked
}

main "$@"
