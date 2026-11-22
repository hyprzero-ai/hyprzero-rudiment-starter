//! A small native effect: one shared parameter contract, no device/UI ownership.
#![deny(unsafe_code)]

mod gain;
#[allow(unsafe_code)]
mod native;
#[cfg(feature = "packaging")]
pub mod package;

pub const PUBLISHER: &str = "org.example";
pub const PACKAGE_NAME: &str = "ferment-rudiment-starter";
pub const MODULE_ID: &str = "org.example.starter.gain";
pub const GAIN_ID: &str = "gain";
pub const GAIN_DEFAULT: f64 = 1.;

/// Data only, also used to compare the separately compiled library at activation.
pub fn descriptor() -> ferment_dsp_api::Descriptor {
    let mut id = [0; 64];
    id[..MODULE_ID.len()].copy_from_slice(MODULE_ID.as_bytes());
    ferment_dsp_api::Descriptor {
        id,
        inputs: 2,
        outputs: 2,
        parameters: 1,
        ..Default::default()
    }
}
