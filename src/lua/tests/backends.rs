use super::*;

#[test]
fn wifi_sends_credentials_on_stdin() -> Result<()> {
    let mut p = Picker::new(
        r#"
        api.run = function(args, input)
            if args[2] == "-t" then return { ok=true, stdout="no:Test lab:70:WPA2\n" } end
            assert(args[2] == "--ask" and args[6] == "Test lab" and input == "x\n")
            return {ok=true}
        end
    "#,
    )?;
    p.lua
        .load(include_str!("../../../config/lua/wifi.lua"))
        .exec()?;
    p.drain();
    p.press(KeyCode::Enter)?;
    p.press(KeyCode::Down)?;
    p.press(KeyCode::Enter)?;
    p.press(KeyCode::Char('x'))?;
    p.press(KeyCode::Tab)?;
    p.press(KeyCode::Char('?'))?;
    p.press(KeyCode::Char('q'))?;
    p.press(KeyCode::Enter)?;
    assert_eq!(p.app.feedback.as_deref(), Some("Connected to Test lab"));
    Ok(())
}

#[test]
fn bluetooth_surfaces_trust_failure() -> Result<()> {
    let mut p = Picker::new(
        r#"
        api.run = function(args)
            if args[2] == "trust" then return {ok=false, stdout="", stderr="trust denied"} end
            local text = args[2] == "devices" and "Device AA:AA:AA:AA:AA:AA Test" or ""
            return {ok=true, stdout=text, stderr=""}
        end
    "#,
    )?;
    p.lua
        .load(include_str!("../../../config/lua/bluetooth.lua"))
        .exec()?;
    p.drain();
    p.press(KeyCode::Char('p'))?;
    assert_eq!(p.app.feedback.as_deref(), Some("trust denied"));
    Ok(())
}

#[test]
fn files_keeps_the_raw_path_through_selection() -> Result<()> {
    let mut p = Picker::new(
        r#"
        api.run = function(args)
            if args[1] == "pwd" then return {ok=true, stdout="/tmp\n"} end
            assert(args[1] == "find" and args[3] == "/tmp")
            return {ok=true, stdout="dir" .. "d\0" .. "a\nb" .. "f\0"}
        end
    "#,
    )?;
    p.lua
        .load(include_str!("../../../config/lua/files.lua"))
        .exec()?;
    p.drain();
    assert_eq!(p.app.view.rows[0].label.as_str(), "dir/");
    assert_eq!(p.app.view.rows[1].label.as_str(), "a?b");
    p.press(KeyCode::Down)?;
    p.press(KeyCode::Enter)?;
    assert_eq!(p.app.exit, Some(vec!["/tmp/a\nb".into()]));
    Ok(())
}
