//! A small native effect: one shared parameter contract, no device/UI ownership.
#![deny(unsafe_code)]

mod gain;
#[allow(unsafe_code)]
mod native;

pub const PUBLISHER: &str = "your-github-username";
pub const PACKAGE_NAME: &str = "hyprzero-rudiment-starter";
pub const MODULE_ID: &str = "org.example.starter.gain";
pub const GAIN_ID: &str = "gain";
pub const GAIN_DEFAULT: f64 = 1.;

/// Data only, also used to compare the separately compiled library at activation.
pub fn descriptor() -> hyprzero_rudiment_sdk::abi::Descriptor {
    let mut id = [0; 64];
    id[..MODULE_ID.len()].copy_from_slice(MODULE_ID.as_bytes());
    hyprzero_rudiment_sdk::abi::Descriptor {
        id,
        inputs: 2,
        outputs: 2,
        parameters: 1,
        ..Default::default()
    }
}
