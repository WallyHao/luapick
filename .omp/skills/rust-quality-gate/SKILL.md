---
name: rust-quality-gate
description: Use when changing Rust code or dependencies in luapick: which checks to run, which lints are on, which crates are allowed, and which structures are banned. Keeps the host small on purpose.
---

# Quality gate

## Commands

| when | command |
|---|---|
| every change | `cargo fmt --check` |
| every change | `cargo clippy --all-targets -- -D warnings` |
| every change | `cargo nextest run` (until nextest is installed, `cargo test`) |
| public items documented | `cargo test --doc` |
| dependency changed | `cargo deny check` (needs `deny.toml`) |
| layout changed | `cargo insta review` |
| row model or keymap changed | `cargo mutants -f src/<file>.rs` |

Run the narrowest one that exercises the change; do not run the full set after every edit.

## Lints

The policy is not in this file: it is `[lints]` in `Cargo.toml` plus `clippy.toml` beside it, adapted from BeautifulRust — `all` and `pedantic` at warn, `unwrap_used` warn, `as_conversions`/`cast_possible_truncation`/`cast_sign_loss` warn, `allow_attributes_without_reason` warn. Change the manifest, never a crate-level attribute, and suppress one item at a time with `#[expect(clippy::name, reason = "...")]`.

For writing code the `rust-best-practices` skill is loaded; for reviewing a diff, `rust-review`. Both are vendored under `.omp/skills/` with their MIT notice.

Unreachable by a keypress: `unwrap`, `expect`, `panic!`, slice indexing that can go out of range, and integer arithmetic that can overflow in the input path. A panic must not be reachable from the event loop.

## Dependencies

A new crate needs one sentence in the commit answering three things: what it replaces, why it cannot be sixty lines of ours, and what it costs in build time and binary size. Default answers: no async runtime, no logging framework, no plugin system, no config file, no serialization until something is saved.

## Structure

Modules by responsibility: `state` (rows, cursor, filter), `input` (event to state), `ui` (draw), `lua` (bridge). `lua` may use `state`; `state` never uses `lua` or `ui`.

No trait until there are two implementations. No abstraction with one implementation. No builder for a struct with four fields. No error enum until there is a caller that matches on it.

## Done means

The check that covers the change ran once and passed. Keymap: reducer test plus a pty run. Rendering: snapshot. Lua bridge: the bundled script runs end to end. Nothing else counts as verified.
