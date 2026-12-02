use super::{invalid, text::styled_text_from_value};
use crate::app::model::{Action, Field, Op, Row};
use crate::app::text::StyledText;
use mlua::{Function, Result, Table, Value};

pub(super) fn operation(value: Value) -> Result<Op> {
    match value {
        Value::Function(_) => Ok(Op::Callback),
        Value::String(name) => match name.to_str()?.as_ref() {
            "run" => Ok(Op::Run),
            "mark" => Ok(Op::Mark),
            "search" => Ok(Op::Search),
            "quit" => Ok(Op::Quit),
            name => Err(invalid(format!("unknown operation {name}"))),
        },
        Value::Table(t) if t.get::<Function>("submit").is_ok() => Ok(Op::Submit),
        Value::Table(t) => {
            if let Some(n) = t.get::<Option<isize>>("move")? {
                Ok(Op::Move(n))
            } else if let Some(n) = t.get::<Option<i16>>("hscroll")? {
                Ok(Op::HScroll(n))
            } else {
                Ok(Op::Scroll(t.get("scroll")?))
            }
        }
        _ => Err(invalid("expected a key operation or function")),
    }
}

pub(super) fn row(t: &Table) -> Result<Row> {
    let field = t
        .get::<Option<Table>>("field")?
        .map(|f| -> Result<Field> {
            Ok(Field {
                key: f.get("key")?,
                required: f.get("required")?,
                secret: f.get("secret")?,
                error: f.get("error")?,
            })
        })
        .transpose()?;
    let action = match t.get::<Value>("activate")? {
        Value::Nil if field.is_none() => match t.get::<Value>("result")? {
            Value::Nil => Action::None,
            Value::String(value) => Action::Result(value.to_str()?.to_owned()),
            _ => return Err(invalid("result expects a string")),
        },
        Value::Nil => Action::None,
        Value::Function(_) => Action::Call,
        Value::Table(t) if t.get::<Function>("submit").is_ok() => Action::Submit,
        _ => return Err(invalid("activate expects a function or api.submit(fn)")),
    };
    let label = styled_text_from_value(t.get::<Value>("label")?)?;
    let value = match t.get::<Option<Value>>("value")? {
        Some(value) => styled_text_from_value(value)?,
        None => StyledText::default(),
    };
    Ok(Row {
        label,
        value,
        field,
        action,
    })
}
