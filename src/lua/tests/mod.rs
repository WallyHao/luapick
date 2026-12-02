//! Lua host behaviour tests.

use super::*;
use crate::app::model::App;
use crate::ui::Viewport;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use std::sync::{Arc, Mutex, mpsc};

struct Picker {
    lua: Lua,
    handler: Function,
    tx: Sender<Command>,
    rx: Receiver<Command>,
    app: App,
    history: Vec<App>,
    viewport: Arc<Mutex<Viewport>>,
}

impl Picker {
    fn new(script: &str) -> Result<Self> {
        let lua = Lua::new();
        let (tx, rx) = mpsc::channel();
        let viewport = Arc::new(Mutex::new(Viewport::default()));
        let handler = install(&lua, &tx, &viewport)?;
        lua.load(script).exec()?;
        let mut picker = Self {
            lua,
            handler,
            tx,
            rx,
            app: App::default(),
            history: Vec::new(),
            viewport,
        };
        picker.drain();
        Ok(picker)
    }
    fn drain(&mut self) {
        for command in self.rx.try_iter() {
            self.app.apply(command, &mut self.history);
        }
    }
    fn press(&mut self, code: KeyCode) -> Result<()> {
        if let Some(event) = self.app.key(KeyEvent::new(code, KeyModifiers::NONE)) {
            dispatch(&self.lua, &self.handler, event, &self.tx)?;
        }
        self.drain();
        Ok(())
    }
    fn tick(&mut self) -> Result<()> {
        let generation = self.app.view.generation;
        dispatch(
            &self.lua,
            &self.handler,
            Event::Tick { generation },
            &self.tx,
        )?;
        self.drain();
        Ok(())
    }
}

mod backends;
mod history;
mod interaction;
mod lifecycle;
mod presentation;
mod process;
mod results;
mod viewport;
