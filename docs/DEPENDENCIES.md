# Dependencies

heapdex brings no other package. This counts all levels, run-time and build-time, default features, 64-bit Linux, in the
same way for both on 31 December 2026:

| | packages besides itself |
|---|---:|
| heapdex, from the version after 0.1.1 | 0 |
| heapdex 0.1.1 | 4 |
| priority-queue 2.7.0 | 3 |

CI fails if one comes back (`scripts/check-no-dependencies.sh`). The hash table that hashbrown provided is now heapdex's own
([src/index/](../src/index/mod.rs)), without `unsafe`; [Architecture](design/02-architecture.md) describes it.

## Features that bring a package

Both are off by default and accept any 1.x version, because their purpose is to share a trait with the version your own
code uses.

| Feature | Package | What it is for | Contains | Published by |
|---|---|---|---|---|
| `equivalent` | `equivalent` | Makes `heapdex::Equivalent` the trait of that crate, as priority-queue has it. Needed only if your code implements or names `equivalent::Equivalent` | neither `unsafe` nor a build script | Josh Stone |
| `serde` | `serde` with `serde_core` | `Serialize` and `Deserialize` for both queues | build scripts | David Tolnay |

## The pin

An exact pin (`"=0.1.1"`) means that no later version reaches you before you choose it.
