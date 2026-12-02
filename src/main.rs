//! luapick: a two-panel picker driven by a resident Lua backend.

mod app;
mod lua;
mod terminal;
mod ui;

use std::env;

use crate::app::model::{Command, Event};
use crate::ui::{Theme, Viewport};
use std::path::Path;
use std::process::ExitCode;
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::thread;

const USAGE: &str = "\
usage: luapick [--lua FILE]

  --lua FILE   run FILE as the Lua backend
  --help       show this message

With no --lua, the built-in files picker runs.
";

const DEFAULT: &str = include_str!("../config/lua/files.lua");

fn main() -> ExitCode {
    let mut script = None;
    let mut args = env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--help" | "-h" => {
                print!("{USAGE}");
                return ExitCode::SUCCESS;
            }
            "--lua" => {
                let Some(value) = args.next() else {
                    eprintln!("{arg} needs a value");
                    return ExitCode::from(2);
                };
                script = Some(value);
            }
            other => {
                eprintln!("unknown argument: {other}");
                eprint!("{USAGE}");
                return ExitCode::from(2);
            }
        }
    }

    let (name, source) = match script {
        Some(path) => match std::fs::read_to_string(&path) {
            Ok(text) => (path, text),
            Err(error) => {
                eprintln!("{path}: {error}");
                return ExitCode::FAILURE;
            }
        },
        None => ("files.lua".to_owned(), DEFAULT.to_owned()),
    };
    let script_name = Path::new(&name)
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or(&name)
        .to_owned();
    let theme = match Theme::load() {
        Ok(theme) => theme,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::FAILURE;
        }
    };
    let (events_tx, events_rx) = mpsc::channel::<Event>();
    let (commands_tx, commands_rx) = mpsc::channel::<Command>();
    let (ready_tx, ready_rx) = mpsc::channel::<Result<(), String>>();
    let (width, height) = crossterm::terminal::size().unwrap_or_default();
    let viewport = Arc::new(Mutex::new(Viewport {
        width,
        height,
        ..Viewport::default()
    }));
    let lua_viewport = Arc::clone(&viewport);
    thread::spawn(move || {
        lua::run(
            &name,
            &source,
            &events_rx,
            &commands_tx,
            &ready_tx,
            &lua_viewport,
        );
    });

    let error = match ready_rx.recv() {
        Ok(Ok(())) => None,
        Ok(Err(message)) => Some(message),
        Err(_) => Some("backend stopped before the script loaded".to_owned()),
    };
    if let Some(message) = error {
        eprintln!("{message}");
        return ExitCode::FAILURE;
    }

    match terminal::run(theme, &script_name, &events_tx, &commands_rx, &viewport) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}
