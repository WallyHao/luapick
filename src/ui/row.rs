use super::{CAP_LEFT, CAP_RIGHT, style, text::spaces, theme::Theme};
use crate::app::model::{Action, App};
use ratatui::{
    style::{Style, Stylize},
    text::{Line, Span},
};
use std::borrow::Cow;

/// One row is a prefix, a fitted label/value body, and an optional capsule
/// close. Focused rows use a numbered white index capsule and a teal content
/// capsule; every other row uses a flat number and mark prefix.
pub(super) fn row_line(
    app: &App,
    index: usize,
    position: usize,
    digits: usize,
    width: usize,
    theme: Theme,
) -> Line<'_> {
    let row = &app.view.rows[index];
    let cursor = app.cursor == Some(index);
    let marked = app.marks.contains(&index);
    let value: Cow<'_, str> = if row.secret() {
        Cow::Owned("•".repeat(row.value.as_str().chars().count()))
    } else {
        Cow::Borrowed(row.value.as_str())
    };
    let index_width = if cursor { digits + 2 } else { 0 };
    let inner = width.saturating_sub(index_width + 3);
    let focused = cursor && inner >= 4;
    let content_fill = theme.0[13];
    let fill = focused.then_some(content_fill);

    let mut line = Vec::with_capacity(9);
    let (limit, used) = if focused {
        let index_text = format!(" {:0digits$} ", position + 1);
        let index_fill = theme.0[7];
        line.push(Span::raw(CAP_LEFT).fg(index_fill));
        line.push(Span::raw(index_text).fg(theme.0[0]).bg(index_fill).bold());
        line.push(Span::raw(CAP_RIGHT).fg(index_fill).bg(content_fill));
        line.push(Span::raw(" ").bg(content_fill));
        let mark_width = if marked {
            line.push(Span::raw("● ").fg(theme.0[0]).bg(content_fill));
            2
        } else {
            0
        };
        (inner, 1 + mark_width)
    } else {
        let number_text = format!("{:0digits$} ", position + 1);
        let prefix = Span::raw(number_text.as_str()).width() + 2;
        line.push(Span::raw(number_text).fg(theme.0[4]));
        line.push(Span::raw(if marked { "●" } else { " " }).fg(theme.0[10]));
        line.push(Span::raw(" "));
        (width.saturating_sub(1), prefix)
    };

    let (label_width, value_width) = fit(
        row.label.as_str(),
        value.as_ref(),
        limit.saturating_sub(used),
    );
    let label_style = if focused {
        Style::new().fg(theme.0[0]).bg(content_fill).bold()
    } else if cursor {
        Style::new().fg(theme.0[5])
    } else if !row.selectable() {
        Style::new().fg(theme.0[4]).italic()
    } else if row.action == Action::Submit {
        Style::new().fg(theme.0[11]).bold()
    } else {
        Style::new().fg(theme.0[5])
    };
    line.extend(style::spans(&row.label, label_width, label_style));

    if let Some(value_width) = value_width {
        let gap = limit.saturating_sub(used + label_width + value_width);
        if gap > 0 {
            let mut gap = Span::raw(spaces(gap));
            if let Some(fill) = fill {
                gap = gap.bg(fill);
            }
            line.push(gap);
        }
        let value_style = if focused {
            Style::new().fg(theme.0[0]).bg(content_fill).bold()
        } else {
            Style::new().fg(theme.0[4])
        };
        if row.secret() {
            line.push(Span::styled(value.into_owned(), value_style));
        } else {
            line.extend(style::spans(&row.value, value_width, value_style));
        }
    } else if let Some(fill) = fill {
        let gap = limit.saturating_sub(used + label_width);
        if gap > 0 {
            line.push(Span::raw(spaces(gap)).bg(fill));
        }
    }

    if focused {
        line.push(Span::raw(CAP_RIGHT).fg(content_fill));
    }
    Line::from(line)
}

/// Fit a label and an optional value into `width`. The value is kept only when
/// a one-cell gap remains; otherwise the label is clipped to the width.
fn fit(label: &str, value: &str, width: usize) -> (usize, Option<usize>) {
    let label_width = Span::raw(label).width();
    let value_width = Span::raw(value).width();
    if !value.is_empty() && label_width + value_width < width {
        (label_width, Some(value_width))
    } else {
        (width.min(label_width), None)
    }
}
