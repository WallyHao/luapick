//! Command-line parsing and maintenance commands.
use crate::config;
use std::{env, process::ExitCode};

const USAGE: &str = "\
usage: luapick [--lua FILE]
       luapick customize NAME [--force]
       luapick paths

  --lua FILE   run FILE as the Lua backend
  customize    copy a bundled backend into the user config directory
  paths        show the resolved user and bundled Lua paths
  --help       show this message

With no --lua, the built-in files picker runs.
";

pub(crate) fn parse() -> Result<Option<String>, ExitCode> {
    let args: Vec<String> = env::args().skip(1).collect();
    let mut script = None;
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--help" | "-h" => {
                print!("{USAGE}");
                return Err(ExitCode::SUCCESS);
            }
            "--lua" => {
                index += 1;
                let Some(value) = args.get(index) else {
                    eprintln!("--lua needs a value");
                    return Err(ExitCode::from(2));
                };
                script = Some(value.clone());
            }
            "customize" => return Err(customize(&args[index + 1..])),
            "paths" => {
                if args.len() != 1 {
                    eprintln!("paths takes no arguments");
                    return Err(ExitCode::from(2));
                }
                return Err(show_paths());
            }
            other => {
                eprintln!("unknown argument: {other}");
                eprint!("{USAGE}");
                return Err(ExitCode::from(2));
            }
        }
        index += 1;
    }
    Ok(script)
}

fn customize(args: &[String]) -> ExitCode {
    let Some(name) = args.first() else {
        eprintln!("customize needs a backend name");
        return ExitCode::from(2);
    };
    let force = match args.get(1).map(String::as_str) {
        None => false,
        Some("--force") => true,
        Some(other) => {
            eprintln!("unknown customize option: {other}");
            return ExitCode::from(2);
        }
    };
    if args.len() > 2 {
        eprintln!("customize accepts NAME [--force]");
        return ExitCode::from(2);
    }
    let mode = if force {
        config::CopyMode::Replace
    } else {
        config::CopyMode::Create
    };
    match config::copy_default(name, mode) {
        Ok(path) => {
            println!("{}", path.display());
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

fn show_paths() -> ExitCode {
    println!("config: {}", config::dir().display());
    match config::theme_path() {
        Some(path) => println!("theme: {}", path.display()),
        None => println!("theme: (embedded default)"),
    }
    println!("user lua: {}", config::lua_dir().display());
    println!("builtin lua: {}", config::builtin_lua_dir().display());
    ExitCode::SUCCESS
}
