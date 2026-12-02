use super::{invalid, style::span_from_table};
use crate::app::text::StyledText;
use mlua::{Result, Table, Value};
use ratatui::text::{Line, Span, Text};

fn span_from_value(value: Value) -> Result<Span<'static>> {
    match value {
        Value::String(text) => Ok(Span::raw(text.to_str()?.to_string())),
        Value::Table(table) => span_from_table(&table),
        _ => Err(invalid("span expects text or a table")),
    }
}

fn line_from_table(t: &Table) -> Result<Line<'static>> {
    if let Some(spans) = t.get::<Option<Table>>("spans")? {
        let spans = spans
            .sequence_values::<Value>()
            .map(|value| value.and_then(span_from_value))
            .collect::<Result<Vec<_>>>()?;
        return Ok(Line::from(spans));
    }
    if t.get::<Option<String>>("text")?.is_some() {
        return Ok(Line::from(span_from_table(t)?));
    }
    Err(invalid("line expects text or spans"))
}

fn line_from_value(value: Value) -> Result<Line<'static>> {
    match value {
        value @ Value::String(_) => Ok(Line::from(span_from_value(value)?)),
        Value::Table(table) => line_from_table(&table),
        _ => Err(invalid("line expects text or a table")),
    }
}

pub(super) fn styled_text_from_table(t: &Table) -> Result<StyledText> {
    if let Some(lines) = t.get::<Option<Table>>("lines")? {
        let lines = lines
            .sequence_values::<Value>()
            .map(|value| value.and_then(line_from_value))
            .collect::<Result<Vec<_>>>()?;
        return Ok(StyledText::from_lines(Text::from(lines)));
    }
    if t.contains_key("spans")? || t.contains_key("text")? {
        return Ok(StyledText::from_lines(Text::from(line_from_table(t)?)));
    }
    Err(invalid("text expects a string, spans or lines"))
}

pub(super) fn styled_text_from_value(value: Value) -> Result<StyledText> {
    match value {
        Value::String(text) => Ok(StyledText::plain(text.to_str()?.to_string())),
        Value::Table(table) => styled_text_from_table(&table),
        _ => Err(invalid("text expects a string or a table")),
    }
}
