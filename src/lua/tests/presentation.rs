use super::*;
use ratatui::style::{Modifier, Style};

#[test]
fn styled_label_spans_are_parsed() -> Result<()> {
    let p = Picker::new(
        r#"api.show { rows = { { label = { spans = { { text = "folder", underline = true } } }, activate = function() end }, { label = "file" } } }"#,
    )?;
    assert!(
        p.app.view.rows[0].label.first_line()[0]
            .style
            .add_modifier
            .contains(Modifier::UNDERLINED)
    );
    assert_eq!(
        p.app.view.rows[1].label.first_line()[0].style,
        Style::default()
    );
    Ok(())
}

#[test]
fn styled_panel_lines_are_accepted() -> Result<()> {
    let p = Picker::new(
        r#"api.show { rows = {}, panel = { lines = { { spans = { { text = "hi", bold = true } } } } } }"#,
    )?;
    let Some(text) = p.app.view.panel else {
        panic!("expected text panel");
    };
    assert_eq!(text.as_str(), "hi");
    assert!(
        text.rich.lines[0].spans[0]
            .style
            .add_modifier
            .contains(Modifier::BOLD)
    );
    Ok(())
}

#[test]
fn tick_callback_can_replace_the_view() -> Result<()> {
    let mut p = Picker::new(
        r#"
      local n = 0
      local function view()
        n = n + 1
        api.show {
          tick_ms = 1000,
          tick = view,
          rows = { { label = "tick " .. n } },
        }
      end
      view()
    "#,
    )?;
    assert_eq!(p.app.view.tick_ms, Some(1000));
    assert_eq!(p.app.view.rows[0].label.as_str(), "tick 1");
    p.tick()?;
    assert_eq!(p.app.view.rows[0].label.as_str(), "tick 2");
    Ok(())
}
#[test]
fn chart_handles_a_flat_series() -> Result<()> {
    let p = Picker::new(
        r"api.show { rows = {}, panel = api.chart { values = { 0, 0 }, height = 1 } }",
    )?;
    let Some(text) = p.app.view.panel else {
        panic!("expected chart panel");
    };
    assert_eq!(text.rich.lines.len(), 1);
    Ok(())
}

#[test]
fn chart_builds_block_rows_from_values() -> Result<()> {
    let p = Picker::new(
        r"api.show { rows = {}, panel = api.chart { values = { 0, 5, 10 }, height = 2, width = 3 } }",
    )?;
    let Some(text) = p.app.view.panel else {
        panic!("expected chart panel");
    };
    assert_eq!(text.rich.lines.len(), 2);
    assert!(
        text.rich.lines[1].spans[0].content.contains("██"),
        "the tallest value fills the bottom row: {:?}",
        text.rich.lines[1].spans[0].content
    );
    assert!(
        text.rich.lines[0].spans[0].content.contains("█"),
        "the tallest value reaches the top row: {:?}",
        text.rich.lines[0].spans[0].content
    );
    Ok(())
}

#[test]
fn native_text_preserves_lua_styles_and_empty_lines() -> Result<()> {
    let p = Picker::new(
        r#"
        api.show {
          rows = {{ label = { lines = { {text = "A", style = {
            fg = "ACCENT", bg = "base0A", strikethrough = true, underline = true, underlined = false
          }}, "" } } }},
          preview = "first\r\nlast\n",
        }
    "#,
    )?;
    let label = &p.app.view.rows[0].label;
    let style = label.first_line()[0].style;
    let theme = crate::ui::Theme::load().expect("bundled palette");
    assert_eq!(style.fg, Some(theme.0[13]));
    assert_eq!(style.bg, Some(theme.0[10]));
    assert_eq!(style.add_modifier, Modifier::CROSSED_OUT);
    assert_eq!(label.as_str(), "A\n");
    let panel = p.app.view.panel.expect("declared preview");
    assert_eq!(panel.rich.height(), 3);
    assert_eq!(panel.rich.to_string(), "first\r\nlast\n");
    Ok(())
}
