//! Read a Base16 scheme once. All UI colours use these slots.
use ratatui::style::Color;
use std::sync::LazyLock;

#[derive(Clone, Copy, Debug)]
pub(crate) struct Theme(pub [Color; 16]);

impl Theme {
    pub(crate) fn load() -> Result<Self, String> {
        static THEME: LazyLock<Result<Theme, String>> = LazyLock::new(|| {
            Theme::parse(include_str!("../../config/theme/base16.yaml"))
                .map_err(|e| format!("embedded theme: {e}"))
        });
        THEME.clone()
    }

    pub(crate) fn load_from(path: &std::path::Path) -> Result<Self, String> {
        let source = std::fs::read_to_string(path)
            .map_err(|error| format!("{}: {error}", path.display()))?;
        Self::parse(&source).map_err(|error| format!("{}: {error}", path.display()))
    }

    pub(crate) fn parse(source: &str) -> Result<Self, String> {
        let doc: serde_yaml_ng::Value =
            serde_yaml_ng::from_str(source).map_err(|e| e.to_string())?;
        let palette = doc.get("palette").unwrap_or(&doc);
        let mut colors = [Color::Reset; 16];
        for (i, slot) in colors.iter_mut().enumerate() {
            let key = format!("base{i:02X}");
            let raw = palette
                .get(&key)
                .or_else(|| palette.get(key.to_lowercase()))
                .and_then(serde_yaml_ng::Value::as_str)
                .ok_or_else(|| format!("{key} needs a quoted six-digit RGB colour"))?;
            let hex = raw.strip_prefix('#').unwrap_or(raw);
            if hex.len() != 6 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
                return Err(format!("invalid {key}: {raw}"));
            }
            *slot = format!("#{hex}")
                .parse()
                .map_err(|_| format!("invalid {key}"))?;
        }
        Ok(Self(colors))
    }
}
