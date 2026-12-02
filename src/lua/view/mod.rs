//! Lua table schema to the picker's view model.

use crate::app::text::StyledText;
use mlua::{Function, Result, Table, Value};

use super::invalid;
use crate::app::model::{Layout, View};

mod row;
mod style;
mod text;
use row::{operation, row};
use text::{styled_text_from_table, styled_text_from_value};

fn panel_from_table(t: &Table) -> Result<StyledText> {
    if t.get::<Option<String>>("kind")?.is_some() {
        return Err(invalid("panel kind is not supported; use lines"));
    }
    styled_text_from_table(t)
}

pub(super) fn panel_from_value(value: Value) -> Result<StyledText> {
    match value {
        value @ Value::String(_) => styled_text_from_value(value),
        Value::Table(t) => panel_from_table(&t),
        _ => Err(invalid("panel expects text or a panel table")),
    }
}

pub(super) fn layout(t: &Table) -> Result<Layout> {
    Ok(
        match t
            .get::<Option<String>>("layout")?
            .as_deref()
            .unwrap_or("single")
        {
            "single" => Layout::Single,
            "left" => Layout::Left,
            "right" => Layout::Right,
            "above" => Layout::Above,
            "below" => Layout::Below,
            other => return Err(invalid(format!("unknown preview layout {other}"))),
        },
    )
}

pub(super) fn view(t: &Table, keys: &Table, generation: u64) -> Result<View> {
    let layout = layout(t)?;
    let rows_table = t.get::<Table>("rows")?;
    let mut rows = Vec::with_capacity(rows_table.raw_len());
    let mut field_keys = std::collections::HashSet::new();
    for (i, item) in rows_table.sequence_values::<Table>().enumerate() {
        let r = row(&item?).map_err(|e| invalid(format!("row {}: {e}", i + 1)))?;
        if let Some(field) = &r.field
            && (field.key.is_empty() || !field_keys.insert(field.key.clone()))
        {
            return Err(invalid(format!(
                "row {}: field key empty or duplicated",
                i + 1
            )));
        }
        rows.push(r);
    }
    let cursor = match t.get::<Option<usize>>("cursor")? {
        Some(0) => return Err(invalid("cursor is one-based")),
        Some(index) => Some(index - 1),
        None => None,
    };
    let panel = match t.get::<Option<Table>>("panel")? {
        Some(panel) => {
            if t.get::<Option<Value>>("preview")?.is_some() {
                return Err(invalid("use panel or preview, not both"));
            }
            Some(panel_from_table(&panel)?)
        }
        None => t
            .get::<Option<Value>>("preview")?
            .map(panel_from_value)
            .transpose()?,
    };
    let keys = keys
        .pairs::<String, Value>()
        .map(|pair| {
            let (key, value) = pair?;
            Ok((key, operation(value)?))
        })
        .collect::<Result<_>>()?;
    let on_tick = t.get::<Option<Function>>("tick")?.is_some();
    let tick_ms = if on_tick {
        Some(t.get::<Option<u64>>("tick_ms")?.unwrap_or(1000).max(1))
    } else {
        None
    };
    Ok(View {
        generation,
        rows,
        keys,
        layout,
        cursor,
        status: t.get::<Option<String>>("status")?.unwrap_or_default(),
        panel,
        on_focus: t.get::<Option<Function>>("focus")?.is_some(),
        on_search: t.get::<Option<Function>>("search")?.is_some(),
        tick_ms,
    })
}
