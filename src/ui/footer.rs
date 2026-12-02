//! The footer: script identity on the left, marks on the right.

use ratatui::{Frame, layout::Rect, style::Stylize, text::Span};

use super::{
    text::{clip, spaces},
    theme::Theme,
};
use crate::app::model::App;

pub(super) fn footer(frame: &mut Frame<'_>, app: &App, area: Rect, theme: Theme) {
    if area.is_empty() || area.width < 4 {
        return;
    }
    let available = usize::from(area.width);
    let script = if app.script.is_empty() {
        "lua"
    } else {
        app.script.as_str()
    };
    let left = clip(script, available);
    let left_width = Span::raw(left.as_ref()).width();
    let marks = app.marks.len();
    let right = if marks > 0 {
        format!("● {marks} marked")
    } else {
        String::new()
    };
    let right_width = Span::raw(right.as_str()).width();
    let gap = available.saturating_sub(left_width + right_width);

    let mut spans = vec![Span::raw(left).fg(theme.0[4])];
    if right_width > 0 {
        spans.push(Span::raw(spaces(gap)));
        spans.push(Span::raw(right).fg(theme.0[10]));
    }
    frame.render_widget(ratatui::text::Line::from(spans), area);
}
