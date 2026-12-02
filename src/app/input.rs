//! The bottom bar owns a draft until it is committed or cancelled.
use crossterm::event::{Event as TermEvent, KeyCode, KeyEvent, KeyModifiers};
use tui_input::{Input, backend::crossterm::EventHandler};

use crate::app::model::{App, Event, Op};
use crate::app::text::StyledText;

#[derive(Clone, Debug)]
pub(crate) struct Edit {
    pub field: Option<usize>,
    pub input: Input,
    original: String,
}

impl Edit {
    fn new(field: Option<usize>, value: &str) -> Self {
        Self {
            field,
            input: Input::from(value),
            original: value.to_owned(),
        }
    }
}

fn key_name(code: KeyCode, modifiers: KeyModifiers) -> String {
    match (code, modifiers.is_empty()) {
        (KeyCode::Enter, true) => "Enter".to_owned(),
        (KeyCode::Enter, false) => format!("{modifiers}+Enter"),
        (_, true) => code.to_string(),
        (_, false) => format!("{modifiers}+{code}"),
    }
}

impl App {
    pub(crate) fn start_field(&mut self, index: usize) {
        let row = &self.view.rows[index];
        if row.field.is_some() {
            self.edit = Some(Edit::new(Some(index), row.value.as_str()));
        }
    }

    pub(crate) fn key(&mut self, key: KeyEvent) -> Option<Event> {
        if key.code == KeyCode::Char('c') && key.modifiers.contains(KeyModifiers::CONTROL) {
            self.exit = Some(Vec::new());
            return None;
        }
        if self.edit.is_some() {
            return self.edit_key(key);
        }
        self.feedback = None;
        let mut modifiers = key.modifiers;
        if matches!(key.code, KeyCode::Char(_)) {
            modifiers.remove(KeyModifiers::SHIFT);
        }
        let name = key_name(key.code, modifiers);
        match *self.view.keys.get(&name)? {
            Op::Move(n) => self.move_by(n),
            Op::Scroll(n) => self.scroll = self.scroll.saturating_add_signed(n),
            Op::HScroll(n) => self.hscroll = self.hscroll.saturating_add_signed(n),
            Op::Search => self.edit = Some(Edit::new(None, &self.query)),
            Op::Run => return self.activate(None),
            Op::Callback | Op::Submit => return self.activate(Some(name)),
            Op::Mark => {
                if let Some(i) = self.cursor
                    && self.view.rows[i].field.is_none()
                    && !self.marks.remove(&i)
                {
                    self.marks.insert(i);
                }
            }
            Op::Quit => self.exit = Some(Vec::new()),
        }
        None
    }

    fn edit_key(&mut self, key: KeyEvent) -> Option<Event> {
        let mut changed = false;
        match key.code {
            KeyCode::Enter | KeyCode::Esc | KeyCode::Up | KeyCode::Down | KeyCode::Tab => {
                let edit = self.edit.take()?;
                if let Some(i) = edit.field {
                    if key.code != KeyCode::Esc {
                        let row = &mut self.view.rows[i];
                        if row.value.as_str() != edit.input.value() {
                            row.value = StyledText::plain(edit.input.value());
                            if let Some(field) = &mut row.field {
                                field.error = None;
                            }
                        }
                        self.rank();
                    }
                } else if key.code == KeyCode::Esc && self.query != edit.original {
                    self.query = edit.original;
                    changed = true;
                }
                match key.code {
                    KeyCode::Up => self.move_by(-1),
                    KeyCode::Down | KeyCode::Tab => self.move_by(1),
                    _ => {}
                }
            }
            _ => {
                let edit = self.edit.as_mut()?;
                edit.input.handle_event(&TermEvent::Key(key));
                if edit.field.is_none() {
                    let value = edit.input.value();
                    // The draft already lives in `edit.input`, so compare
                    // against it instead of cloning the query up front.
                    if self.query.as_str() != value {
                        self.query.clear();
                        self.query.push_str(value);
                        changed = true;
                    }
                }
            }
        }
        if changed {
            self.rank();
            if self.view.on_search {
                return Some(Event::Search(self.view.generation, self.query.clone()));
            }
        }
        None
    }
}
