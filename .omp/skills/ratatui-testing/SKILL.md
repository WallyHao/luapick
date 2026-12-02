---
name: ratatui-testing
description: Use when adding or fixing behaviour in the TUI and deciding how to prove it. Three tiers: a pure reducer, TestBackend snapshots, and a pty run of the real binary. Also states the tests that must not be written.
---

# Testing the TUI in three tiers

Pick the lowest tier that can see the change. Most of this program is the reducer, so most tests are tier 1.

## 1. Reducer — most tests

Keep key handling pure: `(state, event) -> (state, effect)`, with no `Terminal`, no clock, no filesystem. Everything in the contract that is a transition belongs here:

- Enter toggles input only on a field row
- `Esc` inside input restores the value from before the first keystroke
- arrows and Tab leave input keeping the value
- letters are commands outside input and text inside it, including `J` and `K`
- `/` is absent while the list holds field rows
- submit is refused while a `required` field is empty
- a matching cursor stays on its row when ranking changes; a non-match moves to the first match; a resultless search keeps the cursor
- `J`/`K` clamp at both ends and the offset resets on cursor move

Property-test the invariants that have no single example: ranking is a permutation of rows with a stable score order, the cursor always points at an existing row.

## 2. Snapshot — layout and rendering

```rust
let mut t = Terminal::new(TestBackend::new(80, 24)).unwrap();
t.draw(|f| ui::draw(f, &state)).unwrap();
insta::assert_snapshot!(buffer_to_text(t.backend().buffer()));
```

Freeze the grid at a fixed terminal size and assert the arrangement of the tree, the focused subtree, the footer, the caret, and the masked value. Review the rendered grid before accepting. Do not snapshot debug structs.

## 3. Live pty — the real binary

For what the first two tiers cannot see: terminal mode, real key decoding, resize, and the `exit` payload on stdout. Run the binary under a pty (the bash tool's `pty: true` or `script`), send keys, read the screen, assert the payload rather than escape sequences.

This tier exists because `Esc`, arrows and `J`/`K` arrive differently over a pty than in a unit test.

## Tests that must not be written

No `sleep`; wait for a condition. No test that pins incidental wording of a row — the shape is the contract, the sentence is not. No test that restates its own implementation. One behaviour per test, deterministic ordering, names that describe behaviour.
