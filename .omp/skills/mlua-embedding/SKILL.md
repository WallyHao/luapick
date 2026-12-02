---
name: mlua-embedding
description: Use when touching the host-Lua boundary: thread ownership, the command queue, registry keys, error capture, blocking handlers and shutdown. Covers the rule that the frame thread never waits on Lua.
---

# Embedding Lua without blocking the frame

## Threads

Create the `Lua` state on the Lua thread, not on the main thread. Then nothing needs to be `Send`, and the `send` feature is irrelevant. The host holds channels, never the `Lua`.

- host to Lua: one event channel (`Key`, `Query`, `Focus`, `Submit`)
- Lua to host: one command channel (`SetRows`, `PatchRow`, `SetPath`, `Exit(values)`)

Drain commands once per frame before drawing; draw only the resulting state. Never hold a lock across a draw.

## Callbacks

Store each handler as a `RegistryKey` from `lua.create_registry_value(func)`; look it up per event with `lua.registry_value::<Function>(&key)`. Holding a `Function` in a Lua table is not enough once the table can be collected.

## Errors

- Loading: `lua.load(src).set_name(name).exec()`; on `Err` print to stderr and exit non-zero — nothing is on screen yet.
- Per call: call inside `pcall` or match the `Result`; on `Err` push an `error` row and keep going. Never `unwrap` an mlua error in the loop.
- The screen gets one line; the traceback goes to a log file.

## Blocking

`io.popen` in a handler blocks the Lua thread only. Push the rows that say what is happening before the call — they were drained on the previous frame, so they are already visible. Keys queue meanwhile; that is accepted by design.

`io.popen` is one-directional: `"r"` reads stdout, `"w"` writes stdin, never both. A handler that needs both needs a shell in the command string; a secret must not go into that string (it lands in `ps` and in shell history), so write it to a file only the user can read and redirect from it.

## Shutdown

Drop the `Lua` on its own thread so finalizers run there, then join with a timeout. A handler blocked in `popen` must not prevent the process from exiting.

## Verify, never guess

Check `Cargo.toml` for the mlua version and features, then `docs.rs/mlua/<version>` or `xd://lsp` before writing a call. Facts worth confirming each time: whether `Lua` is `Send` under the chosen features, `RegistryKey` semantics, and which Lua version is compiled in (5.4 vs LuaJIT) since `io.popen` and integer division differ.
