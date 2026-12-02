//! Run a CLI with literal arguments and capture both output streams.
use std::ffi::{OsStr, OsString};
use std::io::{self, Write};
use std::process::{Command, Output, Stdio};
use std::thread;

use mlua::{Lua, Result, Table};

fn capture(program: &OsStr, args: &[OsString], input: Option<&[u8]>) -> io::Result<Output> {
    let mut command = Command::new(program);
    command
        .args(args)
        .env("LC_ALL", "C")
        .env("NO_COLOR", "1")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let Some(input) = input else {
        return command.stdin(Stdio::null()).output();
    };
    let mut child = command.stdin(Stdio::piped()).spawn()?;
    let mut pipe = child.stdin.take().expect("child stdin is piped");
    // Drain both outputs while feeding stdin so full pipes cannot deadlock.
    thread::scope(|scope| {
        let writer = scope.spawn(move || pipe.write_all(input));
        let output = child.wait_with_output()?;
        let written = writer
            .join()
            .map_err(|_| io::Error::other("stdin writer stopped"))?;
        if let Err(error) = written
            && error.kind() != io::ErrorKind::BrokenPipe
        {
            return Err(error);
        }
        Ok(output)
    })
}

pub(super) fn install(lua: &Lua, api: &Table) -> Result<()> {
    api.set(
        "run",
        lua.create_function(
            |lua, (args, input): (Vec<OsString>, Option<mlua::LuaString>)| {
                let (program, args) = args
                    .split_first()
                    .ok_or_else(|| super::invalid("run expects a nonempty argv"))?;
                let result = lua.create_table()?;
                match capture(
                    program,
                    args,
                    input.as_ref().map(mlua::LuaString::as_bytes).as_deref(),
                ) {
                    Ok(output) => {
                        result.set("ok", output.status.success())?;
                        result.set("code", output.status.code())?;
                        result.set("stdout", lua.create_string(output.stdout)?)?;
                        result.set("stderr", lua.create_string(output.stderr)?)?;
                    }
                    Err(error) => {
                        result.set("ok", false)?;
                        result.set("stdout", "")?;
                        result.set("stderr", format!("{}: {error}", program.to_string_lossy()))?;
                    }
                }
                Ok(result)
            },
        )?,
    )
}
