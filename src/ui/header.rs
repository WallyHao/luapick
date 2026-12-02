//! The prompt line: mode rail, query or editor, and position counter.

use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::Stylize,
    text::Span,
};

use super::breadcrumb;
use super::chrome;
use super::text::clip;
use super::theme::Theme;
use crate::app::model::App;

/// Prompt first: a mode rail, the query or status, then a right-aligned
/// position counter with a one-cell right margin.
pub(super) fn prompt(
    frame: &mut Frame<'_>,
    app: &App,
    position: Option<usize>,
    area: Rect,
    theme: Theme,
) {
    if area.is_empty() {
        return;
    }
    let (label, fill) = match &app.edit {
        Some(edit) if edit.field.is_some() => ("EDIT", theme.0[11]),
        Some(_) => ("FIND", theme.0[10]),
        None if app.feedback.is_some() => ("MSG", theme.0[8]),
        None => ("NAV", theme.0[7]),
    };
    let badge = Span::raw(label).fg(fill).bold().underlined();
    let badge_width = u16::try_from(badge.width()).unwrap_or(u16::MAX);

    let count_text = position.map_or_else(String::new, |row| {
        format!("{} / {}", row + 1, app.visible.len())
    });
    let count_width = u16::try_from(Span::raw(count_text.as_str()).width()).unwrap_or(u16::MAX);
    let show_count = !count_text.is_empty()
        && area.width >= badge_width.saturating_add(count_width).saturating_add(10);
    let [badge_area, _, text_area, _, counter, _] = Layout::horizontal([
        Constraint::Length(badge_width),
        Constraint::Length(2),
        Constraint::Min(0),
        Constraint::Length(1),
        Constraint::Length(if show_count { count_width } else { 0 }),
        Constraint::Length(1),
    ])
    .areas(area);
    frame.render_widget(badge, badge_area);

    if !chrome::editor(frame, text_area, app, theme) {
        let width = usize::from(text_area.width);
        if app.query.is_empty() {
            frame.render_widget(
                breadcrumb::line(chrome::status(app), width, theme),
                text_area,
            );
        } else {
            let query = clip(app.query.as_str(), width);
            frame.render_widget(Span::raw(query).fg(theme.0[6]), text_area);
        }
    }
    if show_count {
        frame.render_widget(Span::raw(count_text).fg(theme.0[4]), counter);
    }
}
