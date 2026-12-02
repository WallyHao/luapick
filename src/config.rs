//! Resolve user configuration paths without creating anything at startup.
use std::{
    env,
    ffi::OsStr,
    path::{Path, PathBuf},
};

fn dir_from(xdg: Option<&OsStr>, home: Option<&OsStr>) -> PathBuf {
    if let Some(xdg) = xdg {
        let path = Path::new(xdg);
        if path.is_absolute() {
            return path.join("luapick");
        }
    }
    match home {
        Some(home) if !home.is_empty() => Path::new(home).join(".config").join("luapick"),
        _ => PathBuf::from(".config").join("luapick"),
    }
}

pub(crate) fn dir() -> PathBuf {
    dir_from(
        env::var_os("XDG_CONFIG_HOME").as_deref(),
        env::var_os("HOME").as_deref(),
    )
}

pub(crate) fn theme_path() -> Option<PathBuf> {
    let path = dir().join("theme.yaml");
    path.is_file().then_some(path)
}

pub(crate) fn lua_dir() -> PathBuf {
    dir().join("lua")
}

pub(crate) fn builtin_lua_dir() -> PathBuf {
    match env::var_os("LUAPICK_ROOT") {
        Some(root) => Path::new(&root).join("config").join("lua"),
        None => Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("config")
            .join("lua"),
    }
}

pub(crate) fn backend_name(raw: &str) -> Option<String> {
    let name = Path::new(raw).file_name()?.to_str()?;
    if name != raw || name.is_empty() {
        return None;
    }
    let has_lua = Path::new(name)
        .extension()
        .is_some_and(|extension| extension.eq_ignore_ascii_case("lua"));
    Some(if has_lua {
        name.to_owned()
    } else {
        format!("{name}.lua")
    })
}

#[derive(Clone, Copy)]
pub(crate) enum CopyMode {
    Create,
    Replace,
}

pub(crate) fn copy_default(raw: &str, mode: CopyMode) -> Result<PathBuf, String> {
    let name = backend_name(raw).ok_or_else(|| "expected a backend name".to_owned())?;
    let source = builtin_lua_dir().join(&name);
    if !source.is_file() {
        return Err(format!("unknown backend: {raw}"));
    }
    let directory = lua_dir();
    let destination = directory.join(&name);
    if destination.exists() && matches!(mode, CopyMode::Create) {
        return Err(format!(
            "{} already exists; pass --force to replace it",
            destination.display()
        ));
    }
    std::fs::create_dir_all(&directory)
        .map_err(|error| format!("{}: {error}", directory.display()))?;
    std::fs::copy(&source, &destination)
        .map_err(|error| format!("{}: {error}", destination.display()))?;
    Ok(destination)
}

#[cfg(test)]
mod tests {
    use super::{backend_name, dir_from};
    use std::{ffi::OsStr, path::PathBuf};

    #[test]
    fn xdg_absolute_path_wins() {
        assert_eq!(
            dir_from(
                Some(OsStr::new("/tmp/config")),
                Some(OsStr::new("/home/me"))
            ),
            PathBuf::from("/tmp/config/luapick")
        );
    }

    #[test]
    fn relative_xdg_falls_back_to_home() {
        assert_eq!(
            dir_from(Some(OsStr::new("relative")), Some(OsStr::new("/home/me"))),
            PathBuf::from("/home/me/.config/luapick")
        );
    }

    #[test]
    fn backend_name_adds_extension_and_rejects_paths() {
        assert_eq!(backend_name("files").as_deref(), Some("files.lua"));
        assert_eq!(backend_name("files.lua").as_deref(), Some("files.lua"));
        assert_eq!(backend_name("../files"), None);
    }
}
