//! Visual and layout coverage for the core screen.

mod breadcrumb;
mod editing;
mod footer;
mod narrow;
mod screen;
mod smoke;
mod theme;

use super::*;
use crate::app::model::Layout as Preview;
use crate::app::model::{Action, Command, Field, Row, View};
use crate::app::text::StyledText;
use ratatui::{
    Terminal,
    backend::TestBackend,
    style::{Color, Modifier},
};

fn sample(layout: Preview, edit: Option<usize>) -> App {
    let mut app = App::default();
    app.apply(Command::Show(View {
        rows: vec![
            Row {
                label: "workspace".into(),
                value: "staging".into(),
                action: Action::Call,
                ..Row::default()
            },
            Row {
                label: "region".into(),
                value: "eu-west".into(),
                action: Action::Call,
                ..Row::default()
            },
            Row {
                label: "token".into(),
                value: "hunter2".into(),
                field: Some(Field {
                    key: "token".into(),
                    required: true,
                    secret: true,
                    error: None,
                }),
                ..Row::default()
            },
            Row {
                label: "Connect".into(),
                action: Action::Submit,
                ..Row::default()
            },
            Row {
                label: "Credentials stay on this machine".into(),
                ..Row::default()
            },
        ],
        status: "connection profile".into(),
        panel: Some(StyledText::plain(
            "Access\n\nPaste a token with read access.\n\nnmcli device wifi connect lab\n\nscope: workspace:read",
        )),
        layout,
        ..View::default()
    }), &mut Vec::new());
    app.script = "files.lua".into();
    app.marks.insert(1);
    if let Some(index) = edit {
        app.cursor = Some(index);
        app.start_field(index);
    }
    app
}

fn render(app: &mut App, theme: Theme, width: u16, height: u16) -> Terminal<TestBackend> {
    let mut terminal = Terminal::new(TestBackend::new(width, height)).expect("test terminal");
    terminal
        .draw(|frame| draw(frame, app, theme))
        .expect("telescope draw");
    terminal
}

fn text(terminal: &Terminal<TestBackend>, y: u16) -> String {
    let buffer = terminal.backend().buffer();
    (0..buffer.area.width)
        .map(|x| buffer[(x, y)].symbol())
        .collect()
}

fn screen(terminal: &Terminal<TestBackend>) -> String {
    let buffer = terminal.backend().buffer();
    (0..buffer.area.height)
        .map(|y| text(terminal, y))
        .collect::<Vec<_>>()
        .join("\n")
}

#[track_caller]
fn assert_has(terminal: &Terminal<TestBackend>, y: u16, needle: &str) {
    let line = text(terminal, y);
    assert!(line.contains(needle), "line {y} lacks {needle:?}: {line:?}");
}

#[track_caller]
fn assert_caps(terminal: &Terminal<TestBackend>, y: u16, left: usize, right: usize) {
    let line = text(terminal, y);
    assert_eq!(
        line.matches(CAP_LEFT).count(),
        left,
        "left caps in {line:?}"
    );
    assert_eq!(
        line.matches(CAP_RIGHT).count(),
        right,
        "right caps in {line:?}"
    );
}

#[track_caller]
fn assert_cell(terminal: &Terminal<TestBackend>, x: u16, y: u16, symbol: &str) {
    let cell = &terminal.backend().buffer()[(x, y)];
    assert_eq!(cell.symbol(), symbol, "cell ({x}, {y})");
}

#[track_caller]
fn assert_ink(terminal: &Terminal<TestBackend>, x: u16, y: u16, color: Color) {
    let cell = &terminal.backend().buffer()[(x, y)];
    assert_eq!(cell.fg, color, "ink ({x}, {y})");
}

#[track_caller]
fn assert_fill(terminal: &Terminal<TestBackend>, x: u16, y: u16, color: Color) {
    let cell = &terminal.backend().buffer()[(x, y)];
    assert_eq!(cell.bg, color, "fill ({x}, {y})");
}
