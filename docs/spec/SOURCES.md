# Sources and lab log

Spec written 2026-12-23 by the spec author (dirty side). Target: `priority-queue` 2.7.0.

## What was read

| Source | URL / location | Used for |
|---|---|---|
| Sparse index, priority-queue | https://index.crates.io/pr/io/priority-queue | versions, deps, features, rust_version, checksum, pubtime |
| Sparse index, keyed_priority_queue | https://index.crates.io/ke/ye/keyed_priority_queue | latest version, deps |
| crates.io API | https://crates.io/api/v1/crates/priority-queue (licence + rust_version for 2.7.0, download counts) | licence field `LGPL-3.0-or-later OR MPL-2.0` |
| crates.io API | https://crates.io/api/v1/crates/keyed_priority_queue and `/crates/keyed_priority_queue/0.4.2` | licence field `MIT` |
| crates.io API (failed, HTTP 429) | https://crates.io/api/v1/crates/priority-queue/2.7.0 and `/dependencies` | — (retried via the URLs above) |
| README at tag | https://raw.githubusercontent.com/garro95/priority-queue/2.7.0/README.md | usage, speeding-up note, published benchmarks, "Changes" list (the repo has no CHANGELOG.md; that URL returned 404) |
| Manifest at tag | https://raw.githubusercontent.com/garro95/priority-queue/2.7.0/Cargo.toml | features, deps, docs.rs metadata, workspace member |
| CI workflows at tag | `…/2.7.0/.github/workflows/test.yml`, `build.yml`, `static-checks.yml` | how the suite runs |
| no_std check manifest | `…/2.7.0/test-nostd/Cargo.toml` | test-nostd dependencies |
| Test files (import lines only) | `…/2.7.0/tests/priority_queue.rs`, `…/2.7.0/tests/double_priority_queue.rs` | downloaded to an `upstream-tests/` folder in a separate spec workspace; only `grep` of `use`/`mod`/`cfg` lines, line counts and `#[test]` counts were looked at |
| Repository tree / tags | `gh api repos/garro95/priority-queue/tags`, `gh api 'repos/garro95/priority-queue/git/trees/2.7.0?recursive=1'` | tag → commit, file names |
| GitHub issues | `gh issue list -R garro95/priority-queue --state all`; `gh issue view` 29, 61, 80, 81, 83, 86 | tie-order statement, known defects |
| keyed_priority_queue repo listing | `gh api repos/AngelicosPhosphoros/keyed_priority_queue/contents` (names only) | licence file name `LICENSE.md` |
| keyed_priority_queue packaged manifest | `license`/`repository`/`rust-version` lines of `Cargo.toml` inside the cached `.crate` (grep only) | licence cross-check |
| Rendered API docs | generated locally with `cargo doc -p priority-queue --no-deps` (features `std` + `serde`, the same set docs.rs uses), item pages under `target/doc/priority_queue/` converted to text with `html2txt.py`, which drops `[src]` links; the `target/doc/src/` tree was never opened. Equivalent public page: https://docs.rs/priority-queue/2.7.0/priority_queue/ | every signature, impl header, bound, doc claim |
| Rendered API docs, keyed_priority_queue | `cargo doc -p keyed_priority_queue --no-deps`, item pages only. Public page: https://docs.rs/keyed_priority_queue/0.4.2/ | comparator API |

Not read: any file under `src/` on GitHub, docs.rs source view, `~/.cargo/registry/src/`
(cargo unpacked the crate there to build it; never opened), `benches/priority_queue.rs`,
`test-nostd/src/lib.rs`, test bodies. Note: panic messages printed by the Rust runtime while
probing contained file:line locations inside the target's sources; those locations are not
used in this spec.

## Versions

priority-queue 2.7.0 (tag commit 0c76fb8fe75e4457f16f8e6c8e86508d1a89ba1d, index checksum
93980406f12d9f8140ed5abe7155acb10bb1e69ea55c88960b9c2f117445ef96); resolved alongside
indexmap 2.15.0, equivalent 1.0.3, serde 1.0.230 (serde_core), hashbrown 0.17.2 (via
indexmap). keyed_priority_queue 0.4.2. Lab-only: serde_json 1, serde_test 1, rand 0.8,
twox-hash 1.5. Toolchain rustc 1.100.1 (LLVM 23.1.5), aarch64-apple-darwin, macOS 27.2,
Apple M3 Max, 64 GB.

## Lab

A separate spec workspace (scratch cargo project `speclab`, edition 2024), all my
own code:

| File | Purpose |
|---|---|
| `Cargo.toml` | `priority-queue = { version = "=2.7.0", features = ["serde"] }`, `keyed_priority_queue = "=0.4.2"`, serde, serde_json, serde_test, indexmap, rand, twox-hash |
| `src/bin/edge.rs` | probes P01–P99 (push family, changes, empties, ties, orders, iterators, retain/extract/pop_if, extend/from/append, equality, Debug, serde, capacity, drain, DPQ) |
| `src/bin/itermut.rs` | DPQ `IterMut` len / next_back / rev, debug and release |
| `src/bin/lens.rs` | `len` and `size_hint` of every iterator |
| `src/bin/tokens.rs` | serde_test token streams |
| `src/bin/serr.rs` | deserialization error texts |
| `src/bin/stdprobe.rs` | `TryReserveError` from std, `source()`, custom `Equivalent` probe |
| `src/bin/dbg.rs` | Debug samples, retain visit order, cross-hasher equality |
| `src/bin/fromvec.rs`, `src/bin/payload.rs`, `src/bin/extra.rs` | duplicate handling in From/collect/extend, misc |
| `src/bin/append_order.rs`, `retain_order.rs`, `removal_order.rs` | iteration order after append / retain / retain_mut / extract_if (`removal-order.md`) |
| `src/bin/probe_perf.rs` | timing probe |
| `nostd-probe/` | `default-features = false` compile probes |
| `bench-probe/` | docs rendered with `benchmarks` feature, diffed |
| `html2txt.py` | rustdoc HTML → text, skipping source links |
| `notes/` | text renderings of doc pages, probe outputs, timing CSVs |

Commands run (all with `CARGO_BUILD_JOBS=4`):

    uptime; rustc --version; sysctl -n machdep.cpu.brand_string hw.ncpu hw.memsize
    cargo init --name speclab; cargo build
    cargo doc -p priority-queue --no-deps
    cargo doc -p keyed_priority_queue --no-deps
    (bench-probe) CARGO_TARGET_DIR=../target-bench cargo doc -p priority-queue --no-deps  # + diff
    cargo run --bin edge | lens | tokens | serr | stdprobe | dbg | fromvec | payload | extra
    cargo run --bin itermut -- {len,back,rev,fwd,count}; cargo run --release --bin itermut -- …
    (nostd-probe) CARGO_TARGET_DIR=../target-nostd cargo check   # once per probe snippet
    cargo run --bin append_order; cargo run --bin retain_order; cargo run --bin removal_order
    cargo build --release --bin probe_perf; ./target/release/probe_perf   # twice
    curl -s https://index.crates.io/…; curl -s -A "speclab-client (generic)" https://crates.io/api/v1/…
    curl -s https://raw.githubusercontent.com/garro95/priority-queue/2.7.0/{README.md,Cargo.toml,…}
    gh api …/tags; gh api …/git/trees/2.7.0?recursive=1; gh issue list/view …
    grep -nE '^\s*(pub )?(use |extern crate|#!?\[cfg|mod )|#\[cfg' tests/*.rs   # imports only

No git commands were run in the implementation repository; only `docs/spec/` was written there.
