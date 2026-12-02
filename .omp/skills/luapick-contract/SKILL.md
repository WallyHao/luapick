---
name: luapick-contract
description: Use when changing luapick's Rust host or its Lua-facing surface. Holds the invariants the row model, keymap, exit and execution decisions must keep; load before editing src/ or defining api.* calls.
---

# luapick contract

The spec is `docs/protocol.md` and `docs/architecture.md`; the layout prose below is invariant guidance, not a second spec. This file is the invariant list to check a change against.

## The screen

Two or three borderless columns share the width equally with no gutter; a base02 dashed `┆` right rail divides them, and each column's text starts in its first cell, flush with the preceding rail. Three columns show the parent listing, options, and details. Two columns hide the parent listing and split the width evenly between options and details. Lua selects the layout with `api.set_columns(2)` or `api.set_columns(3)`; three is the default. The single header line is an app bar: the active script's name in a rounded accent badge, the path of the current selection or view, and the selection count plus column mode right-aligned in a rounded base02 capsule. One blank row separates the app bar from the body. The search buffer replaces that whole line during input. Parent and options are Ratatui `List` widgets; details are a `Paragraph`.
Host text is English. The bundled palette is Base16 Mulberry, the host's Stylix scheme: base00 background, base01 card, base02 status and rules, base03 borders, base04 muted values, notes and sequence numbers, base05 text, base07 the wide index capsule, base0A marks, base0D the mode and content capsule, base0C links and secondary text, and base08 errors. The focused row is an index capsule plus a label/value capsule; the footer is a status capsule plus a marks-or-rows capsule; both overlap at their closing caps. The palette is compiled from `config/theme/base16.yaml`; edit and rebuild to change it. A Nerd Font is required for the powerline caps. A row is a label and a value on one line, or a line with no label filling the row.

Row kinds: `item` (Enter chooses), `field` (Enter toggles input), `action` (Enter submits), `note` (inert), `error` (inert, styled). The implemented row model uses `label` and `value` as `StyledText`, plus `field`, `action` and the callback data in `src/app/model.rs`. Labels/values are spans with semantic styles; there is no Markdown panel and no `underline` row flag. Change the row model in the same commit as the API docs.

## Invariants

1. The lists render rows. The host sets the active script name and path on one line; a search edit replaces that line.
2. The parent listing (when shown) and detail list are read-only. Detail rows are children of the focused row. `J`/`K` scroll them one row at a time, `api.hscroll(n)` pans a clipped panel line, and both offsets reset when the cursor moves.
3. Enter acts on the row under the cursor and the row kind decides what that means. There is no global mode and no mode indicator.
4. A field is edited only inside the input state: Enter enters, Enter leaves keeping the value, arrows and Tab leave keeping it, `Esc` leaves restoring the value from before the first keystroke.
5. Outside the input state every letter is a command (`j`, `k`, `q`, `h`, `l`, `/`) and `↑`/`↓` move like `k`/`j`. Inside it every printable character is text, including `J` and `K`. The Lua core binds `q` to `api.back` and `?` to a Lua-defined help view; the launcher overrides `q` with `quit`. `api.push()`/`api.back()` walk a Lua-owned view stack.
6. The host never runs a process, never owns a shell, never inspects what an action needs. Lua runs what it runs (`io.popen`) and calls `exit` with a flat list of strings when the caller must act; the host prints one per line.
7. The host never blocks on Lua and never calls into Lua from the render path. Lua owns its thread and its state; the host draws the last committed state.
8. Choosing is an event, not an exit. Only an explicit Lua call ends the session.
9. Search ranks and never hides. Every row stays; rows with a label match sort ahead of value matches, which sort ahead of non-matches, with stable original order for ties. A non-matching cursor moves to the first matching selectable row; a matching or resultless search keeps it. `/` is not offered while the list holds field rows.
10. An error inside a callback becomes a row and the session continues; only failing to load the script is fatal (stderr, non-zero exit).
11. The body has three columns by default. `api.set_columns(2)` hides the parent listing and gives options and details equal widths; `api.set_columns(3)` restores the parent. The header, rounded selection, and column geometry do not change.
12. Appearance is host-owned and there is one core look: a telescope-inspired inset rounded card with a mode capsule, a count capsule, one blank row, numbered rows, a two-colour double capsule on the focused row (index capsule plus label/value capsule), and a two-colour double capsule in the footer (status plus marks or rows). Both use yazi's overlapping-cap seam. There is no skin selection; the bundled palette is compiled from `config/theme/base16.yaml`, so edit and rebuild to change it. The ordinary screen never draws a key legend, key hints or operation tutorial: the keymap lives in the documentation, and the screen shows state only. `?` opens the ordinary Lua-defined help view, not a host panel.

## When a change seems to need breaking one

Stop. Say which invariant and why, update `docs/protocol.md` or `docs/architecture.md` as needed, get agreement, then change code. A contradiction between code and docs is the failure mode this file exists to prevent.

## Before claiming done

`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo nextest run`. A keymap change also needs a reducer test (see `ratatui-testing`) and a pty run of the real binary.
