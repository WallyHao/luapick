//! The telescope-inspired look: one floating rounded card over a quiet desktop.

mod breadcrumb;
mod chrome;
mod footer;
mod geometry;
mod header;
mod list;
mod panel;
mod row;
mod split;
mod style;
#[cfg(test)]
mod tests;
mod text;
mod theme;
pub(crate) use geometry::{Viewport, viewport};
use geometry::{body_areas, frame_areas};

pub(crate) use theme::Theme;

use ratatui::{
    Frame,
    style::Style,
    widgets::{Block, BorderType, Borders},
};

use crate::app::model::App;

const CAP_LEFT: &str = "\u{e0b6}";
const CAP_RIGHT: &str = "\u{e0b4}";

pub(crate) fn draw(frame: &mut Frame<'_>, app: &mut App, theme: Theme) {
    let area = frame.area();
    chrome::paint(frame, area, theme.0[5], theme.0[0]);

    let Some(areas) = frame_areas(area) else {
        return;
    };
    let block = Block::new()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::new().fg(theme.0[3]))
        .style(Style::new().bg(theme.0[1]));
    frame.render_widget(block, areas.card);
    chrome::paint(frame, areas.inner, theme.0[5], theme.0[1]);

    let [prompt_area, _, body_area, footer_area] = body_areas(areas.content);
    let position = chrome::position(app);
    header::prompt(frame, app, position, prompt_area, theme);
    list::results(frame, app, body_area, theme, position);
    footer::footer(frame, app, footer_area, theme);
}
