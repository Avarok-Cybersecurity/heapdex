# 04 Proof plan

| Layer | What | Where |
|---|---|---|
| Unit | each heap discipline against its order and the position index after random pushes, changes, removals and rebuilds (proptest); the hash table against a plain list after every step of random operations with crowded hashes, its counters at their limit, and weak hashers (proptest); the store across growth, removal and shrinking | `src/heap/tests.rs`, `src/index/tests.rs`, `src/store/tests.rs` |
| Contract | named tests for the spec's edge cases that are contract (not `[tie]`): construction rules, lookups, `push*` rules, `append`, `retain`, `extract_if`, traits, serde | `tests/spec_*.rs` |
| Differential | random operation sequences (proptest, 512 cases per queue in CI) run against `priority-queue` 2.7.0 as a black-box oracle (dev-dependency). Priorities are unique, so no result depends on tie order; every return value, every `peek`, the full iteration order and every lookup must agree after each step, and serde output, `into_vec` and the sorted outputs at the end | `tests/differential_pq.rs`, `tests/differential_dpq.rs` |
| Upstream suite | the target's `tests/priority_queue.rs` and `tests/double_priority_queue.rs` at commit `0c76fb8f`, fetched at CI time into a shim package whose library is named `priority_queue` and re-exports heapdex; run with the feature sets `""`, `std`, `serde`, `std,serde`, debug and release. Never committed, never read by implementers: only pass/fail and assertion messages | `.github/workflows/upstream-suite.yml`, `compat/run-upstream-suite.sh` |
| Panic safety | `Ord`, `Hash`, `Eq` and closures that panic at the k-th call, caught with `catch_unwind`; afterwards every item must still be found, the heap invariants must hold after the next operation, and the queue must pop every element in order | `tests/panic_safety.rs` |
| no_std | `cargo build --no-default-features` (with and without `serde`) for `thumbv7em-none-eabi` and `wasm32-unknown-unknown` | CI |
| MSRV | `cargo +1.65 check` with every feature and with none | CI |
| Miri | the unit, contract and panic-safety tests | CI |
| Fuzz | `queue` and `double_queue`: any sequence of calls, with a hasher that crowds or spreads the items, against a plain map, which is compared after every call; `saved`: any JSON read as a queue (feature `serde`) is refused exactly when it is no list of pairs, keeps the last priority of a repeated item and reads back equal. Two minutes each on every pull request and push, half an hour each every week. Not covered: panics in the caller's code and leaked iterators, which `tests/panic_safety.rs` and Miri cover | `fuzz/`, `.github/workflows/fuzz.yml` |

Every new check was shown to fail once (the code broken, the check run, the code restored):

| Control | Check that went red |
|---|---|
| `Max4::fix` never sifts (`if false`) | `max4_keeps_order_and_positions` |
| min-max `trickle_down` without the grandchild/parent swap | `minmax_keeps_order_and_positions` |
| min-max fast path ignores the right grandchild pair | `minmax_keeps_order_and_positions` |
| `refix` without marking the heap unordered first | `panic_safety` |
| `max_index` without the `Some(2)` branch | `differential_dpq` |
| `append` base rule `>` → `>=` | `differential_pq` |
| `push_increase` comparison reversed | `differential_pq` and the upstream suite (`doublepq_tests::push_increase`) |
| a full group does not count what passes it | `every_slot_is_found_after_any_operations` |
| removal does not count down the groups an entry had passed | `every_slot_is_found_after_any_operations` (the counters at the end) |
| a resize does not record the new buckets | `every_slot_is_found_after_any_operations` |
| a counter at its limit is counted down | `a_counter_at_its_limit_loses_no_entry` |
| `spread` returns the hash as it came | `weak_hashers_do_not_pile_up` |
