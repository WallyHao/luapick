use super::{Command, Event, PickerTerminal, Theme, Viewport};
use crate::{app::model::App, ui};
use std::time::{Duration, Instant};
use std::{
    io,
    sync::{
        Mutex,
        mpsc::{Receiver, Sender},
    },
};

use crossterm::event::{self, Event as TermEvent, KeyEventKind};
use crossterm::terminal::{BeginSynchronizedUpdate, EndSynchronizedUpdate};
use crossterm::{execute, queue};
use ratatui::layout::Rect;
const TICK: Duration = Duration::from_millis(50);
pub(super) fn event_loop(
    terminal: &mut PickerTerminal,
    theme: Theme,
    script: &str,
    events: &Sender<Event>,
    commands: &Receiver<Command>,
    viewport: &Mutex<Viewport>,
) -> io::Result<Vec<String>> {
    let mut app = App {
        script: script.to_owned(),
        ..App::default()
    };
    let mut history = Vec::new();
    let mut size = terminal.size()?;
    let mut dirty = true;
    let mut feedback_since = Instant::now();
    let mut tick_generation = app.view.generation;
    let mut tick_at = None;
    loop {
        while let Ok(cmd) = commands.try_recv() {
            if matches!(cmd, Command::Feedback(..)) {
                feedback_since = Instant::now();
            }
            app.apply(cmd, &mut history);
            if app.exit.is_some() {
                break;
            }
            dirty = true;
        }
        if let Some(lines) = app.exit.take() {
            return Ok(lines);
        }
        if tick_generation != app.view.generation {
            tick_generation = app.view.generation;
            tick_at = app
                .view
                .tick_ms
                .map(|ms| Instant::now() + Duration::from_millis(ms));
        }
        if let (Some(ms), Some(at)) = (app.view.tick_ms, tick_at)
            && Instant::now() >= at
        {
            let _ = events.send(Event::Tick {
                generation: app.view.generation,
            });
            tick_at = Some(Instant::now() + Duration::from_millis(ms));
        }
        let current_size = terminal.size()?;
        let measured = ui::viewport(
            Rect::new(0, 0, current_size.width, current_size.height),
            app.view.layout,
        );
        if let Ok(mut shared) = viewport.lock() {
            *shared = measured;
        }
        if let Some(event) = app.focus_event() {
            let _ = events.send(event);
        }
        if app.edit.is_some() {
            feedback_since = Instant::now();
        }
        if app.feedback.is_some() && feedback_since.elapsed() >= Duration::from_secs(4) {
            app.feedback = None;
            dirty = true;
        }
        if dirty || size != current_size {
            queue!(terminal.backend_mut(), BeginSynchronizedUpdate)?;
            terminal.draw(|frame| ui::draw(frame, &mut app, theme))?;
            execute!(terminal.backend_mut(), EndSynchronizedUpdate)?;
            size = current_size;
            dirty = false;
        }
        if event::poll(TICK)?
            && let TermEvent::Key(key) = event::read()?
            && key.kind != KeyEventKind::Release
        {
            if let Some(event) = app.key(key) {
                let _ = events.send(event);
            }
            feedback_since = Instant::now();
            dirty = true;
        }
    }
}
