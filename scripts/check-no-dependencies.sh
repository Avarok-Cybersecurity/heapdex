#!/usr/bin/env bash
# heapdex brings no other package: none is built (run-time and build-time, default features, every
# target), and the lock file of a project that uses it lists heapdex alone. The second is stricter:
# Cargo also locks an optional package that an enabled feature names, as `serde?/std` does.
set -euo pipefail
root=$(cd "$(dirname "$0")/.." && pwd)
tree=$(cargo tree --manifest-path "$root/Cargo.toml" --locked --edges normal,build --target all --prefix none)
[ "$(wc -l <<<"$tree" | tr -d '[:space:]')" -eq 1 ] || { echo "::error::heapdex has dependencies:"; echo "$tree"; exit 1; }

user=$(mktemp -d)
trap 'rm -rf "$user"' EXIT
mkdir "$user/src"
touch "$user/src/lib.rs"
cat > "$user/Cargo.toml" <<TOML
[package]
name = "user"
version = "0.0.0"
edition = "2021"

[dependencies]
heapdex = { path = "$root" }

[workspace]
TOML
cargo generate-lockfile --manifest-path "$user/Cargo.toml"
locked=$(sed -n 's/^name = "\(.*\)"/\1/p' "$user/Cargo.lock" | sort | tr '\n' ' ')
[ "$locked" = "heapdex user " ] || { echo "::error::the lock file of a project with only heapdex lists: $locked"; exit 1; }
echo "dependencies: none built, none in a user's lock file"
