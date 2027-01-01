#!/usr/bin/env bash
# Runs priority-queue 2.7.0's own integration tests, unmodified, against heapdex.
#
# The two test files are fetched at a pinned commit into a scratch package whose library is
# named `priority_queue` and only re-exports heapdex. They are never committed to this
# repository and are not meant to be read: only the pass/fail output matters.
#
# The tests import the lookup trait from the crate `equivalent`. They run twice: with the real
# crate and heapdex's feature `equivalent`, and without the feature, where a one-line package of
# that name re-exports heapdex's own trait.
#
# Usage: compat/run-upstream-suite.sh <work-dir> [--release]
set -euo pipefail

COMMIT=0c76fb8fe75e4457f16f8e6c8e86508d1a89ba1d
BASE="https://raw.githubusercontent.com/garro95/priority-queue/${COMMIT}/tests"
FILES=(priority_queue.rs double_priority_queue.rs)
FEATURE_SETS=("" "std" "serde" "std,serde")
TRAITS=(crate own)

work=${1:?usage: run-upstream-suite.sh <work-dir> [--release]}
profile=${2:-}
root=$(cd "$(dirname "$0")/.." && pwd)

mkdir -p "$work/shim/src" "$work/shim/tests"
mkdir -p "$work/equivalent/src"
cat > "$work/equivalent/Cargo.toml" <<TOML
[package]
name = "equivalent"
version = "1.0.0"
edition = "2021"
publish = false

[dependencies]
heapdex = { path = "${root}", default-features = false }

[workspace]
TOML
printf '%s\n' '#![no_std]' 'pub use heapdex::Equivalent;' > "$work/equivalent/src/lib.rs"

manifest() { # <lines for heapdex's features> <the dependency called equivalent>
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
heapdex = { path = "${root}", default-features = false, features = [$1] }

[dev-dependencies]
equivalent = $2
serde = { version = "1", features = ["derive"] }
serde_json = "1"
serde_test = "1"
uuid = { version = "1", features = ["v4", "serde"] }
twox-hash = { version = "1.5", default-features = false }

[workspace]
TOML
}
printf '%s\n' '#![no_std]' 'pub use heapdex::*;' > "$work/shim/src/lib.rs"

for file in "${FILES[@]}"; do
  curl -fsSL --retry 3 -A heapdex-ci -o "$work/shim/tests/$file" "$BASE/$file"
done

cd "$work/shim"
status=0
for trait in "${TRAITS[@]}"; do
  case "$trait" in
    crate) manifest '"equivalent"' '"1"' ;;
    own) manifest '' '{ path = "../equivalent" }' ;;
  esac
  for features in "${FEATURE_SETS[@]}"; do
    echo "::group::trait ${trait}, features [${features}] ${profile}"
    if cargo test --no-default-features --features "$features" $profile 2>&1 | grep -E '^(test |test result|error|failures:|---- )'; then :; fi
    if ! cargo test -q --no-default-features --features "$features" $profile >/dev/null 2>&1; then
      echo "FAILED: trait ${trait}, features [${features}] ${profile}"
      status=1
    fi
    echo "::endgroup::"
  done
done
exit $status
