use super::split;
use crate::app::model::Layout as ViewLayout;
use ratatui::{
    layout::{Constraint, Layout, Margin, Rect},
    widgets::{Block, Borders},
};

/// Terminal and preview dimensions reported to Lua.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Viewport {
    pub width: u16,
    pub height: u16,
    pub preview_width: u16,
    pub preview_height: u16,
}

/// Measures the drawable area without rendering. `preview_width` and
/// `preview_height` are the panel's content cells, excluding its one-cell
/// horizontal padding; they are zero when the current layout has no panel or
/// the body is too small to split.
pub(crate) fn viewport(area: Rect, layout: ViewLayout) -> Viewport {
    let mut viewport = Viewport {
        width: area.width,
        height: area.height,
        ..Viewport::default()
    };
    let Some(areas) = frame_areas(area) else {
        return viewport;
    };
    let [_, _, body, _] = body_areas(areas.content);
    let Some(split) = split::split_areas(body, layout) else {
        return viewport;
    };
    viewport.preview_width = split.panel.width.saturating_sub(2);
    viewport.preview_height = split.panel.height;
    viewport
}

#[derive(Clone, Copy, Debug)]
pub(super) struct FrameAreas {
    pub(super) card: Rect,
    pub(super) inner: Rect,
    pub(super) content: Rect,
}

/// Compute the card, its bordered interior, and the horizontally padded
/// content area. Kept pure so the size API and the renderer share geometry.
pub(super) fn frame_areas(area: Rect) -> Option<FrameAreas> {
    let card = card_area(area);
    let inner = Block::new().borders(Borders::ALL).inner(card);
    let content = inner.inner(Margin::new(1, 0));
    if content.is_empty() {
        return None;
    }
    Some(FrameAreas {
        card,
        inner,
        content,
    })
}

/// The prompt, spacer, body, and footer share one vertical layout, so the
/// renderer and the size API cannot drift apart.
pub(super) fn body_areas(content: Rect) -> [Rect; 4] {
    Layout::vertical([
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Min(0),
        Constraint::Length(1),
    ])
    .areas(content)
}

/// The floating card: one cell of desktop where the terminal allows it, and a
/// full-bleed card on tiny screens so the content keeps every cell it can.
fn card_area(area: Rect) -> Rect {
    let inset_x = u16::from(area.width >= 40);
    let inset_y = u16::from(area.height >= 12);
    area.inner(Margin::new(inset_x, inset_y))
}
