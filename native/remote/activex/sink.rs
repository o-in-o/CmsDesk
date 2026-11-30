use super::*;
use std::sync::atomic::{AtomicU32, Ordering};

#[repr(C)]
struct SinkVtable {
    query: QueryInterface,
    add_ref: Reference,
    release: Reference,
    type_count: unsafe extern "system" fn(ComPtr, *mut u32) -> HResult,
    type_info: unsafe extern "system" fn(ComPtr, u32, u32, *mut ComPtr) -> HResult,
    ids: GetIds,
    invoke: Invoke,
}

#[repr(C)]
pub(super) struct Sink {
    vtable: &'static SinkVtable,
    refs: AtomicU32,
    window: Handle,
    generation: usize,
}

impl Sink {
    pub(super) fn create(window: Handle, generation: usize) -> Com {
        Com(Box::into_raw(Box::new(Self {
            vtable: &SINK_VTABLE,
            refs: AtomicU32::new(1),
            window,
            generation,
        }))
        .cast())
    }
}

static SINK_VTABLE: SinkVtable = SinkVtable {
    query: sink_query,
    add_ref: sink_add_ref,
    release: sink_release,
    type_count: sink_type_count,
    type_info: sink_type_info,
    ids: sink_ids,
    invoke: sink_invoke,
};

unsafe extern "system" fn sink_query(this: ComPtr, iid: &Guid, out: *mut ComPtr) -> HResult {
    unsafe { *out = ptr::null_mut() };
    if ![UNKNOWN, DISPATCH, EVENTS].contains(iid) {
        return E_NOINTERFACE;
    }
    unsafe {
        *out = this;
        sink_add_ref(this);
    }
    0
}

unsafe extern "system" fn sink_add_ref(this: ComPtr) -> u32 {
    unsafe { &*this.cast::<Sink>() }
        .refs
        .fetch_add(1, Ordering::Relaxed)
        + 1
}

unsafe extern "system" fn sink_release(this: ComPtr) -> u32 {
    let remaining = unsafe { &*this.cast::<Sink>() }
        .refs
        .fetch_sub(1, Ordering::AcqRel)
        - 1;
    if remaining == 0 {
        drop(unsafe { Box::from_raw(this.cast::<Sink>()) });
    }
    remaining
}

unsafe extern "system" fn sink_type_count(_: ComPtr, count: *mut u32) -> HResult {
    unsafe { *count = 0 };
    0
}

unsafe extern "system" fn sink_type_info(_: ComPtr, _: u32, _: u32, _: *mut ComPtr) -> HResult {
    E_NOTIMPL
}
unsafe extern "system" fn sink_ids(
    _: ComPtr,
    _: &Guid,
    _: *const *const u16,
    _: u32,
    _: u32,
    _: *mut i32,
) -> HResult {
    E_NOTIMPL
}

unsafe extern "system" fn sink_invoke(
    this: ComPtr,
    event: i32,
    _: &Guid,
    _: u32,
    _: u16,
    params: &mut Params,
    _: *mut Variant,
    _: *mut Exception,
    _: *mut u32,
) -> HResult {
    if matches!(
        event,
        LOGIN_COMPLETE | DISCONNECTED | ENTER_FULLSCREEN | LEAVE_FULLSCREEN | FATAL_ERROR
    ) {
        let sink = unsafe { &*this.cast::<Sink>() };
        let code = if params.count > 0 && !params.args.is_null() {
            let value = unsafe { &*params.args };
            if value.kind == VT_I4 {
                value.data[0] as u32
            } else {
                0
            }
        } else {
            0
        };
        // Leave COM before the panel updates controls or closes the session.
        let packet = ((event as u64) << 32) | u64::from(code);
        unsafe { win::PostMessageW(sink.window, WM_EVENT, sink.generation, packet as isize) };
    }
    0
}
