#!/usr/bin/env bash
# heapdex brings no other package: run-time and build-time, default features, every target.
set -euo pipefail
tree=$(cargo tree --locked --edges normal,build --target all --prefix none)
[ "$(wc -l <<<"$tree" | tr -d '[:space:]')" -eq 1 ] || { echo "::error::heapdex has dependencies:"; echo "$tree"; exit 1; }
echo "dependencies: none"
