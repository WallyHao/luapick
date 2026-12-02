//! State shared by the terminal loop and its renderer. Lua owns the callbacks.
use std::collections::{BTreeMap, BTreeSet};

use crate::app::input::Edit;
use crate::app::text::StyledText;

mod actions;
mod focus;
mod navigation;
mod row;
pub(crate) use row::{Action, Field, Row};
#[derive(Clone, Copy, Debug, Default)]
pub(crate) enum Layout {
    #[default]
    Single,
    Right,
    Left,
    Above,
    Below,
}

#[derive(Clone, Copy, Debug)]
pub(crate) enum Op {
    Move(isize),
    Scroll(i16),
    HScroll(i16),
    Search,
    Run,
    Mark,
    Quit,
    Callback,
    Submit,
}

#[derive(Clone, Debug, Default)]
pub(crate) struct View {
    pub generation: u64,
    pub rows: Vec<Row>,
    pub status: String,
    pub cursor: Option<usize>,
    pub panel: Option<StyledText>,
    pub layout: Layout,
    pub keys: BTreeMap<String, Op>,
    pub on_focus: bool,
    pub on_search: bool,
    pub tick_ms: Option<u64>,
}

#[derive(Debug)]
pub(crate) enum Command {
    Show(View),
    Push,
    Back(u64),
    Preview(u64, Option<StyledText>),
    Feedback(Option<u64>, String),
    Edit(u64, usize),
    Script(String),
    Exit(Vec<String>),
}

#[derive(Debug)]
pub(crate) enum Event {
    Focus {
        generation: u64,
        request: u64,
        index: usize,
    },
    Search(u64, String),
    Tick {
        generation: u64,
    },
    Activate {
        generation: u64,
        index: Option<usize>,
        key: Option<String>,
        marks: Vec<usize>,
        values: BTreeMap<String, String>,
    },
}

#[derive(Clone, Debug, Default)]
pub(crate) struct App {
    pub script: String,
    pub view: View,
    pub cursor: Option<usize>,
    pub visible: Vec<usize>,
    pub marks: BTreeSet<usize>,
    pub query: String,
    pub edit: Option<Edit>,
    pub feedback: Option<String>,
    pub scroll: u16,
    pub hscroll: u16,
    pub list_offset: usize,
    pub(crate) focused: Option<usize>,
    pub(crate) preview_pending: bool,
    pub focus_request: u64,
    pub exit: Option<Vec<String>>,
}
