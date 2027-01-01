# Dependencies

heapdex brings no other package. This counts all levels, run-time and build-time, default features, 64-bit Linux, in the
same way for both on 1 January 2027:

| | built | in the lock file |
|---|---:|---:|
| heapdex, from 0.2.1 | 0 | 0 |
| heapdex 0.2.0 | 0 | 7 |
| heapdex 0.1.1 | 4 | 11 |
| priority-queue 2.7.0 | 3 | 10 |

Both columns leave out the package itself. "In the lock file" is what `Cargo.lock` lists for an empty project with that package
alone; a scanner that reads lock files counts those. Cargo also writes optional packages there that an enabled feature names but
nobody builds, here `serde` and what it needs.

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

An exact pin (`"=0.2.1"`) means that no later version reaches you before you choose it.
