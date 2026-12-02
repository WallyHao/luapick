use crate::app::model::{Command, Event};
use crate::ui::{Theme, Viewport};
use crossterm::execute;
use crossterm::terminal::{
    EndSynchronizedUpdate, EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode,
    enable_raw_mode,
};
use ratatui::Terminal;
use ratatui::backend::CrosstermBackend;
use std::io::{self, BufWriter, Stderr};
use std::sync::Mutex;
use std::sync::mpsc::{Receiver, Sender};

mod events;
type PickerTerminal = Terminal<CrosstermBackend<BufWriter<Stderr>>>;
pub(super) fn run(
    theme: Theme,
    script: &str,
    events: &Sender<Event>,
    commands: &Receiver<Command>,
    viewport: &Mutex<Viewport>,
) -> io::Result<()> {
    let screen = Raw::enter()?;
    let output = BufWriter::with_capacity(64 * 1024, io::stderr());
    let mut terminal = Terminal::new(CrosstermBackend::new(output))?;
    let payload = events::event_loop(&mut terminal, theme, script, events, commands, viewport);
    drop((terminal, screen));
    for line in payload? {
        println!("{line}");
    }
    Ok(())
}

/// Raw mode and the alternate screen, restored even when a panic unwinds.
struct Raw;

impl Raw {
    fn enter() -> io::Result<Self> {
        enable_raw_mode()?;
        let screen = Self;
        execute!(io::stderr(), EnterAlternateScreen)?;
        Ok(screen)
    }
}

impl Drop for Raw {
    fn drop(&mut self) {
        let _ = disable_raw_mode();
        let _ = execute!(
            io::stderr(),
            EndSynchronizedUpdate,
            LeaveAlternateScreen,
            crossterm::cursor::Show
        );
    }
}
