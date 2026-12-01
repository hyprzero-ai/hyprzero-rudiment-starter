//! Only pointer/ownership adapter. A conforming trusted host supplies aligned,
//! live, nonoverlapping buffers and calls an instance exclusively. Null/length
//! checks cannot make hostile native pointers safe; this is not a sandbox.
use crate::gain::Gain;
use hyprzero_rudiments_sdk::abi as api;
use std::{ffi::c_void, mem::size_of, ptr, slice};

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
    let Some(gain) = Gain::new(unsafe { *config }) else {
        return api::INVALID;
    };
    // SAFETY: transfer one owned box, returned only to the serialized ABI calls.
    unsafe { out.write(Box::into_raw(Box::new(gain)).cast()) };
    api::OK
}

unsafe fn events<'a>(pointer: *const api::Event, count: u32) -> Option<&'a [api::Event]> {
    if count > api::MAX_EVENTS || (count != 0 && pointer.is_null()) {
        return None;
    }
    if count == 0 {
        return Some(&[]);
    }
    // SAFETY: caller keeps aligned event storage alive for this exclusive call.
    Some(unsafe { slice::from_raw_parts(pointer, count as usize) })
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
    let (gain, block) = unsafe { (&mut *handle.cast::<Gain>(), &*block) };
    let frames = block.context.frames;
    if !(1..=gain.config.max_frames).contains(&frames)
        || block.input_samples != frames * 2
        || block.output_samples != frames * 2
        || block.inputs.is_null()
        || block.outputs.is_null()
    {
        return api::INVALID;
    }
    let events = if block.context.flags & api::STOP_ALL != 0 {
        &[][..]
    } else {
        // SAFETY: events live until return, bounded before constructing a slice.
        let Some(events) = (unsafe { events(block.events, block.event_count) }) else {
            return api::INVALID;
        };
        events
    };
    // SAFETY: host guarantees distinct valid input/output buffers with checked
    // lengths, live only for this call; neither slice escapes the safe processor.
    let (input, output) = unsafe {
        (
            slice::from_raw_parts(block.inputs, block.input_samples as usize),
            slice::from_raw_parts_mut(block.outputs, block.output_samples as usize),
        )
    };
    let status = gain.process(block.context, input, output, events);
    if status == api::OK {
        // SAFETY: host supplies writable nonoverlapping read-back storage.
        unsafe { observation.write(api::Observation::default()) };
    }
    status
}

unsafe extern "C" fn prepare(
    handle: *mut c_void,
    pointer: *const api::Event,
    count: u32,
    work: u32,
    observation: *mut api::Observation,
) -> api::Status {
    if handle.is_null() || observation.is_null() {
        return api::INVALID;
    }
    // SAFETY: host lends event storage for this exclusive call only.
    let Some(events) = (unsafe { events(pointer, count) }) else {
        return api::INVALID;
    };
    // SAFETY: live exclusive instance from create, not concurrently processing.
    let status = unsafe { &mut *handle.cast::<Gain>() }.prepare(events, work);
    if status == api::OK {
        // SAFETY: caller supplies valid exclusive read-back storage.
        unsafe { observation.write(api::Observation::default()) };
    }
    status
}

unsafe extern "C" fn retire_inputs(handle: *mut c_void, channels: u32) -> api::Status {
    if handle.is_null() {
        return api::INVALID;
    }
    // SAFETY: exclusive live instance; no borrowed buffer or pointer is retained.
    unsafe { &mut *handle.cast::<Gain>() }.retire_inputs(channels)
}

unsafe extern "C" fn destroy(handle: *mut c_void) {
    if !handle.is_null() {
        // SAFETY: host returns this owned box exactly once, off callback, after
        // all calls finish and while the library code is still loaded.
        drop(unsafe { Box::from_raw(handle.cast::<Gain>()) });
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
