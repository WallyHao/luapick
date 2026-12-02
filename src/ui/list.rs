use super::{row::row_line, split::split, theme::Theme};
use crate::app::model::App;
use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Layout, Rect},
    style::Style,
    widgets::{List, ListState, Paragraph, Scrollbar, ScrollbarOrientation, ScrollbarState},
};

/// The borderless result list, optionally split against the preview.
pub(super) fn results(
    frame: &mut Frame<'_>,
    app: &mut App,
    body: Rect,
    theme: Theme,
    position: Option<usize>,
) {
    let options = split(frame, app, body, theme);
    if options.is_empty() {
        return;
    }
    if app.visible.is_empty() {
        frame.render_widget(
            Paragraph::new("No items")
                .alignment(Alignment::Center)
                .style(Style::new().fg(theme.0[4])),
            options,
        );
        return;
    }

    let scrollable = app.visible.len() > usize::from(options.height);
    let (list_area, scroll_area) = if scrollable {
        let [list_area, scroll_area] =
            Layout::horizontal([Constraint::Min(0), Constraint::Length(1)]).areas(options);
        (list_area, Some(scroll_area))
    } else {
        (options, None)
    };
    let mut list = ListState::default().with_offset(app.list_offset);
    list.select(position);
    let width = usize::from(list_area.width);
    let index_digits =
        (usize::try_from(app.visible.len().ilog10()).expect("digit count fits usize") + 1).max(2);
    let lines = app
        .visible
        .iter()
        .enumerate()
        .map(|(slot, &index)| row_line(app, index, slot, index_digits, width, theme));
    frame.render_stateful_widget(List::new(lines), list_area, &mut list);
    app.list_offset = list.offset();
    if let Some(area) = scroll_area {
        let mut state = ScrollbarState::new(app.visible.len()).position(position.unwrap_or(0));
        frame.render_stateful_widget(
            Scrollbar::new(ScrollbarOrientation::VerticalRight)
                .begin_symbol(Some("^"))
                .end_symbol(Some("v"))
                .track_symbol(Some("║"))
                .thumb_symbol("█")
                .begin_style(Style::new().fg(theme.0[4]))
                .end_style(Style::new().fg(theme.0[4]))
                .track_style(Style::new().fg(theme.0[3]))
                .thumb_style(Style::new().fg(theme.0[10])),
            area,
            &mut state,
        );
    }
}
