//! Cross-package assembly must not depend on the machine running the packager.
use std::process::Command;

#[test]
fn explicit_cross_target_is_verified_and_published_without_loading_the_library() {
    let temp = tempfile::tempdir().unwrap();
    let binary = temp.path().join("example.dll");
    // Data-only fixture: invalid executable bytes make accidental dlopen visible.
    std::fs::write(&binary, b"not executable; packaging only").unwrap();
    let destination = temp.path().join("windows");
    let output = Command::new(
        std::env::var_os("HYPR_STARTER_PACKAGER").expect("path to built Starter packager"),
    )
    .current_dir(temp.path())
    .args([
        binary.as_os_str(),
        destination.as_os_str(),
        "x86_64-pc-windows-msvc".as_ref(),
    ])
    .output()
    .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let manifest = ferment_rudiment_host::inspect(&destination).unwrap();
    assert_eq!(manifest.package.name, "ferment-rudiment-starter");
    assert_eq!(manifest.sdk.minor, 11);
    assert_eq!(manifest.skills.len(), 1);
    let skill = &manifest.skills[0];
    assert_eq!(skill.name, "starter-gain");
    let source = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../examples/gain/skills/starter-gain");
    assert_eq!(
        skill.instructions,
        std::fs::read_to_string(source.join("SKILL.md")).unwrap()
    );
    assert_eq!(
        skill.files["references/example.py"],
        std::fs::read_to_string(source.join("references/example.py")).unwrap()
    );
    assert_eq!(
        manifest
            .artifacts
            .keys()
            .map(String::as_str)
            .collect::<Vec<_>>(),
        ["x86_64-pc-windows-msvc"]
    );
    assert_eq!(
        std::fs::read(destination.join("example.dll")).unwrap(),
        std::fs::read(&binary).unwrap()
    );
    let again = Command::new(
        std::env::var_os("HYPR_STARTER_PACKAGER").expect("path to built Starter packager"),
    )
    .args([
        binary.as_os_str(),
        destination.as_os_str(),
        "x86_64-pc-windows-msvc".as_ref(),
    ])
    .output()
    .unwrap();
    assert!(!again.status.success());
}

fn package_with_skills(
    root: &std::path::Path,
    skills: &std::path::Path,
    name: &str,
) -> std::process::Output {
    let binary = root.join("example.dll");
    std::fs::write(&binary, b"data-only fixture").unwrap();
    Command::new(std::env::var_os("HYPR_STARTER_PACKAGER").expect("path to built Starter packager"))
        .arg(binary)
        .arg(root.join(name))
        .arg("--skills")
        .arg(skills)
        .output()
        .unwrap()
}

#[test]
fn skill_files_are_loaded_at_packaging_time_and_empty_collection_is_optional() {
    let temp = tempfile::tempdir().unwrap();
    let skills = temp.path().join("skills");
    std::fs::create_dir(&skills).unwrap();
    let empty = package_with_skills(temp.path(), &skills, "empty");
    assert!(
        empty.status.success(),
        "{}",
        String::from_utf8_lossy(&empty.stderr)
    );
    let manifest = ferment_rudiment_host::inspect(&temp.path().join("empty")).unwrap();
    assert!(manifest.skills.is_empty());
    assert_eq!(manifest.sdk.minor, 2);

    let skill = skills.join("notes");
    std::fs::create_dir_all(skill.join("references")).unwrap();
    std::fs::write(skill.join("SKILL.md"), "---\nname: notes\ndescription: Inspect this Rudiment.\n---\nRead references/details.txt.\n").unwrap();
    // Same executable, freshly edited resources: no compile-time embedding.
    for (name, text) in [
        ("first", "original"),
        ("second", "edited without rebuilding"),
    ] {
        std::fs::write(skill.join("references/details.txt"), text).unwrap();
        let output = package_with_skills(temp.path(), &skills, name);
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let manifest = ferment_rudiment_host::inspect(&temp.path().join(name)).unwrap();
        assert_eq!(manifest.sdk.minor, 11);
        assert_eq!(manifest.skills[0].files["references/details.txt"], text);
    }
}

#[test]
fn invalid_or_explicitly_missing_skills_fail_before_publishing() {
    let temp = tempfile::tempdir().unwrap();
    let skills = temp.path().join("skills");
    let missing = package_with_skills(temp.path(), &skills, "missing");
    assert!(!missing.status.success());
    assert!(!temp.path().join("missing").exists());
    std::fs::create_dir_all(skills.join("invalid")).unwrap();
    std::fs::write(skills.join("invalid/SKILL.md"), "missing metadata").unwrap();
    let invalid = package_with_skills(temp.path(), &skills, "invalid");
    assert!(!invalid.status.success());
    assert!(String::from_utf8_lossy(&invalid.stderr).contains("frontmatter"));
    assert!(!temp.path().join("invalid").exists());
}
