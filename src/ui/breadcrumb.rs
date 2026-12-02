//! Right-biased, colour-graded breadcrumb for the header.

use ratatui::{
    style::{Style, Stylize},
    text::{Line, Span},
};

use super::{text::clip, theme::Theme};

const SEPARATOR: &str = " › ";
const CUT: &str = "… › ";

/// Render a path or status string as a coloured breadcrumb. Both `/` and the
/// host status separator `·` create hierarchy levels.
pub(super) fn line(text: &str, max: usize, theme: Theme) -> Line<'_> {
    let mut selected = Vec::new();
    let mut used = 0;
    let mut dropped = false;
    let parts = text
        .split(['/', '·'])
        .map(str::trim)
        .filter(|part| !part.is_empty());
    for part in parts.rev() {
        let extra = Span::raw(part).width()
            + if selected.is_empty() {
                0
            } else {
                Span::raw(SEPARATOR).width()
            };
        if used + extra > max {
            dropped = true;
            break;
        }
        used += extra;
        selected.push(part);
    }
    if selected.is_empty() {
        return Line::from(Span::raw(clip(text, max)).fg(theme.0[5]));
    }
    selected.reverse();

    let cut_width = Span::raw(CUT).width();
    let show_cut = dropped && used + cut_width <= max;
    let depth = selected.len();
    let mut spans = Vec::with_capacity(depth * 2 + 1);
    if show_cut {
        spans.push(Span::raw(CUT).fg(theme.0[4]));
    }
    for (i, part) in selected.into_iter().enumerate() {
        if i > 0 {
            spans.push(Span::raw(SEPARATOR).fg(theme.0[3]));
        }
        let distance = depth - i - 1;
        let style = if depth == 1 {
            Style::new().fg(theme.0[5])
        } else {
            match distance {
                0 => Style::new().fg(theme.0[13]).bold(),
                1 => Style::new().fg(theme.0[5]),
                _ => Style::new().fg(theme.0[4]),
            }
        };
        spans.push(Span::styled(part, style));
    }
    Line::from(spans)
}
