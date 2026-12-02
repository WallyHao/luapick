use super::*;

#[test]
fn arrow_keys_move_like_j_and_k() -> Result<()> {
    let mut p = Picker::new(
        r#"
      api.show { rows = {
        {label="a", activate=function() end},
        {label="b", activate=function() end},
        {label="c", activate=function() end},
      } }
    "#,
    )?;
    assert_eq!(p.app.cursor, Some(0));
    p.press(KeyCode::Down)?;
    assert_eq!(p.app.cursor, Some(1));
    p.press(KeyCode::Up)?;
    assert_eq!(p.app.cursor, Some(0));
    p.press(KeyCode::Char('j'))?;
    assert_eq!(p.app.cursor, Some(1));
    p.press(KeyCode::Char('k'))?;
    assert_eq!(p.app.cursor, Some(0));
    Ok(())
}

#[test]
fn wrapped_editor_and_submit_shortcut_use_committed_values() -> Result<()> {
    let mut p = Picker::new(
        r#"
      local save = api.submit(function(v) api.exit({v.password}) end)
      api.show { keys = { Enter = "run", s = save }, rows = {
        { label = "Password", field = {key="password", required=true, secret=true},
          activate = function(e) api.edit(e) end },
        { label = "Save", activate = save }
      } }
    "#,
    )?;
    p.press(KeyCode::Char('s'))?;
    assert_eq!(p.app.feedback.as_deref(), Some("Password: required"));
    p.press(KeyCode::Enter)?;
    p.press(KeyCode::Char('密'))?;
    p.press(KeyCode::Esc)?;
    assert_eq!(p.app.view.rows[0].value.as_str(), "");
    p.press(KeyCode::Enter)?;
    p.press(KeyCode::Char('密'))?;
    p.press(KeyCode::Tab)?;
    assert_eq!(p.app.cursor, Some(1));
    p.press(KeyCode::Char('s'))?;
    assert_eq!(p.app.exit, Some(vec!["密".to_owned()]));
    Ok(())
}

#[test]
fn search_keeps_unmatched_rows_and_marks_keep_original_identity() -> Result<()> {
    let mut p = Picker::new(
        r#"
      local function pick(e) api.exit({e.row.label, tostring(e.marks[1])}) end
      api.show { keys={ Tab="mark", Enter="run" }, rows={
        {label="note"}, {label="alpha",activate=pick},
        {label="beta",activate=pick} } }
    "#,
    )?;
    assert_eq!(p.app.cursor, Some(1));
    p.press(KeyCode::Tab)?;
    p.press(KeyCode::Char('/'))?;
    p.press(KeyCode::Char('b'))?;
    assert_eq!(p.app.visible, [2, 0, 1]);
    p.press(KeyCode::Enter)?;
    p.press(KeyCode::Enter)?;
    assert_eq!(p.app.exit, Some(vec!["beta".into(), "2".into()]));
    Ok(())
}

#[test]
fn script_api_updates_the_footer_name() -> Result<()> {
    let p = Picker::new(r#"api.script("/tmp/other.lua")"#)?;
    assert_eq!(p.app.script, "other.lua");
    Ok(())
}

#[test]
fn help_is_a_searchable_lua_view_and_q_returns_to_the_script() -> Result<()> {
    let mut p = Picker::new(
        r#"
        api.show {
          help = {
            { keys = {"j", "Down"}, label = "move down" },
            { keys = {"q"}, label = "back" },
          },
          rows = { {label="main", activate=function() end} },
        }
    "#,
    )?;
    p.press(KeyCode::Char('?'))?;
    assert_eq!(p.app.view.rows[0].label.as_str(), "j / Down");
    assert_eq!(p.app.view.rows[0].value.as_str(), "move down");
    assert_eq!(p.app.cursor, Some(0));
    p.press(KeyCode::Char('/'))?;
    p.press(KeyCode::Char('d'))?;
    assert_eq!(p.app.visible[0], 0);
    p.press(KeyCode::Esc)?;
    p.press(KeyCode::Char('q'))?;
    assert_eq!(p.app.view.rows[0].label.as_str(), "main");
    Ok(())
}

#[test]
fn q_without_history_exits_the_direct_script() -> Result<()> {
    let mut p = Picker::new(r#"api.show { rows = { {label="main", activate=function() end} } }"#)?;
    p.press(KeyCode::Char('q'))?;
    assert!(p.app.exit.is_some());
    Ok(())
}

#[test]
fn show_can_set_the_initial_cursor() -> Result<()> {
    let p = Picker::new(
        r#"api.show { cursor = 2, rows = { {label="a", activate=function() end}, {label="b", activate=function() end} } }"#,
    )?;
    assert_eq!(p.app.cursor, Some(1));
    Ok(())
}
