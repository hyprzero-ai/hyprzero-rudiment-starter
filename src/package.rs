//! Data-only authoring/UI declaration. Never ask a binary for its own manifest.
use ferment_rudiment_api as api;
use std::collections::BTreeMap;

pub fn module() -> api::ModuleType {
    api::ModuleType {
        id: crate::MODULE_ID.into(),
        name: "Starter Gain".into(),
        state_version: 1,
        inputs: 2,
        outputs: 2,
        ports: vec![
            api::AudioPort {
                id: "in".into(),
                name: "Audio in".into(),
                direction: api::Direction::Input,
                first_channel: 0,
                channels: 2,
            },
            api::AudioPort {
                id: "out".into(),
                name: "Audio out".into(),
                direction: api::Direction::Output,
                first_channel: 0,
                channels: 2,
            },
        ],
        note_input: None,
        sources: vec![],
        parameters: vec![api::Parameter {
            id: crate::GAIN_ID.into(),
            name: "Gain".into(),
            group: "Level".into(),
            unit: "linear".into(),
            minimum: 0.,
            maximum: 1.,
            default: crate::GAIN_DEFAULT,
            kind: api::ParameterKind::Continuous,
            automation: None,
        }],
        transport: false,
        streaming: false,
        tempo: None,
        presentations: api::Presentations {
            tile: Some(api::Panel::new(
                "Starter Gain",
                [320, 144],
                vec![
                    api::Element {
                        id: "title".into(),
                        bounds: [8, 8, 304, 24],
                        content: api::ElementKind::Label {
                            text: "Stereo gain · SDK example".into(),
                        },
                    },
                    api::Element {
                        id: "gain".into(),
                        bounds: [8, 40, 304, 40],
                        content: api::ElementKind::Parameter {
                            parameter: crate::GAIN_ID.into(),
                            style: api::ParameterStyle::Slider,
                        },
                    },
                    api::Element {
                        id: "authored-value".into(),
                        bounds: [8, 96, 304, 24],
                        content: api::ElementKind::Drawing {
                            primitives: vec![api::Primitive::ParameterBar {
                                parameter: crate::GAIN_ID.into(),
                                ink: api::Ink::Accent,
                            }],
                        },
                    },
                ],
            )),
            node: Some(api::Panel::new(
                "Gain",
                [160, 48],
                vec![api::Element {
                    id: "gain".into(),
                    bounds: [8, 8, 144, 32],
                    content: api::ElementKind::Parameter {
                        parameter: crate::GAIN_ID.into(),
                        style: api::ParameterStyle::Number,
                    },
                }],
            )),
            inspector: None,
        },
    }
}

pub fn manifest(artifact: api::Artifact) -> api::Manifest {
    api::Manifest {
        format: api::FORMAT,
        sdk: api::ApiVersion { major: 1, minor: 2 },
        dsp_abi: ferment_dsp_api::ABI,
        package: api::PackageId {
            publisher: crate::PUBLISHER.into(),
            name: crate::PACKAGE_NAME.into(),
        },
        version: env!("CARGO_PKG_VERSION").into(),
        name: "Rudiment Starter".into(),
        artifacts: BTreeMap::from([(ferment_rudiment_host::target().into(), artifact)]),
        modules: vec![module()],
        dependencies: vec![],
        agents: vec![],
        skills: vec![],
        visuals: vec![],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn manifest_native_and_ui_share_one_parameter_contract() {
        let module = module();
        assert_eq!(module.native_descriptor().unwrap(), crate::descriptor());
        assert!(module.presentations.inspector.is_none());
        let manifest = manifest(api::Artifact {
            file: "starter.dylib".into(),
            bytes: 1,
            blake3: "0".repeat(64),
        });
        manifest
            .compatible(ferment_rudiment_host::target())
            .unwrap();
        let state = api::Authored::new(
            api::Pin {
                package: manifest.package,
                version: manifest.version,
                manifest: "0".repeat(64),
            },
            module,
        )
        .unwrap();
        assert_eq!(state.parameters[crate::GAIN_ID], crate::GAIN_DEFAULT);
        assert!(state.sources.is_empty());
        assert!(state.opaque.is_null());
    }
}
