#!/usr/bin/env bash
# Runs priority-queue 2.7.0's own integration tests, unmodified, against heapdex.
#
# The two test files are fetched at a pinned commit into a scratch package whose library is
# named `priority_queue` and only re-exports heapdex. They are never committed to this
# repository and are not meant to be read: only the pass/fail output matters.
#
# Usage: compat/run-upstream-suite.sh <work-dir> [--release]
set -euo pipefail

COMMIT=0c76fb8fe75e4457f16f8e6c8e86508d1a89ba1d
BASE="https://raw.githubusercontent.com/garro95/priority-queue/${COMMIT}/tests"
FILES=(priority_queue.rs double_priority_queue.rs)
FEATURE_SETS=("" "std" "serde" "std,serde")

work=${1:?usage: run-upstream-suite.sh <work-dir> [--release]}
profile=${2:-}
root=$(cd "$(dirname "$0")/.." && pwd)

mkdir -p "$work/shim/src" "$work/shim/tests"
cat > "$work/shim/Cargo.toml" <<TOML
[package]
name = "priority-queue-shim"
version = "0.0.0"
edition = "2021"
publish = false

[lib]
name = "priority_queue"

[features]
default = ["std"]
std = ["heapdex/std"]
serde = ["heapdex/serde"]

[dependencies]
heapdex = { path = "${root}", default-features = false }

[dev-dependencies]
equivalent = "1"
serde = { version = "1", features = ["derive"] }
serde_json = "1"
serde_test = "1"
uuid = { version = "1", features = ["v4", "serde"] }
twox-hash = { version = "1.5", default-features = false }

[workspace]
TOML
printf '%s\n' '#![no_std]' 'pub use heapdex::*;' > "$work/shim/src/lib.rs"

for file in "${FILES[@]}"; do
  curl -fsSL --retry 3 -A heapdex-ci -o "$work/shim/tests/$file" "$BASE/$file"
done

cd "$work/shim"
status=0
for features in "${FEATURE_SETS[@]}"; do
  echo "::group::features [${features}] ${profile}"
  if cargo test --no-default-features --features "$features" $profile 2>&1 | grep -E '^(test |test result|error|failures:|---- )'; then :; fi
  if ! cargo test -q --no-default-features --features "$features" $profile >/dev/null 2>&1; then
    echo "FAILED: features [${features}] ${profile}"
    status=1
  fi
  echo "::endgroup::"
done
exit $status
