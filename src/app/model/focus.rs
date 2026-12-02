use super::{App, Event};

impl App {
    pub(crate) fn focus_event(&mut self) -> Option<Event> {
        if self.focused == self.cursor {
            return None;
        }
        self.focused = self.cursor;
        self.focus_request = self.focus_request.wrapping_add(1);
        self.preview_pending = self.view.on_focus && self.cursor.is_some();
        if !self.preview_pending {
            return None;
        }
        self.scroll = 0;
        self.hscroll = 0;
        Some(Event::Focus {
            generation: self.view.generation,
            request: self.focus_request,
            index: self.cursor?,
        })
    }
}
