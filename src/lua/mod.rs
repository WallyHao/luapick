//! A Lua VM lives on its own thread; only data crosses the channel.
#[cfg(test)]
#[expect(
    clippy::panic_in_result_fn,
    reason = "test assertions check behaviour while Lua setup errors propagate to the test harness"
)]
mod tests;
mod view;

use std::sync::{
    Arc, Mutex,
    mpsc::{Receiver, Sender},
};

use mlua::{Function, Lua, Result, Value};

use crate::app::model::{Command, Event};
use crate::ui::Viewport;
use view::panel_from_value;

mod api;
mod process;
use api::{install, send};

fn invalid(message: impl Into<String>) -> mlua::Error {
    mlua::Error::RuntimeError(message.into())
}

fn dispatch(lua: &Lua, handler: &Function, event: Event, commands: &Sender<Command>) -> Result<()> {
    match event {
        Event::Focus {
            generation,
            request,
            index,
        } => {
            let value = handler.call::<Option<Value>>(("focus", generation, index + 1))?;
            send(
                commands,
                Command::Preview(request, value.map(panel_from_value).transpose()?),
            )?;
        }
        Event::Search(id, query) => handler.call::<()>(("search", id, query))?,
        Event::Tick { generation } => handler.call::<()>(("tick", generation))?,
        Event::Activate {
            generation,
            index,
            key,
            marks,
            values,
        } => {
            let ctx = lua.create_table_with_capacity(0, 4)?;
            ctx.set("index", index.map(|i| i + 1))?;
            ctx.set("key", key)?;
            ctx.set(
                "marks",
                lua.create_sequence_from(marks.into_iter().map(|i| i + 1))?,
            )?;
            ctx.set("values", lua.create_table_from(values)?)?;
            handler.call::<()>(("activate", generation, ctx))?;
        }
    }
    Ok(())
}

pub(crate) fn run(
    name: &str,
    source: &str,
    events: &Receiver<Event>,
    commands: &Sender<Command>,
    ready: &Sender<std::result::Result<(), String>>,
    viewport: &Arc<Mutex<Viewport>>,
) {
    let lua = Lua::new();
    let handler = match install(&lua, commands, viewport).and_then(|h| {
        lua.load(source).set_name(name).exec()?;
        Ok(h)
    }) {
        Ok(h) => h,
        Err(e) => {
            let _ = ready.send(Err(e.to_string()));
            return;
        }
    };
    let _ = ready.send(Ok(()));
    for event in events {
        let request = match &event {
            Event::Focus { request, .. } => Some(*request),
            _ => None,
        };
        if let Err(e) = dispatch(&lua, &handler, event, commands) {
            let _ = commands.send(Command::Feedback(request, e.to_string()));
        }
    }
}
