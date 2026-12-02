use super::text::clip;
use crate::app::text::StyledText;
use ratatui::{style::Style, text::Span};

/// Build the spans of the first line, clipping at `width` while preserving
/// each span's style. The last visible span may carry an ellipsis.
pub(super) fn spans(text: &StyledText, width: usize, base: Style) -> Vec<Span<'_>> {
    let mut out = Vec::new();
    let mut remaining = width;
    for span in text.first_line() {
        if remaining == 0 {
            break;
        }
        let piece = clip(&span.content, remaining);
        let used = Span::raw(piece.as_ref()).width();
        if used == 0 && piece.is_empty() {
            continue;
        }
        remaining = remaining.saturating_sub(used);
        out.push(Span::styled(piece, base.patch(span.style)));
    }
    out
}
