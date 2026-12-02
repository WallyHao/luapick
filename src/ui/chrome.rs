//! Presentation helpers for the core screen.

use std::borrow::Cow;

use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::{Color, Style, Stylize},
    text::Span,
    widgets::Paragraph,
};

use super::Theme;
use crate::app::model::{App, Row};

pub(crate) fn position(app: &App) -> Option<usize> {
    let cursor = app.cursor?;
    app.visible.iter().position(|&row| row == cursor)
}

pub(crate) fn status(app: &App) -> &str {
    app.feedback
        .as_deref()
        .unwrap_or(&app.view.status)
        .lines()
        .next()
        .unwrap_or_default()
}

/// Fill an area with the frame colours so the look does not depend on the terminal palette.
pub(crate) fn paint(frame: &mut Frame<'_>, area: Rect, fg: Color, bg: Color) {
    if area.is_empty() {
        return;
    }
    frame
        .buffer_mut()
        .set_style(area, Style::new().fg(fg).bg(bg));
}

/// Draw the active editor in `area` and place the terminal cursor inside it.
/// Returns false when nothing is being edited.
pub(crate) fn editor(frame: &mut Frame<'_>, area: Rect, app: &App, theme: Theme) -> bool {
    let Some(edit) = &app.edit else {
        return false;
    };
    if area.is_empty() {
        return true;
    }
    paint(frame, area, theme.0[6], theme.0[1]);
    let field = edit.field.map(|i| &app.view.rows[i]);
    let prompt = field.map(|row| format!("{} ", row.label.as_str()));
    let prompt_width = match prompt.as_deref() {
        Some(prompt) => u16::try_from(Span::raw(prompt).width()).unwrap_or(u16::MAX),
        None => 0,
    };
    let [label, text] = Layout::horizontal([
        Constraint::Length(if prompt_width.saturating_add(4) <= area.width {
            prompt_width
        } else {
            0
        }),
        Constraint::Min(1),
    ])
    .areas(area);
    if !label.is_empty()
        && let Some(prompt) = prompt
    {
        frame.render_widget(Span::raw(prompt).fg(theme.0[10]), label);
    }
    let width = usize::from(text.width).saturating_sub(1);
    let (value, cursor, offset) = if field.is_some_and(Row::secret) {
        let cursor = edit.input.cursor();
        (
            Cow::Owned("•".repeat(edit.input.value().chars().count())),
            cursor,
            cursor.saturating_sub(width),
        )
    } else {
        (
            Cow::Borrowed(edit.input.value()),
            edit.input.visual_cursor(),
            edit.input.visual_scroll(width),
        )
    };
    frame.render_widget(
        Paragraph::new(value).scroll((0, u16::try_from(offset).unwrap_or(u16::MAX))),
        text,
    );
    if !text.is_empty() {
        let column = u16::try_from(cursor.saturating_sub(offset).min(width)).unwrap_or(0);
        frame.set_cursor_position((
            text.x
                .saturating_add(column)
                .min(text.right().saturating_sub(1)),
            text.y,
        ));
    }
    true
}
