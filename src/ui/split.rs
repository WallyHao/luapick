use super::{panel, theme::Theme};
use crate::app::model::{App, Layout as Preview};
use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout, Rect},
    style::Style,
    widgets::{Block, Borders},
};

/// Split the body around a one-cell dim rule and render the optional panel.
/// The three horizontal or vertical regions used by a split layout.
#[derive(Clone, Copy, Debug)]
pub(super) struct Split {
    pub options: Rect,
    pub rule: Rect,
    pub panel: Rect,
}

/// Compute the split without rendering. `None` means the body is too small
/// for a split, so the list takes the whole body.
pub(super) fn split_areas(body: Rect, layout: Preview) -> Option<Split> {
    let direction = match layout {
        Preview::Left | Preview::Right if body.width >= 32 => Direction::Horizontal,
        Preview::Above | Preview::Below if body.height >= 6 => Direction::Vertical,
        _ => return None,
    };
    let [a, rule, b] = Layout::new(
        direction,
        [
            Constraint::Fill(1),
            Constraint::Length(1),
            Constraint::Fill(1),
        ],
    )
    .areas(body);
    let (options, panel) = match layout {
        Preview::Left | Preview::Above => (b, a),
        _ => (a, b),
    };
    Some(Split {
        options,
        rule,
        panel,
    })
}

pub(super) fn split(frame: &mut Frame<'_>, app: &mut App, body: Rect, theme: Theme) -> Rect {
    let layout = app.view.layout;
    let Some(split) = split_areas(body, layout) else {
        return body;
    };
    let edge = if matches!(layout, Preview::Left | Preview::Right) {
        Borders::LEFT
    } else {
        Borders::TOP
    };
    frame.render_widget(
        Block::new()
            .borders(edge)
            .border_style(Style::new().fg(theme.0[3])),
        split.rule,
    );
    panel::render(frame, app, split.panel, theme);
    split.options
}
