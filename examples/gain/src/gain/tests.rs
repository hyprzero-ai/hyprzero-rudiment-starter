use super::*;

fn config() -> api::Config {
    api::Config {
        identity: api::Identity {
            epoch: 1,
            instance: 2,
        },
        sample_rate: 48_000,
        max_frames: 8,
    }
}
fn context(frame: u64) -> api::Context {
    api::Context {
        identity: config().identity,
        device_frame: frame,
        frames: 4,
        ..Default::default()
    }
}
fn parameter(offset: u32, value: f64) -> api::Event {
    api::Event {
        offset,
        kind: api::PARAMETER,
        value,
        ..Default::default()
    }
}

#[test]
fn unity_and_exact_sample_offset_order() {
    let mut gain = Gain::new(config()).unwrap();
    let mut output = [0.; 8];
    assert_eq!(
        gain.process(
            context(100),
            &[0.5; 8],
            &mut output,
            &[parameter(1, 0.25), parameter(1, 0.5), parameter(3, 0.)]
        ),
        api::OK
    );
    assert_eq!(output, [0.5, 0.5, 0.25, 0.25, 0.25, 0.25, 0., 0.]);
}

#[test]
fn malformed_batch_does_not_partially_change_parameter_or_clock() {
    let mut gain = Gain::new(config()).unwrap();
    let mut output = [9.; 8];
    for events in [
        vec![parameter(0, 0.2), parameter(4, 0.3)],
        vec![parameter(2, 0.3), parameter(1, 0.2)],
        vec![parameter(0, f64::NAN)],
        vec![parameter(0, 1.1)],
        vec![api::Event {
            kind: api::PLAY,
            ..Default::default()
        }],
    ] {
        assert_eq!(
            gain.process(context(100), &[0.5; 8], &mut output, &events),
            api::INVALID
        );
        assert_eq!(gain.value, 1.);
        assert_eq!(output, [9.; 8]);
        assert_eq!(gain.next_frame, None);
    }
    assert_eq!(
        gain.process(context(200), &[0.5; 8], &mut output, &[]),
        api::OK
    );
}

#[test]
fn prepare_stop_and_retirement_preserve_the_bound_clock_and_parameters() {
    let mut gain = Gain::new(config()).unwrap();
    assert_eq!(gain.prepare(&[parameter(0, 0.5)], 1), api::OK);
    let mut output = [0.; 8];
    assert_eq!(
        gain.process(context(500), &[1.; 8], &mut output, &[]),
        api::OK
    );
    assert_eq!(output, [0.5; 8]);
    assert_eq!(
        gain.process(
            api::Context {
                flags: api::STOP_ALL,
                ..context(504)
            },
            &[f32::NAN; 8],
            &mut output,
            &[parameter(900, f64::NAN)]
        ),
        api::OK
    );
    assert_eq!(output, [0.; 8]);
    assert_eq!(gain.value, 0.5);
    assert_eq!(gain.retire_inputs(1), api::OK);
    assert_eq!(gain.retire_inputs(3), api::OK);
    assert_eq!(gain.retire_inputs(0), api::INVALID);
    assert_eq!(gain.retire_inputs(4), api::INVALID);
    assert_eq!(gain.prepare(&[], 1), api::OK);
    assert_eq!(
        gain.process(context(0), &[1.; 8], &mut output, &[]),
        api::INVALID
    );
    assert_eq!(
        gain.process(context(508), &[1.; 8], &mut output, &[]),
        api::OK
    );
    assert_eq!(output, [0.5; 8]);
}

#[test]
fn format_identity_bounds_and_non_finite_pcm_fail_before_mutation() {
    assert!(
        Gain::new(api::Config {
            sample_rate: 0,
            ..config()
        })
        .is_none()
    );
    assert!(
        Gain::new(api::Config {
            max_frames: 0,
            ..config()
        })
        .is_none()
    );
    let mut gain = Gain::new(config()).unwrap();
    let mut output = [8.; 8];
    assert_eq!(
        gain.prepare(&[parameter(0, 0.), parameter(1, 1.)], 1),
        api::INVALID
    );
    assert_eq!(gain.value, 1.);
    for c in [
        context(u64::MAX),
        api::Context {
            identity: api::Identity::default(),
            ..context(0)
        },
        api::Context {
            frames: 0,
            ..context(0)
        },
        api::Context {
            flags: 2,
            ..context(0)
        },
    ] {
        assert_eq!(gain.process(c, &[1.; 8], &mut output, &[]), api::INVALID);
    }
    assert_eq!(
        gain.process(context(0), &[f32::INFINITY; 8], &mut output, &[]),
        api::INVALID
    );
    assert_eq!(output, [8.; 8]);
    assert_eq!(gain.next_frame, None);
}

#[test]
fn block_partition_does_not_change_pcm() {
    let mut whole = Gain::new(config()).unwrap();
    let mut split = Gain::new(config()).unwrap();
    let mut a = [0.; 8];
    let mut b = [0.; 8];
    whole.process(context(20), &[0.75; 8], &mut a, &[parameter(2, 0.5)]);
    split.process(
        api::Context {
            frames: 2,
            ..context(20)
        },
        &[0.75; 4],
        &mut b[..4],
        &[],
    );
    split.process(
        api::Context {
            frames: 2,
            ..context(22)
        },
        &[0.75; 4],
        &mut b[4..],
        &[parameter(0, 0.5)],
    );
    assert_eq!(a, b);
}
