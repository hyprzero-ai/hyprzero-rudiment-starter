use ferment_rudiment_api::Manifest;
use hyprzero_rudiment_starter::{GAIN_DEFAULT, GAIN_ID, PACKAGE_NAME, PUBLISHER, descriptor};

#[test]
fn template_matches_native_slots_and_defaults() {
    let template: Manifest =
        serde_json::from_str(include_str!("../../examples/gain/rudiment.template.json")).unwrap();
    assert_eq!(template.package.publisher, PUBLISHER);
    assert_eq!(template.package.name, PACKAGE_NAME);
    assert!(template.artifacts.is_empty());
    assert_eq!(template.modules.len(), 1);
    let module = &template.modules[0];
    assert_eq!(module.native_descriptor().unwrap(), descriptor());
    assert_eq!(module.parameters[0].id, GAIN_ID);
    assert_eq!(module.parameters[0].default, GAIN_DEFAULT);
    assert!(
        module.presentations.tile.is_some()
            && module.presentations.node.is_some()
            && module.presentations.inspector.is_none()
    );
}
