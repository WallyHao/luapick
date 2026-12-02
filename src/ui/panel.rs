//! Rich-text panel rendering.

use ratatui::{
    Frame,
    layout::{Margin, Rect},
    widgets::Paragraph,
};

use crate::app::model::App;
use crate::ui::{chrome, theme::Theme};

pub(super) fn render(frame: &mut Frame<'_>, app: &mut App, area: Rect, theme: Theme) {
    let Some(source) = &app.view.panel else {
        return;
    };
    let (scroll, hscroll) = (&mut app.scroll, &mut app.hscroll);
    if area.is_empty() {
        return;
    }
    chrome::paint(frame, area, theme.0[5], theme.0[1]);
    if source.is_empty() {
        return;
    }
    let content = area.inner(Margin::new(1, 0));
    if content.is_empty() {
        return;
    }
    let text = &source.rich;
    let max_width = text.width().saturating_sub(usize::from(content.width));
    let max_height = text.height().saturating_sub(usize::from(content.height));
    *scroll = (*scroll).min(u16::try_from(max_height).unwrap_or(u16::MAX));
    *hscroll = (*hscroll).min(u16::try_from(max_width).unwrap_or(u16::MAX));
    let start = usize::from(*scroll);
    let end = (start + usize::from(content.height)).min(text.height());
    let paragraph = Paragraph::new(&text.lines[start..end]).scroll((0, *hscroll));
    frame.render_widget(paragraph, content);
}
