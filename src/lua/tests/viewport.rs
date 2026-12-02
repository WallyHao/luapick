use super::*;

#[test]
fn size_tracks_layout_and_reports_preview_cells() -> Result<()> {
    let mut p = Picker::new("api.show { rows = {} }")?;
    *p.viewport.lock().expect("viewport") = Viewport {
        width: 100,
        height: 30,
        ..Viewport::default()
    };
    p.lua
        .load(
            r#"
            api.show {
              layout = "right",
              keys = { Enter = "run" },
              rows = { { label = "size", activate = function()
                local s = api.size()
                api.exit({
                  tostring(s.width), tostring(s.height),
                  tostring(s.preview_width), tostring(s.preview_height),
                })
              end } },
            }
        "#,
        )
        .exec()?;
    p.drain();
    assert_eq!(
        *p.viewport.lock().expect("viewport"),
        Viewport {
            width: 100,
            height: 30,
            preview_width: 44,
            preview_height: 23,
        }
    );
    p.press(KeyCode::Enter)?;
    assert_eq!(
        p.app.exit,
        Some(vec![
            "100".to_owned(),
            "30".to_owned(),
            "44".to_owned(),
            "23".to_owned()
        ])
    );
    Ok(())
}

#[test]
fn horizontal_scroll_operation_moves_the_offset() -> Result<()> {
    let mut p = Picker::new(
        r#"api.show { keys = { L = api.hscroll(3) }, rows = { { label = "wide" } } }"#,
    )?;
    p.press(KeyCode::Char('L'))?;
    assert_eq!(p.app.hscroll, 3);
    p.press(KeyCode::Char('L'))?;
    assert_eq!(p.app.hscroll, 6);
    Ok(())
}
