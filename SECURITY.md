# Security Policy

## Supported versions

| Version | Supported |
|---|---|
| default branch (`main`) | yes |
| latest 0.x minor | yes |
| anything else | no |

Security fixes ship in a patch release of the latest minor version.

## Reporting a vulnerability

Please report privately, not in a public issue: open a private security advisory at
<https://github.com/Avarok-Cybersecurity/heapdex/security/advisories/new>.

Include the heapdex version or commit, the Rust version, and a minimal program that shows
the problem. Expect an acknowledgement within a few days. Fixes are developed privately and
disclosed with the patched release, crediting the reporter unless you prefer otherwise.

## Threat model

heapdex is an in-memory data structure. It performs no I/O and contains no `unsafe` code
(`#![forbid(unsafe_code)]`, checked in CI). Item and priority types are the caller's code:
their `Hash`, `Eq`, `Ord` and `Drop` implementations, and the closures passed to `retain`,
`extract_if`, `pop_if` and `change_priority_by`, may panic or misbehave.

**In scope**, for any item and priority type, however its trait implementations behave:

- memory unsafety of any kind (none should be possible without `unsafe`; report anything that
  suggests otherwise, including a soundness bug in a dependency we rely on);
- a value dropped twice, lost, or a queue left in a state that breaks a later operation
  (an index out of bounds, a lookup that finds the wrong item) after a panic in user code is
  caught;
- unbounded memory growth or a hang on a finite sequence of operations;
- deserializing untrusted input causing anything other than an error or a valid queue.

**Out of scope:**

- Wrong heap order when priority types break the `Ord` contract, or items break the
  `Hash`/`Eq` contract. Results are unspecified, but memory safety and internal consistency
  hold.
- Algorithmic-complexity attacks through a weak, caller-chosen hasher; the default
  `RandomState` is keyed per process.
- Behaviour that matches priority-queue 2.7.0 and is documented in `docs/COMPAT.md`.
