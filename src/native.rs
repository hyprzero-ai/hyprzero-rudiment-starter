//! Only pointer/ownership adapter. A conforming trusted host supplies aligned,
//! live, nonoverlapping buffers and calls an instance exclusively. Null/length
//! checks cannot make hostile native pointers safe; this is not a sandbox.
use hyprzero_rudiments_sdk::abi as api;
use std::{ffi::c_void, mem::size_of, ptr, slice};

struct Instance {
    config: api::Config,
    next_frame: Option<u64>,
}

#[unsafe(no_mangle)]
unsafe extern "C" fn ferment_dsp_entry_v6(
    version: u32,
    size: u32,
    out: *mut api::Api,
) -> api::Status {
    if version != api::ABI || size != size_of::<api::Api>() as u32 || out.is_null() {
        return api::UNSUPPORTED;
    }
    // SAFETY: caller supplies an aligned writable table of the negotiated size.
    unsafe {
        out.write(api::Api {
            abi: api::ABI,
            type_count: 1,
            describe: Some(describe),
            create: Some(create),
            process: Some(process),
            prepare: Some(prepare),
            retire_inputs: Some(retire_inputs),
            destroy: Some(destroy),
        })
    };
    api::OK
}

unsafe extern "C" fn describe(index: u32, out: *mut api::Descriptor) -> api::Status {
    if index != 0 || out.is_null() {
        return api::INVALID;
    }
    // SAFETY: checked index, caller provides writable descriptor storage.
    unsafe { out.write(crate::descriptor()) };
    api::OK
}

unsafe extern "C" fn create(
    index: u32,
    config: *const api::Config,
    _sources: *const api::Source,
    count: u32,
    out: *mut *mut c_void,
) -> api::Status {
    if out.is_null() {
        return api::INVALID;
    }
    // SAFETY: caller provides exclusive writable handle storage, even on failure.
    unsafe { out.write(ptr::null_mut()) };
    if index != 0 || config.is_null() || count != 0 {
        return api::INVALID;
    }
    // SAFETY: non-null config is borrowed for this call, never retained.
    let config = unsafe { *config };
    if config.identity.epoch == 0
        || config.identity.instance == 0
        || !(8_000..=192_000).contains(&config.sample_rate)
        || !(1..=api::MAX_FRAMES).contains(&config.max_frames)
    {
        return api::INVALID;
    }
    let instance = Box::new(Instance {
        config,
        next_frame: None,
    });
    // SAFETY: the host takes ownership and serializes subsequent calls.
    unsafe { out.write(Box::into_raw(instance).cast()) };
    api::OK
}

unsafe extern "C" fn process(
    handle: *mut c_void,
    block: *const api::Block,
    observation: *mut api::Observation,
) -> api::Status {
    if handle.is_null() || block.is_null() || observation.is_null() {
        return api::INVALID;
    }
    // SAFETY: host owns this live instance exclusively and lends a valid block.
    let (instance, block) = unsafe { (&mut *handle.cast::<Instance>(), &*block) };
    let ctx = block.context;
    let Some(next_frame) = ctx.device_frame.checked_add(u64::from(ctx.frames)) else {
        return api::INVALID;
    };
    if ctx.identity != instance.config.identity
        || instance
            .next_frame
            .is_some_and(|next| next != ctx.device_frame)
        || !(1..=instance.config.max_frames).contains(&ctx.frames)
        || ctx.project_playing > 1
        || ctx.reserved != 0
        || ctx.flags & !api::STOP_ALL != 0
        || block.input_samples != ctx.frames * 2
        || block.output_samples != block.input_samples
        || block.inputs.is_null()
        || block.outputs.is_null()
        || (ctx.flags & api::STOP_ALL == 0 && block.event_count != 0)
    {
        return api::INVALID;
    }
    // SAFETY: host guarantees distinct valid input/output buffers with checked
    // lengths, live only for this call; neither slice escapes the safe processor.
    let (input, output) = unsafe {
        (
            slice::from_raw_parts(block.inputs, block.input_samples as usize),
            slice::from_raw_parts_mut(block.outputs, block.output_samples as usize),
        )
    };
    if ctx.flags & api::STOP_ALL != 0 {
        output.fill(0.);
    } else {
        if input.iter().any(|sample| !sample.is_finite()) {
            return api::INVALID;
        }
        crate::processor::process(input, output);
    }
    instance.next_frame = Some(next_frame);
    // SAFETY: the host supplies writable observation storage.
    unsafe { observation.write(api::Observation::default()) };
    api::OK
}

unsafe extern "C" fn prepare(
    handle: *mut c_void,
    _events: *const api::Event,
    count: u32,
    work: u32,
    observation: *mut api::Observation,
) -> api::Status {
    if handle.is_null()
        || observation.is_null()
        || count != 0
        || !(1..=api::MAX_PREPARE_WORK).contains(&work)
    {
        return api::INVALID;
    }
    // SAFETY: the host supplies writable observation storage.
    unsafe { observation.write(api::Observation::default()) };
    api::OK
}

unsafe extern "C" fn retire_inputs(handle: *mut c_void, channels: u32) -> api::Status {
    if handle.is_null() || channels == 0 || channels & !0b11 != 0 {
        return api::INVALID;
    }
    api::OK
}

unsafe extern "C" fn destroy(handle: *mut c_void) {
    if !handle.is_null() {
        // SAFETY: host returns this owned box exactly once, off callback, after
        // all calls finish and while the library code is still loaded.
        drop(unsafe { Box::from_raw(handle.cast::<Instance>()) });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn negotiation_rejects_without_writing_and_create_rejects_without_handle() {
        let mut table = api::Api {
            abi: 999,
            ..Default::default()
        };
        // SAFETY: all buffers are local aligned valid allocations; deliberate
        // null arguments exercise paths required to reject before dereference.
        unsafe {
            assert_eq!(
                ferment_dsp_entry_v6(api::ABI - 1, size_of::<api::Api>() as u32, &mut table),
                api::UNSUPPORTED
            );
            assert_eq!(table.abi, 999);
            assert_eq!(
                ferment_dsp_entry_v6(api::ABI, 0, &mut table),
                api::UNSUPPORTED
            );
            assert_eq!(table.abi, 999);
            assert_eq!(
                ferment_dsp_entry_v6(api::ABI, size_of::<api::Api>() as u32, &mut table),
                api::OK
            );
            let mut handle = ptr::null_mut();
            assert_eq!(
                create(0, ptr::null(), ptr::null(), 0, &mut handle),
                api::INVALID
            );
            assert!(handle.is_null());
            assert_eq!(process(handle, ptr::null(), ptr::null_mut()), api::INVALID);
            destroy(handle);
        }
    }
}
