//! Keep hand-maintained Rust, Lua, and shell code small, including the tests.
use std::{fs, io, path::Path};

fn check_tree(dir: &Path, oversized: &mut Vec<String>) -> io::Result<()> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        if entry.file_type()?.is_dir() {
            check_tree(&path, oversized)?;
        } else if matches!(
            path.extension().and_then(|ext| ext.to_str()),
            Some("rs" | "lua" | "sh" | "zsh")
        ) || path
            .starts_with(Path::new(env!("CARGO_MANIFEST_DIR")).join("config/scripts"))
        {
            let lines = fs::read_to_string(&path)?.lines().count();
            if lines > 150 {
                oversized.push(format!("{} ({lines} lines)", path.display()));
            }
        }
    }
    Ok(())
}

#[test]
fn source_files_fit_within_150_lines() -> io::Result<()> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut oversized = Vec::new();
    for dir in ["src", "tests", "config"] {
        check_tree(&root.join(dir), &mut oversized)?;
    }
    if !oversized.is_empty() {
        return Err(io::Error::other(oversized.join("\n")));
    }
    Ok(())
}
