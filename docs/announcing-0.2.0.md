# Announcing heapdex 0.2.0: an indexed priority queue for Rust that brings no other package

heapdex 0.2.0, a drop-in replacement for the priority-queue crate 2.7, brings 0 other packages; priority-queue 2.7.0 brings 3 and heapdex 0.1.1 brought 4 (64-bit Linux, default features, counted on 31 December 2026).

By [Thomas Braun](https://thomaspbraun.com), founder of Avarok Cybersecurity and creator of the Citadel Protocol. Published 2027-01-01.

[priority-queue](https://crates.io/crates/priority-queue) is the indexed queue most Rust projects use: mature, well tested,
with a clear interface, and its packages (`indexmap`, `hashbrown`, `equivalent`) are among the best kept in the ecosystem. If
your project has them already, and it often does, one fewer user of them changes nothing for you. heapdex keeps that interface
and passes those tests, and is faster where the heap is the work. For projects that count what they bring in, or build for
small targets, this release removes the rest.

## What do I have to do?

```toml
[dependencies]
priority-queue = { package = "heapdex", version = "=0.2.1" }
```

`use priority_queue::PriorityQueue;` keeps working. (The line names 0.2.1: with 0.2.0, `Cargo.lock` also listed serde and six
packages it needs, though none was built.)

- **If your code implements or names `equivalent::Equivalent`:** add the feature `equivalent`, which makes heapdex use the trait
  of that crate. Lookups by a borrowed form, such as `"text"` for a `String`, work without it.
- **If you convert an `indexmap::TryReserveError` into heapdex's error:** wrap it in an error type of your own. That conversion
  is gone.
- **Otherwise: nothing.**

## What replaced the packages?

A hash table of about 200 lines, written for this purpose. It compares seven one-byte tags at once with integer arithmetic,
counts the entries that passed a full group instead of leaving markers behind, and has no `unsafe` code, as the rest of
heapdex. hashbrown's table has `unsafe` code for good reasons, is used by the standard library itself, and has seen far more
use than ours. Ours is checked against a model with random operations, under Miri, and by the 99 tests of priority-queue.
[Architecture](design/02-architecture.md) describes it.

The exact version above means that no later version reaches you before you choose it. The features `equivalent` and `serde` are
off by default and bring those packages; they accept any 1.x version, so that you share the copy your project has. How the
numbers were counted is in [Dependencies](DEPENDENCIES.md).

## Is it as fast as 0.1.1?

On average, yes; not everywhere. Measured in turn in one process at 19 sizes from 1,000 to 1,000,000 elements, in two runs on
GitHub's runners, 0.2.0 was 1.10 and 1.16× as fast as 0.1.1 on x86-64, 1.07× on arm64 and 1.15× on an Apple M1 (geometric
means of 228 combinations of queue, operation and size).

It is slower in a few, down to 0.83×. Two were slower in both runs: changing a priority in a queue of 1,000 elements on x86-64
(0.84 and 0.88×), and pushing and popping in turn with 58,000 to 70,000 elements on arm64 (0.88–0.93×). In one of the runs the
same mix was at 0.87–0.91× on arm64 from 500,000 elements up. If your program spends its time there, measure before you
update. Memory per element is 13 to 15% lower.
[Speed](design/03-speed.md#our-own-hash-table-against-hashbrown) has the table and what was tried.

## And against priority-queue?

For large queues it is faster, for small ones about level. On a GitHub runner with an AMD EPYC 9V45, against priority-queue 2.7.0:

| `PriorityQueue`, `u64` items | 1,000 elements | 100,000 | 1,000,000 |
|---|---:|---:|---:|
| pop | 0.99× | 1.40× | 1.56× (197 ns against 307 ns) |
| push, then pop | 0.85× | 1.25× | 1.46× |
| change a priority | 1.05× | 1.62× | 1.60× |
| remove an item | 1.20× | 1.31× | 1.18× |
| push | 1.20× | 1.31× | 1.57× |

On the arm64 runner a pop at one million elements was 2.16× as fast, on the Apple M1 runner 3.70×. The announcement of 0.1.0 had
3.38× on an Apple M3 Max; this one leads with the machine where the difference is smallest.
[All cells on all three machines](design/05-bench.md#every-cell-on-every-machine), with the raw data, are in the repository.

## Who should stay with priority-queue?

- Who has queues of about a thousand items or fewer: pops are level, and pushing and popping in turn was slower.
- Who has `indexmap` in the project anyway and is happy with the speed.

Every known difference is in [the compatibility notes](COMPAT.md). Going back is the same one line.

## Who builds heapdex?

[heapdex](https://heapdex.avarok.net) is an open-source project of [Avarok Cybersecurity](https://avarok.net), written by Thomas
Braun and licensed MIT OR Apache-2.0. It owes its interface and its test suite to priority-queue and its authors. The source,
issues and changelog are on [GitHub](https://github.com/Avarok-Cybersecurity/heapdex).
