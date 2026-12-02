use super::*;

#[test]
fn nested_back_restores_query_marks_cursor_and_scroll() -> Result<()> {
    let mut p = Picker::new(
        r#"
        api.show {
          keys = { Tab = "mark", Enter = "run" },
          rows = {{label="A",result="a"}, {label="Beta",result="b"}},
          focus = function(row) return row.label end,
        }
    "#,
    )?;
    for key in [
        KeyCode::Char('/'),
        KeyCode::Char('b'),
        KeyCode::Enter,
        KeyCode::Tab,
    ] {
        p.press(key)?;
    }
    let focus = p.app.focus_event().expect("first preview");
    dispatch(&p.lua, &p.handler, focus, &p.tx)?;
    p.drain();
    p.app.list_offset = 1;
    p.app.hscroll = 3;
    let old_id = p.app.view.generation;
    p.press(KeyCode::Char('?'))?;
    p.lua
        .load("api.push(); api.show {status='nested', rows={}}")
        .exec()?;
    p.drain();
    p.press(KeyCode::Char('q'))?;
    assert!(
        p.app.view.status.starts_with("keys"),
        "inner back resumes help"
    );
    p.press(KeyCode::Char('q'))?;
    assert!(p.app.view.generation > old_id, "new callback generation");
    assert_eq!(p.app.cursor, Some(1));
    assert_eq!(p.app.query, "b");
    assert_eq!(p.app.visible, vec![1, 0]);
    assert_eq!(p.app.marks.iter().copied().collect::<Vec<_>>(), [1]);
    assert_eq!((p.app.list_offset, p.app.hscroll), (1, 3));
    assert!(
        p.app.focus_event().is_none(),
        "completed preview is retained"
    );
    assert_eq!(p.app.view.panel.as_ref().expect("panel").as_str(), "Beta");
    p.press(KeyCode::Enter)?;
    assert_eq!(p.app.exit, Some(vec!["b".into()]));
    Ok(())
}

#[test]
fn back_restores_an_active_editor_and_reissues_an_unfinished_preview() -> Result<()> {
    let mut p = Picker::new(
        r#"
        api.show { rows={{label="Name", field={key="name"}}},
          keys={Enter="run"}, focus=function() return "ready" end }
    "#,
    )?;
    let stale = p.app.focus_event().expect("pending focus");
    p.press(KeyCode::Enter)?;
    p.press(KeyCode::Char('x'))?;
    p.lua.load("api.help(); api.back()").exec()?;
    p.drain();
    dispatch(&p.lua, &p.handler, stale, &p.tx)?;
    p.drain();
    let focus = p.app.focus_event().expect("new focus");
    dispatch(&p.lua, &p.handler, focus, &p.tx)?;
    p.drain();
    assert_eq!(
        p.app.view.panel.as_ref().expect("new preview").as_str(),
        "ready"
    );
    assert_eq!(
        p.app.edit.as_ref().expect("active field").input.value(),
        "x"
    );
    p.press(KeyCode::Enter)?;
    assert_eq!(p.app.view.rows[0].value.as_str(), "x");
    Ok(())
}
