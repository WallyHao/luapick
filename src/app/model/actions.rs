use super::{Action, App, Command, Event, Op};
use std::collections::BTreeMap;

impl App {
    pub(crate) fn apply(&mut self, command: Command, history: &mut Vec<Self>) {
        match command {
            Command::Push => history.push(self.clone()),
            Command::Back(id) => {
                if let Some(mut previous) = history.pop() {
                    previous.view.generation = id;
                    previous.focus_request = self.focus_request.wrapping_add(1);
                    if previous.preview_pending {
                        previous.focused = None;
                    }
                    *self = previous;
                }
            }
            Command::Show(view) => {
                let script = std::mem::take(&mut self.script);
                *self = Self {
                    script,
                    view,
                    focus_request: self.focus_request.wrapping_add(1),
                    ..Self::default()
                };
                self.rank();
                if let Some(index) = self.view.cursor
                    && index < self.view.rows.len()
                    && self.view.rows[index].selectable()
                {
                    self.cursor = Some(index);
                }
            }
            Command::Preview(request, panel) if self.focus_request == request => {
                self.preview_pending = false;
                if let Some(panel) = panel {
                    self.view.panel = Some(panel);
                    self.scroll = 0;
                    self.hscroll = 0;
                }
            }
            Command::Feedback(req, msg) if req.is_none_or(|r| r == self.focus_request) => {
                if req.is_some() {
                    self.preview_pending = false;
                }
                self.feedback = Some(msg);
            }
            Command::Edit(generation, i)
                if generation == self.view.generation
                    && self.cursor == Some(i)
                    && self.edit.is_none() =>
            {
                self.start_field(i);
            }
            Command::Script(name) => self.script = name,
            Command::Exit(lines) => self.exit = Some(lines),
            _ => {}
        }
    }

    pub(crate) fn activate(&mut self, key: Option<String>) -> Option<Event> {
        let mut values = BTreeMap::new();
        let submit = if let Some(k) = &key {
            matches!(self.view.keys.get(k), Some(Op::Submit))
        } else {
            let i = self.cursor?;
            let action = &self.view.rows[i].action;
            if let Action::Result(current) = action {
                let mut selected: Vec<String> = self
                    .marks
                    .iter()
                    .filter_map(|&index| match &self.view.rows[index].action {
                        Action::Result(value) => Some(value.clone()),
                        _ => None,
                    })
                    .collect();
                if selected.is_empty() {
                    selected.push(current.clone());
                }
                self.exit = Some(selected);
                return None;
            }
            if action == &Action::None {
                self.start_field(i);
                return None;
            }
            action == &Action::Submit
        };
        if submit {
            for row in &self.view.rows {
                if let Some(field) = &row.field {
                    if let Some(reason) = field
                        .error
                        .as_deref()
                        .or_else(|| (field.required && row.value.is_empty()).then_some("required"))
                    {
                        self.feedback = Some(format!("{}: {reason}", row.label.as_str()));
                        return None;
                    }
                    values.insert(field.key.clone(), row.value.as_str().to_owned());
                }
            }
        }
        Some(Event::Activate {
            generation: self.view.generation,
            index: self.cursor,
            key,
            marks: self.marks.iter().copied().collect(),
            values,
        })
    }
}
