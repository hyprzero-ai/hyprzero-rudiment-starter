//! Compatibility command for the Starter workflow. Hypr owns package validation.
use std::{ffi::OsString, path::Path, process::Command};

fn run() -> Result<(), String> {
    let arguments: Vec<_> = std::env::args_os().skip(1).collect();
    let [binary, destination, rest @ ..] = arguments.as_slice() else {
        return Err("Expected NATIVE_LIBRARY NEW_DIRECTORY [TARGET] [--skills DIRECTORY]".into());
    };
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let cli = std::env::var_os("HYPR_CLI").unwrap_or_else(|| OsString::from("hypr"));
    let mut cmd = Command::new(cli);
    cmd.args(["rudiment", "pack"])
        .arg(root.join("rudiment.template.json"))
        .arg(binary)
        .arg(destination);
    let (target, options) = match rest.split_first() {
        Some((target, rest)) if target != "--skills" => (Some(target), rest),
        _ => (None, rest),
    };
    if let Some(target) = target {
        cmd.arg("--target").arg(target);
    }
    match options {
        [] => {
            let skills = root.join("skills");
            match std::fs::symlink_metadata(&skills) {
                Ok(_) => {
                    cmd.arg("--skills").arg(skills);
                }
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                Err(e) => return Err(e.to_string()),
            }
        }
        [key, path] if key == "--skills" => {
            cmd.arg(key).arg(path);
        }
        _ => return Err("Expected [TARGET] [--skills DIRECTORY]".into()),
    }
    let status = cmd
        .status()
        .map_err(|e| format!("Could not start the Hypr CLI: {e}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("Hypr packager exited with {status}"))
    }
}

fn main() {
    if let Err(error) = run() {
        eprintln!("{error}");
        std::process::exit(1);
    }
}
