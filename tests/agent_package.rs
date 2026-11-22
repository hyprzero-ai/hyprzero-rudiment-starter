#![cfg(feature = "packaging")]

#[test]
fn acp_template_uses_the_public_package_contract_without_a_native_artifact() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/acp-agent");
    let package = ferment_rudiment_host::Installed::open(&root)
        .expect("ACP author template is a valid independently installable package");
    assert_eq!(package.manifest().agents.len(), 1);
    assert!(package.manifest().modules.is_empty());
    assert!(package.manifest().artifacts.is_empty());
    assert_eq!(package.manifest().dsp_abi, 0);
    assert_eq!(package.manifest().agents[0].command, "grok");
    assert_eq!(
        package.manifest().agents[0].icon.as_deref(),
        Some("brand-grok")
    );
    assert_eq!(package.manifest().sdk.minor, 7);
    let temporary = tempfile::tempdir().unwrap();
    let mut manager = ferment_rudiment_host::Manager::new(temporary.path()).unwrap();
    let pin = manager.install(package.root()).unwrap();
    assert!(
        manager.execution(&pin).is_err(),
        "Author validation does not grant execution"
    );
}
