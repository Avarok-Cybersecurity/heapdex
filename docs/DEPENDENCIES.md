# Dependencies

Every other package that reaches your machine with heapdex 0.1.1: all levels, run-time and build-time, default features, 64-bit Linux.
Both counted in the same way on 1 January 2027:

| | packages besides itself |
|---|---:|
| heapdex 0.1.1 | 4 |
| priority-queue 2.7.0 | 3 |

heapdex has one more than priority-queue: two versions of hashbrown, its own and that of indexmap.

| Package | What it does here | Contains | Published by |
|---|---|---|---|
| `equivalent` 1.0.3 | The trait behind looking up an item by a borrowed form of it | neither | Josh Stone |
| `hashbrown` 0.16.1 | The hash table | `unsafe` | The Rust project |
| `hashbrown` 0.17.2 | The hash table | `unsafe` | The Rust project |
| `indexmap` 2.15.0 | One `From` conversion of its error type, for code that used the same conversion with priority-queue | `unsafe` | bluss, Josh Stone |

indexmap is there only for that conversion; the queue itself is built on hashbrown.

An exact pin (`"=0.1.1"`) means that no later version reaches you before you choose it. It does not fix the packages
heapdex itself needs; your `Cargo.lock` does.
