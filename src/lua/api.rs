use super::{
    invalid,
    view::{layout, view},
};
use crate::{app::model::Command, ui::Viewport};
use mlua::{Function, Lua, Result, Table};
use ratatui::layout::Rect;
use std::{
    cell::Cell,
    path::Path,
    sync::{Arc, Mutex, mpsc::Sender},
};

pub(super) fn send(out: &Sender<Command>, command: Command) -> Result<()> {
    out.send(command).map_err(mlua::Error::external)
}

pub(super) fn install(
    lua: &Lua,
    commands: &Sender<Command>,
    viewport: &Arc<Mutex<Viewport>>,
) -> Result<Function> {
    let api = lua.create_table()?;
    super::process::install(lua, &api)?;
    let generation = Cell::new(0);
    let size_viewport = Arc::clone(viewport);
    api.set(
        "size",
        lua.create_function(move |lua, ()| {
            let viewport = *size_viewport
                .lock()
                .map_err(|_| invalid("viewport is unavailable"))?;
            let table = lua.create_table_with_capacity(0, 4)?;
            table.set("width", viewport.width)?;
            table.set("height", viewport.height)?;
            table.set("preview_width", viewport.preview_width)?;
            table.set("preview_height", viewport.preview_height)?;
            Ok(table)
        })?,
    )?;
    let out = commands.clone();
    api.set(
        "push",
        lua.create_function(move |_, ()| send(&out, Command::Push))?,
    )?;
    let out = commands.clone();
    let show_viewport = Arc::clone(viewport);
    api.set(
        "show",
        lua.create_function(move |_, (screen, keys): (Table, Option<Table>)| {
            let id = generation.get() + 1;
            // A key table publishes a new view. Back restores the saved host page.
            let (command, layout) = if let Some(keys) = keys {
                let view = view(&screen, &keys, id)?;
                let layout = view.layout;
                (Command::Show(view), layout)
            } else {
                (Command::Back(id), layout(&screen)?)
            };
            if let Ok(mut shared) = show_viewport.lock() {
                let width = shared.width;
                let height = shared.height;
                *shared = crate::ui::viewport(Rect::new(0, 0, width, height), layout);
            }
            generation.set(id);
            send(&out, command)?;
            Ok(id)
        })?,
    )?;
    let out = commands.clone();
    api.set(
        "feedback",
        lua.create_function(move |_, msg: String| send(&out, Command::Feedback(None, msg)))?,
    )?;
    let out = commands.clone();
    api.set(
        "edit",
        lua.create_function(move |_, (id, index): (u64, usize)| {
            let i = index
                .checked_sub(1)
                .ok_or_else(|| invalid("expected a field index"))?;
            send(&out, Command::Edit(id, i))
        })?,
    )?;
    let out = commands.clone();
    api.set(
        "script",
        lua.create_function(move |_, name: String| {
            // Move the caller's string unless a path component must be cut out.
            let name = match Path::new(&name).file_name().and_then(|file| file.to_str()) {
                Some(file) if file != name.as_str() => file.to_owned(),
                _ => name,
            };
            send(&out, Command::Script(name))
        })?,
    )?;
    let out = commands.clone();
    api.set(
        "exit",
        lua.create_function(move |_, lines: Option<Vec<String>>| {
            send(&out, Command::Exit(lines.unwrap_or_default()))
        })?,
    )?;
    lua.globals().set("api", api)?;
    lua.load(include_str!("../../config/internal/chart.lua"))
        .exec()?;
    lua.load(include_str!("../../config/internal/core.lua"))
        .set_name("core.lua")
        .eval()
}
