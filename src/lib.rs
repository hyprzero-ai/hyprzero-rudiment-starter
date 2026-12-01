//! Native entry point for a stereo audio Rudiment.
#![deny(unsafe_code)]

#[allow(unsafe_code)]
mod native;
mod processor;

const MODULE_ID: &str = "org.example.template.stereo";

fn descriptor() -> hyprzero_rudiments_sdk::abi::Descriptor {
    let mut id = [0; 64];
    id[..MODULE_ID.len()].copy_from_slice(MODULE_ID.as_bytes());
    hyprzero_rudiments_sdk::abi::Descriptor {
        id,
        inputs: 2,
        outputs: 2,
        ..Default::default()
    }
}
