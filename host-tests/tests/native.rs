//! Opt-in real library, real installer. Disposable store; no audio device.
use ferment_dsp_api as api;
use ferment_rudiment_api::Activation;
use ferment_rudiment_host::{Installed, Manager};

#[test]
#[ignore = "explicit trusted FERMENT_TEST_STARTER_PACKAGE; builds must precede native loading"]
fn install_enable_process_disable_retire_and_enable_again() {
    let path = std::env::var_os("FERMENT_TEST_STARTER_PACKAGE").expect("explicit trusted package");
    let package = Installed::open(std::path::Path::new(&path)).unwrap();
    assert_eq!(
        package.manifest().package.name,
        hyprzero_rudiment_starter::PACKAGE_NAME
    );
    assert_eq!(
        package.manifest().modules,
        [
            serde_json::from_str::<ferment_rudiment_api::Manifest>(include_str!(
                "../../examples/gain/rudiment.template.json"
            ))
            .unwrap()
            .modules
            .remove(0)
        ]
    );
    let temporary = tempfile::tempdir().unwrap();
    let mut manager = Manager::new(&temporary.path().join("installed")).unwrap();
    let pin = manager.install(package.root()).unwrap();
    assert_eq!(
        manager.manifest(&pin).unwrap().skills,
        package.manifest().skills
    );
    assert_eq!(manager.install(package.root()).unwrap(), pin);
    assert_eq!(manager.list().len(), 1);
    assert_eq!(manager.list()[0].state, Activation::Installed);
    assert!(manager.acquire(&pin).is_err(), "installation is inert");
    // SAFETY: opt-in test explicitly selects the freshly built, reviewed example.
    unsafe { manager.enable(&pin) }.unwrap();
    let library = manager.acquire(&pin).unwrap();
    assert_eq!(library.types(), &[hyprzero_rudiment_starter::descriptor()]);
    let config = api::Config {
        identity: api::Identity {
            epoch: 1,
            instance: 1,
        },
        sample_rate: 48_000,
        max_frames: 4,
    };
    let mut processor = library.create(0, config, vec![]).unwrap();
    let parameter = |offset, value| api::Event {
        offset,
        kind: api::PARAMETER,
        value,
        ..Default::default()
    };
    let context = |frame| api::Context {
        identity: config.identity,
        device_frame: frame,
        frames: 4,
        ..Default::default()
    };
    assert_eq!(
        processor
            .prepare(&[parameter(0, 0.5)], 1)
            .unwrap()
            .preparation,
        api::PREPARED
    );
    let mut output = [0.; 8];
    processor
        .render(context(100), &[0.5; 8], &mut output, &[parameter(2, 0.25)])
        .unwrap();
    assert_eq!(output, [0.25, 0.25, 0.25, 0.25, 0.125, 0.125, 0.125, 0.125]);
    processor
        .render(
            api::Context {
                flags: api::STOP_ALL,
                ..context(104)
            },
            &[f32::NAN; 8],
            &mut output,
            &[parameter(999, f64::NAN)],
        )
        .unwrap();
    assert_eq!(output, [0.; 8]);
    processor.retire_inputs(3).unwrap();
    processor
        .render(context(108), &[1.; 8], &mut output, &[])
        .unwrap();
    assert_eq!(output, [0.25; 8]);
    manager.disable(&pin).unwrap();
    assert_eq!(manager.list()[0].state, Activation::Retiring);
    assert!(manager.acquire(&pin).is_err());
    assert!(
        processor
            .render(context(112), &[1.; 8], &mut output, &[])
            .is_err()
    );
    assert_eq!(output, [0.; 8], "revoked library cannot emit another block");
    // SAFETY: same reviewed package; outstanding native handles must block reload.
    assert!(unsafe { manager.enable(&pin) }.is_err());
    drop(processor);
    drop(library);
    manager.poll();
    assert_eq!(manager.list()[0].state, Activation::Installed);
    // SAFETY: new explicit activation, never implied by poll or opening a project.
    unsafe { manager.enable(&pin) }.unwrap();
    let library = manager.acquire(&pin).unwrap();
    let mut processor = library.create(0, config, vec![]).unwrap();
    processor.prepare(&[], 1).unwrap();
    processor
        .render(context(500), &[0.5; 8], &mut output, &[])
        .unwrap();
    assert_eq!(
        output, [0.5; 8],
        "fresh instance has default gain, not hidden state"
    );
    drop(processor);
    drop(library);
    manager.close();
    manager.poll();
    assert!(manager.acquire(&pin).is_err());
}
