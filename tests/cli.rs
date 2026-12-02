//! The command line is part of the contract, and every case here exits before
//! the terminal is touched.

use std::{
    fs,
    path::PathBuf,
    process::Command,
    time::{SystemTime, UNIX_EPOCH},
};

fn run(args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_luapick"))
        .args(args)
        .output()
        .expect("running the binary")
}

#[test]
fn help_prints_usage_and_succeeds() {
    let out = run(&["--help"]);
    assert!(out.status.success());
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(text.contains("--lua"), "usage names the Lua flag: {text}");
    assert_eq!(out.stderr, b"");
}

#[test]
fn the_theme_flag_is_no_longer_accepted() {
    let out = run(&["--theme", "/tmp/palette.yaml"]);
    assert_eq!(out.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&out.stderr).contains("--theme"));
}

#[test]
fn a_missing_script_fails_without_opening_the_screen() {
    let out = run(&["--lua", "/nonexistent/picker-backend.lua"]);
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("picker-backend.lua"));
    assert_eq!(out.stdout, b"");
}

#[test]
fn an_unknown_flag_is_a_usage_error() {
    let out = run(&["--nope"]);
    assert_eq!(out.status.code(), Some(2));
    assert_eq!(out.stdout, b"");
    assert!(String::from_utf8_lossy(&out.stderr).contains("--nope"));
}

fn temporary_config() -> PathBuf {
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system clock")
        .as_nanos();
    std::env::temp_dir().join(format!("luapick-test-{}-{stamp}", std::process::id()))
}

#[test]
fn customize_copies_a_bundled_backend() {
    let config = temporary_config();
    let out = Command::new(env!("CARGO_BIN_EXE_luapick"))
        .args(["customize", "files"])
        .env("XDG_CONFIG_HOME", &config)
        .env("LUAPICK_ROOT", env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("running the binary");
    assert!(out.status.success(), "{out:?}");
    let copied = config.join("luapick/lua/files.lua");
    assert!(copied.is_file(), "{copied:?}");
    let _ = fs::remove_dir_all(config);
}
