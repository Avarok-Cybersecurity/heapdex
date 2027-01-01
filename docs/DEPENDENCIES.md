# Dependencies

heapdex brings no other package. This counts all levels, run-time and build-time, default features, 64-bit Linux, in the
same way for both on 31 December 2026:

| | packages besides itself |
|---|---:|
| heapdex, from 0.2.0 | 0 |
| heapdex 0.1.1 | 4 |
| priority-queue 2.7.0 | 3 |

CI fails if one comes back (`scripts/check-no-dependencies.sh`). The hash table that hashbrown provided is now heapdex's own
([src/index/](../src/index/mod.rs)), without `unsafe`; [Architecture](design/02-architecture.md) describes it.

## Features that bring a package

Both are off by default, so the count above does not include them. Unlike everything else here they are not pinned: both
accept any 1.x version. Their only purpose is to share a trait with the copy of the package your own code uses. An exact pin
would force another version on your project, or stop it from building. Your `Cargo.lock` decides the version.

| Feature | Package | What it is for | Contains | Published by |
|---|---|---|---|---|
| `equivalent` | `equivalent` | Makes `heapdex::Equivalent` the trait of that crate, as priority-queue has it. Needed only if your code implements or names `equivalent::Equivalent` | neither `unsafe` nor a build script | Josh Stone |
| `serde` | `serde` with `serde_core` | `Serialize` and `Deserialize` for both queues | build scripts | David Tolnay |

## The pin

An exact pin (`"=0.2.0"`) means that no later version reaches you before you choose it.
