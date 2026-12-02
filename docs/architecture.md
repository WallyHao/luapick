# Host architecture

`luapick` is a single Rust binary with a resident Lua backend. The Rust host
owns the terminal and the committed screen state; Lua owns the data and the
actions.

## Runtime

The process starts two concurrent parts:

- the terminal loop on the main thread
- the Lua VM and its event dispatcher on a separate thread

The two sides communicate with channels:

```text
terminal loop  --Host events-->  Lua thread
terminal loop  <--Commands----  Lua thread
```

Lua callbacks may block on `api.run`. The terminal loop does not wait for Lua;
it continues rendering the last committed state. Results are committed to the
host through commands such as `Show`, `Preview`, `Push`, `Back`, `Feedback`,
and `Exit`.

The screen is written to `stderr`; the final payload and selected results are
written to `stdout`.

## Source layout

| Path | Responsibility |
|---|---|
| `src/main.rs` | Process entry, argument parsing, terminal setup and teardown. |
| `src/terminal` | Raw mode, alternate screen, event loop, timer scheduling. |
| `src/app` | View state, rows, cursor, search, marks, fields, activation, history. |
| `src/lua` | Lua VM lifecycle, Lua API, view parsing, process execution. |
| `src/ui` | Geometry, layout, styling, row rendering, panels and chrome. |
| `config/internal` | Shared Lua dispatcher, help, process and chart helpers. |
| `config/lua` | Bundled backends. |

The intended dependency direction is:

```text
terminal -> app -> ui/lua
lua      -> view schema and app commands
ui       -> app view data only
```

`app` does not call Lua or render directly. `ui` does not own application
actions. The Lua thread does not touch the terminal.

## User configuration

User configuration is resolved from `$XDG_CONFIG_HOME/luapick`, falling back to
`$HOME/.config/luapick`. Nothing is created on normal startup.

```text
$XDG_CONFIG_HOME/luapick/
├── theme.yaml
└── lua/
    └── my-backend.lua
```

- `theme.yaml` is optional and overrides the embedded Base16 palette only.
- `lua/` is optional. The launcher scans bundled backends and user backends;
  a user backend with the same filename replaces the bundled one.
- `--lua` still takes precedence over both.
- `luapick customize NAME` copies a bundled backend into `lua/` without
  overwriting an existing file unless `--force` is passed.
- `luapick paths` prints the resolved paths.
- The current working directory is never scanned automatically.

## Rendering model

The terminal loop keeps the last committed `App` state. It redraws when a
command changes state, a key changes the cursor or editor, feedback expires, or
the terminal is resized. Drawing is diff-based and wrapped in a synchronized
terminal update.

The view describes data; the host owns appearance:

- one fixed card
- a header/status line
- a selection body
- an optional panel
- a footer

The panel is a `StyledText` block. It does not wrap; overflow is clipped and
panned horizontally.

## Timers

A view can carry a `tick_ms` interval and a Lua `tick` callback. The terminal
loop schedules a `Tick` event at that interval. Lua receives the event and may
call `api.show` with new data. The host resets the timer when the view
generation changes.

## History

`api.push()` is a host command that snapshots the current application page.
The snapshot includes search, marks, cursor, field values, draft editor state,
and scroll offsets. `api.back()` restores the snapshot and gives it a fresh
generation. The Lua core keeps a parallel stack only to know which keymap and
view to restore.

## Fit and limits

The project deliberately keeps each hand-maintained source file small. The
quality test enforces a maximum of 150 lines for Rust, Lua, and shell files
under `src`, `config`, and `tests`. Aim for about 120 lines or less.

The protocol document is the source of truth for behavior. The architecture
document describes how that behavior is implemented.
