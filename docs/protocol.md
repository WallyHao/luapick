# Lua host protocol

This document describes the current Lua-facing surface. It is a practical
reference, not a historical record. Where it conflicts with an older design
record, this document wins.

## Process model

The Rust host owns the terminal, input, selection, marks, editing, rendering,
and the terminal event loop. Lua runs on a separate thread and receives events
from the host. Lua may block while running `api.run`; the terminal stays
responsive and continues to show the last committed view.

The host draws to `stderr`. Selected results and `api.exit` payloads are written
to `stdout`, one line per item.

## Entry point

A script is a Lua file loaded once with `--lua FILE`. It configures the first
view by calling `api.show`. Callbacks may call `api.show` again to replace the
view, or `api.back` to restore a saved page.

The built-in file picker is used when no `--lua` is supplied.

## Backend discovery

Backends are Lua files loaded by the launcher. The launcher scans the bundled
`config/lua` directory and the user `$XDG_CONFIG_HOME/luapick/lua` directory.
A user file with the same basename hides the bundled file. `--lua FILE`
bypasses discovery and runs the named file directly.

The launcher never creates configuration files. Use `luapick customize NAME`
to copy one bundled backend into the user directory explicitly.

## View

```lua
api.show {
  rows = { ... },
  status = "view status",
  layout = "right",
  panel = { lines = { ... } },
  bindings = { ... },
  cursor = 1,
  focus = function(row, index) ... end,
  search = function(query) ... end,
  tick_ms = 1000,
  tick = function() ... end,
}
```

### View fields

| Field | Type | Meaning |
|---|---|---|
| `rows` | array | Required. Rows shown by the selection list. |
| `status` | string | Persistent status text shown in the header/footer. |
| `layout` | string | `single`, `right`, `left`, `above`, or `below`. Defaults to `single`. |
| `panel` | StyledText table | Panel content. Use `lines`, `spans`, or `text`. Mutually exclusive with `preview`. |
| `preview` | string or StyledText table | Legacy single-block alias for `panel`. |
| `bindings` | array | Grouped key bindings with help labels. |
| `keys` | table | Low-level key-to-operation map. Overrides `bindings` for the same key. |
| `help` | array | Explicit help rows; otherwise help is derived from effective bindings. |
| `cursor` | number | One-based initial cursor. |
| `focus` | function | Called as `focus(row, index)` when the cursor changes. Return a panel or `nil`. |
| `search` | function | Called as `search(query)` when the query changes. |
| `tick_ms` | number | Timer interval in milliseconds. Only active with `tick`. |
| `tick` | function | Called by the host on the timer. It may call `api.show`. |

Every `api.show` creates a new page generation. The new page starts with an
empty search, no marks, no draft, and no inherited panel. A saved page restored
with `api.back()` keeps its cursor, search, marks, field values, editor draft,
and scroll offsets.

## Rows

A row is a Lua table. The only required field is `label`; a row with no action
and no field is inert.

```lua
{
  label = "Branch name",
  value = "main",
  result = "refs/heads/main",
  activate = function(event) ... end,
  field = { key = "name", required = true, secret = false },
}
```

| Field | Type | Meaning |
|---|---|---|
| `label` | StyledText | Main row text. |
| `value` | StyledText | Optional secondary text. |
| `result` | string | A value returned directly when the row is run. Only used without `field` or `activate`. |
| `activate` | function or `api.submit(fn)` | Action performed by the row. |
| `field` | table | Editable field. Declares a unique `key`, optional `required`, `secret`, and `error`. |

A field row opens the host editor when activated. A row with `result` is a
direct result row. An explicit `activate` or field takes precedence over
`result`.

### Returned rows

Binding an operation to `run` returns all marked result rows in original row
order. If no result row is marked, the current result is returned. An empty
string is a valid result.

## Styled text

`StyledText` accepts a plain string, a single span/line table, or a table with
`lines`:

```lua
{
  lines = {
    { spans = {
      { text = "Success", fg = "success", bold = true },
      { text = " — ready", fg = "muted" },
    } },
    "plain line",
  },
}
```

A span supports:

- `text`
- `bold`, `dim`, `italic`, `reversed`, `underlined`/`underline`,
  `crossed_out`/`strikethrough`
- `fg` and `bg`

Color values are semantic roles: `text`, `muted`, `accent`, `success`,
`warning`, `danger`, `background`, `card`, `selection`, or `base00` through
`base0f`.

The panel does not wrap. Lines wider than the panel are clipped and can be
panned with `api.hscroll(n)`.

## Layout and preview

`layout` places the optional panel:

- `single`: list only
- `right` / `left`: list and panel side by side
- `above` / `below`: panel and list stacked

`api.size()` reports the current terminal and drawable panel size:

```lua
{
  width = 100,
  height = 30,
  preview_width = 44,
  preview_height = 23,
}
```

`preview_width` and `preview_height` exclude the panel's one-cell horizontal
padding and are zero when the current layout has no panel or the body is too
small to split. Values refresh after `api.show` and on terminal resize.

`focus(row, index)` may return a panel table so the preview follows the selected
row. The returned value is parsed by the same StyledText rules as `panel`.

## Fields and submit

```lua
api.show {
  rows = {
    { label = "Password", field = { key = "password", required = true, secret = true } },
    { label = "Connect", activate = api.submit(function(values, event)
      api.feedback("Connecting as " .. values.password)
    end) },
  },
  bindings = {
    { keys = { "Enter" }, op = "run", label = "connect" },
  },
}
```

`api.submit(fn)` validates every field before invoking the callback. Required
fields with an empty value block submission. Values are passed as a map keyed
by field name; the event table is the same table passed to row actions.

A custom row callback can call `api.edit(event)` to open the standard field
editor. `api.feedback(message)` leaves the current view in place and shows
transient feedback.

## Bindings and keys

Preferred form:

```lua
bindings = {
  { keys = { "Enter", "Right" }, op = "run", label = "open" },
  { keys = { "Tab" }, op = "mark", label = "mark" },
  { keys = { "r" }, op = function() refresh() end, label = "refresh" },
}
```

Supported operation strings are `run`, `mark`, `search`, and `quit`. A table
operation can be `api.move(n)`, `api.scroll(n)`, or `api.hscroll(n)`. A
function is a direct callback. `api.submit(fn)` is also accepted as an action.

`keys` is a lower-level map and overrides grouped bindings for the same key.
The host supplies common navigation bindings for `j`, `k`, `Down`, `Up`, `/`,
`?`, and `q`. `?` opens a searchable help page; `q` restores the previous page
or exits when history is empty. Ctrl-C exits from either state.

## Timers

A view can request periodic updates:

```lua
api.show {
  rows = rows,
  tick_ms = 1000,
  tick = function()
    rows = refresh_rows()
    api.show { rows = rows }
  end,
}
```

`tick_ms` defaults to 1000 when omitted. A view without a `tick` function never
receives timer events. The callback runs on the Lua thread and may call any
normal Lua API.

## Charts

`api.chart` returns a StyledText panel with a single-series bar chart:

```lua
return api.chart {
  values = { 12, 18, 9, 27, 31 },
  height = 8,
  width = 40,
  min = 0,
  max = 100,
  color = "accent",
}
```

`width` defaults to the number of values, capped by the current preview width.
Values are sampled or stretched to fill the requested columns. Partial rows use
`▁▂▃▄▅▆▇█`.

`config/lua/chart.lua` is a live example that reads CPU, memory, and network
data from `/proc` and refreshes with the host timer.

## Processes

```lua
local result = api.run({ "git", "status", "--short" }, "optional stdin")
```

`api.run` passes the first array element as the program and the remaining
elements as literal arguments, without a shell. It sets `LC_ALL=C` and
`NO_COLOR=1`, captures both output streams, and waits for the process.

The result table contains:

- `ok`: whether the process exited successfully
- `code`: numeric exit code when available
- `stdout` and `stderr`: raw byte-preserving strings

A launch failure returns `ok = false` with a diagnostic in `stderr`.

## Page stack and exit

```lua
api.push()
api.show { ... }
api.back()
api.exit({ "selected", "values" })
```

`api.push()` saves the current host page, including search, cursor, marks, field
values, active editor, and scroll offsets. `api.back()` restores it. With no
saved page, `api.back()` exits.

`api.exit(lines)` prints each string to `stdout` with one trailing newline.
The host also exits when a result row is run.

## Other calls

- `api.script(name)`: update the footer script name.
- `api.feedback(message)`: show transient feedback in the current view.
- `api.size()`: current viewport and preview dimensions.
- `api.move(n)`, `api.scroll(n)`, `api.hscroll(n)`: operation constructors for
  key bindings.
- `api.edit(event)`: open the standard editor for a field row.
