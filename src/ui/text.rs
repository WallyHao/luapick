//! Small terminal-width helpers shared by the UI.

use std::borrow::Cow;

use ratatui::text::Span;

/// Take whole characters until their terminal width would exceed `max`.
/// Returns the input unchanged when it already fits, borrowing it instead of
/// allocating a copy on every frame.
pub(super) fn clip(text: &str, max: usize) -> Cow<'_, str> {
    if Span::raw(text).width() <= max {
        return Cow::Borrowed(text);
    }
    if max == 0 {
        return Cow::Borrowed("");
    }
    let mut out = String::new();
    let mut used = 0;
    let mut buf = [0_u8; 4];
    for ch in text.chars() {
        let encoded: &str = ch.encode_utf8(&mut buf);
        let width = Span::raw(encoded).width();
        if used + width > max.saturating_sub(1) {
            break;
        }
        out.push(ch);
        used += width;
    }
    out.push('…');
    Cow::Owned(out)
}

/// A run of spaces for padding between spans. Short gaps borrow a fixed table
/// so UI rows do not heap-allocate padding on every frame.
pub(super) fn spaces(width: usize) -> Cow<'static, str> {
    static PAD: [u8; 256] = [b' '; 256];
    if width <= PAD.len() {
        Cow::Borrowed(std::str::from_utf8(&PAD[..width]).unwrap_or_default())
    } else {
        Cow::Owned(" ".repeat(width))
    }
}
