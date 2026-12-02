use crate::app::text::StyledText;

#[derive(Clone, Debug, Default)]
pub(crate) struct Field {
    pub key: String,
    pub required: bool,
    pub secret: bool,
    pub error: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) enum Action {
    #[default]
    None,
    Call,
    Submit,
    Result(String),
}

#[derive(Clone, Debug, Default)]
pub(crate) struct Row {
    pub label: StyledText,
    pub value: StyledText,
    pub field: Option<Field>,
    pub action: Action,
}

impl Row {
    pub(crate) fn selectable(&self) -> bool {
        self.field.is_some() || self.action != Action::None
    }

    pub(crate) fn secret(&self) -> bool {
        self.field.as_ref().is_some_and(|f| f.secret)
    }

    /// Ranks the row against an already lowercased `query`.
    ///
    /// Higher tuples sort first: exact label 6, label prefix 5, label
    /// substring 4, value matches 3..=1, a miss 0. Substring hits prefer the
    /// earliest offset through the inverted position in the second element.
    pub(super) fn score(&self, query: &str) -> (u8, usize) {
        let label = score_text(self.label.as_str(), query, 4);
        if self.secret() {
            label
        } else {
            label.max(score_text(self.value.as_str(), query, 1))
        }
    }
}

/// ASCII rows can search in place. Unicode case folding may change the byte length.
fn score_text(text: &str, query: &str, base: u8) -> (u8, usize) {
    let (offset, len) = if text.is_ascii() && !query.is_empty() {
        let offset = text
            .as_bytes()
            .windows(query.len())
            .position(|window| window.eq_ignore_ascii_case(query.as_bytes()));
        (offset, text.len())
    } else {
        let lowered = text.to_lowercase();
        (lowered.find(query), lowered.len())
    };
    match offset {
        Some(0) if len == query.len() => (base + 2, 0),
        Some(0) => (base + 1, 0),
        Some(index) => (base, usize::MAX - index),
        None => (0, 0),
    }
}

#[cfg(test)]
mod tests;
