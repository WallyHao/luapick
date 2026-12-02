---
name: lua-api-design
description: Use when adding or changing anything under the `api` table or the row schema that scripts write. Covers naming, push/pull, events, compatibility and the checklist an API change must pass.
---

# Designing luapick's Lua API

The API is the product. The renderer is one shape; the surface under `api` is what every future script depends on.

## Shape

One global table `api`. Rows use named fields, single-line text setters take a string, and indices are 1-based.

Naming: verb first, `snake_case`, no abbreviations — `set_rows`, `patch_row`, `append_rows`, `set_path`, `exit`, `on`.

## Push and pull

- Push, returns nothing, applied at the next frame: `set_rows`, `patch_row`, `append_rows`, `set_path`, `set_parent`, `set_detail`, `set_columns`, `exit`.
- Pull, returns data: none today. If one is added it must never block the frame thread and must never call back into Lua.

`set_path(text)` sets the path for the view. A nonempty `path` on the focused
row overrides it. Use a `note` row for workflow feedback.
`set_header(text)` remains an alias for `set_path(text)`.
`set_status(text)` is kept for compatibility and has no effect.
`set_parent(rows, current)` supplies the read-only parent listing. The optional
1-based `current` index marks the directory open in the middle column.
`set_columns(2)` hides that parent column and splits the body evenly between
options and details; `set_columns(3)` restores the default three columns. Any
other count is an error row, not a silent fallback.

## Events

`on(name, fn)` with `"enter"`, `"submit"`, `"back"`, `"key"` (only keys the host does not own), `"search"`. Do not invent `"tick"` until something needs it.

A handler receives one table, never positional arguments and never multiple returns: `{ index = n, row = row, values = {...} }` as the event allows.

## Row schema

Fields are additive: adding `detail` or `hint` later must not break an older script. Renaming or removing a field is a breaking change — keep the old name working until the bundled script and every example stop using it.

An unknown `kind` renders as a note, never an error, so a newer script degrades on an older host instead of failing.

## Errors

`error("message")` inside a callback becomes an `error` row. One line on screen, no traceback; the traceback goes to a log. Never `assert` on user input.

## Compatibility

Scripts are read from disk and may outlive the binary. Before 1.0, prefer adding over changing, and never silently reinterpret an existing argument.

## Checklist for any API change

- [ ] one function maps to one host effect; no flags that switch behaviour
- [ ] use named fields for structured values
- [ ] additive within the version; an old script still runs
- [ ] values are strings; a `secret` value never reaches a printed payload
- [ ] an event carries the row and its index as the host sees them
- [ ] the bundled script exercises the change
- [ ] `docs/protocol.md` documents it
- [ ] no new host capability without protocol documentation and a reason

## Anti-patterns

Options tables with defaults, mode flags, callbacks with several return shapes, config files, host-side validation engines, and anything that smells like `exec` — process handling is Lua's job.
