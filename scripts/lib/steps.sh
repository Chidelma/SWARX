run_step() {
  local name="$1"
  shift
  local status=0
  echo "=== ${name} $(date '+%F %T')"
  "$@" || status=$?
  echo "=== ${name} rc=${status}"
  return "${status}"
}

workspace_version() {
  sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n 1
}

repository_root() {
  cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd
}

release_version() {
  echo "${SWARX_VERSION:-$(workspace_version)}"
}

numeric_version() {
  local -a parts
  IFS=. read -r -a parts <<< "${1%%-*}"
  if [ "${#parts[@]}" -eq 4 ]; then
    echo "$((10#${parts[0]})).$((10#${parts[1]})).$((10#${parts[2]} * 100 + 10#${parts[3]}))"
    return
  fi
  echo "${1%%-*}" | sed -E 's/(^|\.)0+([0-9])/\1\2/g'
}
