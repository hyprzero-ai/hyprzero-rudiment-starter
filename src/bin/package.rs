//! Explicit local packaging. No dlopen, installation or execution permission.
use std::{collections::BTreeMap, error::Error, fs::File, io::Read, path::PathBuf};

fn run() -> Result<(), Box<dyn Error>> {
    let arguments: Vec<_> = std::env::args_os().skip(1).collect();
    const USAGE: &str = "Usage: rudiment-starter-package NATIVE_LIBRARY NEW_PACKAGE_DIRECTORY [TARGET] [--skills DIRECTORY]";
    if arguments.len() < 2 {
        return Err(USAGE.into());
    }
    let binary = PathBuf::from(&arguments[0]).canonicalize()?;
    let destination = PathBuf::from(&arguments[1]);
    let mut target = None;
    let mut skill_path = None;
    let mut rest = arguments[2..].iter();
    while let Some(argument) = rest.next() {
        if argument == "--skills" && skill_path.is_none() {
            skill_path = Some(PathBuf::from(rest.next().ok_or(USAGE)?));
        } else if target.is_none() && !argument.to_string_lossy().starts_with('-') {
            target = Some(argument.to_str().ok_or("Target must be UTF-8")?);
        } else {
            return Err(USAGE.into());
        }
    }
    let target = target.unwrap_or_else(|| ferment_rudiment_host::target());
    let explicit_skills = skill_path.is_some();
    let skill_path =
        skill_path.unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("skills"));
    // The example's skills are optional, but an explicit selection or a broken
    // directory must fail visibly before the shared packager publishes anything.
    let skills = match std::fs::symlink_metadata(&skill_path) {
        Err(error) if !explicit_skills && error.kind() == std::io::ErrorKind::NotFound => vec![],
        Err(error) => return Err(format!("Skills {}: {error}", skill_path.display()).into()),
        Ok(_) => ferment_skill_files::load_collection(&skill_path)?,
    };
    let mut file = File::open(&binary)?;
    let metadata = file.metadata()?;
    if !metadata.is_file()
        || !(1..=ferment_rudiment_api::MAX_ARTIFACT_BYTES).contains(&metadata.len())
    {
        return Err("Expected a bounded regular native library".into());
    }
    let mut hasher = blake3::Hasher::new();
    let mut buffer = [0; 64 * 1024];
    let mut bytes = 0;
    loop {
        let count = file.read(&mut buffer)?;
        if count == 0 {
            break;
        }
        bytes += count as u64;
        if bytes > ferment_rudiment_api::MAX_ARTIFACT_BYTES {
            return Err("Library grew beyond package limit".into());
        }
        hasher.update(&buffer[..count]);
    }
    let artifact = ferment_rudiment_api::Artifact {
        file: binary
            .file_name()
            .and_then(|n| n.to_str())
            .ok_or("Library filename must be UTF-8")?
            .into(),
        bytes,
        blake3: hasher.finalize().to_hex().to_string(),
    };
    let mut manifest = hyprzero_rudiment_starter::package::manifest(artifact.clone());
    if !skills.is_empty() {
        manifest.sdk.minor = manifest.sdk.minor.max(11);
    }
    manifest.skills = skills;
    manifest.artifacts = BTreeMap::from([(target.to_owned(), artifact)]);
    // The shared packager rechecks exact bytes while copying to a new directory.
    ferment_rudiment_host::package_targets(
        &manifest,
        &BTreeMap::from([(target.to_owned(), binary)]),
        &destination,
    )?;
    println!(
        "Package: {}\nTarget: {target}\nSkills: {}\nInstalled: no; enabled: no",
        destination.display(),
        manifest.skills.len(),
    );
    Ok(())
}

fn main() {
    if let Err(error) = run() {
        eprintln!("Packaging failed: {error}");
        std::process::exit(1);
    }
}
