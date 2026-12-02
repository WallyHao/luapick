use super::*;

#[cfg(unix)]
#[test]
fn run_preserves_arguments_and_streams() -> Result<()> {
    Picker::new(
        r#"
        local arg = "space ' \" * $HOME"
        local r = api.run { "printf", "%s", arg }
        assert(r.ok and r.stdout == arg and r.code == 0 and r.stderr == "")
        local data = ("abc\0def"):rep(65536)
        r = api.run({ "cat" }, data)
        assert(r.ok and r.stdout == data)
        r = api.run { "sh", "-c", "printf out; printf err >&2; exit 7" }
        assert(not r.ok and r.code == 7 and r.stdout == "out" and r.stderr == "err")
        r = api.run { "/nonexistent/luapick-command" }
        assert(not r.ok and not r.code and r.stdout == "" and #r.stderr > 0)
        assert(not pcall(api.run, {}))
    "#,
    )?;
    Ok(())
}

#[test]
fn binding_aliases_share_an_action_and_help_shows_effective_keys() -> Result<()> {
    let mut p = Picker::new(
        r#"
        api.show {
            rows = {}, bindings = {
                { keys = {"j", "Right"}, op = function() api.exit({"ok"}) end, label = "finish" },
            },
        }
    "#,
    )?;
    p.press(KeyCode::Char('?'))?;
    let rows = &p.app.view.rows;
    assert_eq!(rows[0].label.as_str(), "j / Right");
    assert_eq!(rows[0].value.as_str(), "finish");
    assert_eq!(rows[1].label.as_str(), "Down");
    p.press(KeyCode::Char('q'))?;
    p.press(KeyCode::Right)?;
    assert_eq!(p.app.exit, Some(vec!["ok".into()]));
    Ok(())
}
