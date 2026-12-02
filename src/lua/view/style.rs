use mlua::{Result, Table};
use ratatui::{
    style::{Color, Modifier, Style},
    text::Span,
};

use super::invalid;
use crate::ui::Theme;

fn color(name: &str) -> Result<Color> {
    let lower = name.to_ascii_lowercase();
    let slot = match lower.as_str() {
        "text" => 5,
        "muted" => 4,
        "accent" | "selection" => 13,
        "success" => 11,
        "warning" => 10,
        "danger" => 8,
        "background" => 0,
        "card" => 1,
        _ => lower
            .strip_prefix("base")
            .and_then(|hex| usize::from_str_radix(hex, 16).ok())
            .filter(|&slot| slot < 16)
            .ok_or_else(|| invalid(format!("unknown colour role {name}")))?,
    };
    Ok(Theme::load().map_err(invalid)?.0[slot])
}

pub(super) fn span_from_table(t: &Table) -> Result<Span<'static>> {
    let text: String = t.get("text")?;
    let nested: Option<Table> = t.get("style")?;
    let t = nested.as_ref().unwrap_or(t);
    let mut style = Style::new();
    for (key, alias, modifier) in [
        ("bold", None, Modifier::BOLD),
        ("dim", None, Modifier::DIM),
        ("italic", None, Modifier::ITALIC),
        ("reversed", None, Modifier::REVERSED),
        ("underlined", Some("underline"), Modifier::UNDERLINED),
        ("crossed_out", Some("strikethrough"), Modifier::CROSSED_OUT),
    ] {
        let flag = t.get::<Option<bool>>(key)?;
        let alias = alias
            .map(|key| t.get::<Option<bool>>(key))
            .transpose()?
            .flatten();
        style
            .add_modifier
            .set(modifier, flag.or(alias).unwrap_or(false));
    }
    style.fg = t
        .get::<Option<String>>("fg")?
        .as_deref()
        .map(color)
        .transpose()?;
    style.bg = t
        .get::<Option<String>>("bg")?
        .as_deref()
        .map(color)
        .transpose()?;
    Ok(Span::styled(text, style))
}
