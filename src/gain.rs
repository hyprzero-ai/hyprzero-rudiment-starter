//! Safe DSP. Validation precedes state/output mutation; no heap work here.
use hyprzero_rudiments_sdk::abi as api;

pub(crate) struct Gain {
    pub config: api::Config,
    next_frame: Option<u64>,
    value: f32,
}

impl Gain {
    pub fn new(config: api::Config) -> Option<Self> {
        if config.identity.epoch == 0
            || config.identity.instance == 0
            || !(8_000..=192_000).contains(&config.sample_rate)
            || !(1..=api::MAX_FRAMES).contains(&config.max_frames)
        {
            return None;
        }
        Some(Self {
            config,
            next_frame: None,
            value: crate::GAIN_DEFAULT as f32,
        })
    }

    pub fn prepare(&mut self, events: &[api::Event], work: u32) -> api::Status {
        if !(1..=api::MAX_PREPARE_WORK).contains(&work) || !valid_events(events, 1) {
            return api::INVALID;
        }
        for event in events {
            self.value = event.value as f32;
        }
        api::OK
    }

    pub fn process(
        &mut self,
        context: api::Context,
        input: &[f32],
        output: &mut [f32],
        events: &[api::Event],
    ) -> api::Status {
        let Some(next) = context.device_frame.checked_add(u64::from(context.frames)) else {
            return api::INVALID;
        };
        if context.identity != self.config.identity
            || self.next_frame.is_some_and(|v| v != context.device_frame)
            || !(1..=self.config.max_frames).contains(&context.frames)
            || context.project_playing > 1
            || context.flags & !api::STOP_ALL != 0
            || context.reserved != 0
            || input.len() != context.frames as usize * 2
            || output.len() != input.len()
        {
            return api::INVALID;
        }
        if context.flags & api::STOP_ALL != 0 {
            output.fill(0.);
        } else {
            if !valid_events(events, context.frames) || input.iter().any(|v| !v.is_finite()) {
                return api::INVALID;
            }
            let mut event_index = 0;
            for (frame, (input, output)) in input
                .as_chunks::<2>()
                .0
                .iter()
                .zip(output.as_chunks_mut::<2>().0.iter_mut())
                .enumerate()
            {
                while event_index < events.len() && events[event_index].offset as usize == frame {
                    self.value = events[event_index].value as f32;
                    event_index += 1;
                }
                output[0] = input[0] * self.value;
                output[1] = input[1] * self.value;
            }
        }
        self.next_frame = Some(next);
        api::OK
    }

    pub fn retire_inputs(&mut self, channels: u32) -> api::Status {
        // A stateless effect has no signal history. Preserve gain and clock.
        if channels == 0 || channels & !0b11 != 0 {
            api::INVALID
        } else {
            api::OK
        }
    }
}

fn valid_events(events: &[api::Event], frames: u32) -> bool {
    let mut previous = 0;
    events.len() <= api::MAX_EVENTS as usize
        && events.iter().all(|event| {
            let valid = event.kind == api::PARAMETER
                && event.index == 0
                && event.reserved == 0
                && event.a == 0
                && event.b == 0
                && event.value.is_finite()
                && (0. ..=1.).contains(&event.value)
                && event.offset >= previous
                && event.offset < frames;
            previous = event.offset;
            valid
        })
}

#[cfg(test)]
mod tests;
