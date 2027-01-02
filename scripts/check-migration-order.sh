#!/usr/bin/env bash
# The version of a database is a position, thus a new migration must sort after all those of the base.
set -euo pipefail
export LC_ALL=C

base="${1:-origin/main}"
git rev-parse --quiet --verify "$base^{commit}" >/dev/null || {
  echo "Unknown base: $base" >&2
  exit 2
}
cd "$(git rev-parse --show-toplevel)"

status=0
for dir in src-tauri/migrations src-tauri/migrations-app; do
  old=$(git ls-tree -d --name-only "$base" "$dir/" | sort)
  latest=$(tail -n 1 <<<"$old")
  for path in "$dir"/*/; do
    path="${path%/}"
    if ! grep -qxF "$path" <<<"$old" && [[ -n $latest && ! $path > $latest ]]; then
      echo "$path must sort after $latest of $base" >&2
      status=1
    fi
  done
done
exit "$status"
