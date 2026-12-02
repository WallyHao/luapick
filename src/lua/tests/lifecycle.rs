use super::*;

#[test]
fn legacy_markdown_panel_is_rejected() {
    assert!(
        Picker::new(r#"api.show { rows = {}, panel = { kind = "markdown", text = "hi" } }"#)
            .is_err()
    );
}

#[test]
fn replacing_view_discards_old_edit_preview_and_queued_actions() -> Result<()> {
    let mut p = Picker::new(
        r#"
        api.show {keys={Enter="run"},rows={{label="Old",activate=function() error("stale") end}}}
    "#,
    )?;
    let old = p.app.activate(None).expect("row has action");
    let request = p.app.focus_request;
    p.lua
        .load("api.show { rows={{label='New'}}, preview='current' }")
        .exec()?;
    p.drain();
    dispatch(&p.lua, &p.handler, old, &p.tx)?;
    p.app.apply(
        Command::Preview(request, Some(crate::app::text::StyledText::plain("old"))),
        &mut p.history,
    );
    p.app.apply(Command::Edit(1, 0), &mut p.history);
    assert_eq!(
        p.app.view.panel,
        Some(crate::app::text::StyledText::plain("current"))
    );
    assert!(p.app.edit.is_none());
    Ok(())
}

#[test]
fn malformed_view_preserves_previous_callback_table() -> Result<()> {
    let mut p = Picker::new(
        r#"
        api.show {keys={Enter="run"},rows={{label="Good",activate=function() api.exit({"ok"}) end}}}
        assert(not pcall(api.show, {rows={{label="Bad",activate="invalid"}}}))
    "#,
    )?;
    p.press(KeyCode::Enter)?;
    assert_eq!(p.app.exit, Some(vec!["ok".into()]));
    Ok(())
}
