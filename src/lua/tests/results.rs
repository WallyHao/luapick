use super::*;

#[test]
fn marked_results_use_original_order_and_raw_strings() -> Result<()> {
    let mut p = Picker::new(
        r#"
        api.show {keys={Tab="mark",Enter="run"}, rows={
            {label={text="A",bold=true},result="a\nb"},
            {label="action",activate=function() error("wrong row") end},
            {label="C",result=""},
        }}
    "#,
    )?;
    for key in [
        KeyCode::Down,
        KeyCode::Tab,
        KeyCode::Down,
        KeyCode::Tab,
        KeyCode::Up,
        KeyCode::Up,
        KeyCode::Tab,
        KeyCode::Char('/'),
        KeyCode::Char('c'),
        KeyCode::Enter,
        KeyCode::Enter,
    ] {
        p.press(key)?;
    }
    assert_eq!(p.app.exit, Some(vec!["a\nb".into(), String::new()]));
    Ok(())
}

#[test]
fn activation_and_editing_keep_precedence() -> Result<()> {
    let mut p = Picker::new(
        r#"
        api.show {keys={Enter="run"},rows={
            {label="field",field={key="x"},result="ignored"},
            {label="action",result="unused",activate=function() api.exit({"callback"}) end},
        }}
    "#,
    )?;
    p.press(KeyCode::Enter)?;
    assert!(p.app.edit.is_some(), "field opens editor");
    p.press(KeyCode::Tab)?;
    p.press(KeyCode::Enter)?;
    assert_eq!(p.app.exit, Some(vec!["callback".into()]));
    Ok(())
}
