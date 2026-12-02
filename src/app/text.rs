//! Keep the searchable string alongside Ratatui's styled lines.
use ratatui::text::{Line, Span, Text};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct StyledText {
    plain: String,
    pub rich: Text<'static>,
}

impl StyledText {
    pub(crate) fn plain(text: impl Into<String>) -> Self {
        let plain = text.into();
        // split preserves trailing empty lines and literal carriage returns.
        let rich = plain
            .split('\n')
            .map(|s| Line::from(Span::raw(s.to_owned())))
            .collect();
        Self { plain, rich }
    }

    pub(crate) fn from_lines(rich: Text<'static>) -> Self {
        Self {
            plain: rich.to_string(),
            rich,
        }
    }

    pub(crate) fn as_str(&self) -> &str {
        &self.plain
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.plain.is_empty()
    }

    pub(crate) fn first_line(&self) -> &[Span<'static>] {
        self.rich.lines.first().map_or(&[], |line| &line.spans)
    }
}

impl From<&str> for StyledText {
    fn from(text: &str) -> Self {
        Self::plain(text)
    }
}
