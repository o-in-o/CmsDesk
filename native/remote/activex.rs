use crate::{
    language::Result,
    win::{self, Handle},
};
use std::{ffi::c_void, mem, ptr};

type ComPtr = *mut c_void;
type HResult = i32;
type QueryInterface = unsafe extern "system" fn(ComPtr, &Guid, *mut ComPtr) -> HResult;
type Reference = unsafe extern "system" fn(ComPtr) -> u32;
type GetIds =
    unsafe extern "system" fn(ComPtr, &Guid, *const *const u16, u32, u32, *mut i32) -> HResult;
type Invoke = unsafe extern "system" fn(
    ComPtr,
    i32,
    &Guid,
    u32,
    u16,
    &mut Params,
    *mut Variant,
    *mut Exception,
    *mut u32,
) -> HResult;
type CreateControl = unsafe extern "system" fn(
    *const u16,
    Handle,
    ComPtr,
    *mut ComPtr,
    *mut ComPtr,
    &Guid,
    ComPtr,
) -> HResult;

#[repr(C)]
#[derive(Clone, Copy, Default, PartialEq, Eq)]
struct Guid(u32, u16, u16, [u8; 8]);

const NULL: Guid = Guid(0, 0, 0, [0; 8]);
const UNKNOWN: Guid = Guid(0, 0, 0, [0xc0, 0, 0, 0, 0, 0, 0, 0x46]);
const DISPATCH: Guid = Guid(0x00020400, 0, 0, UNKNOWN.3);
const EVENTS: Guid = Guid(
    0x336d5562,
    0xefa8,
    0x482e,
    [0x8c, 0xb3, 0xc5, 0xc0, 0xfc, 0x7a, 0x7d, 0xb6],
);
const NON_SCRIPTABLE: Guid = Guid(
    0x2f079c4c,
    0x87b2,
    0x4afd,
    [0x97, 0xab, 0x20, 0xcd, 0xb4, 0x30, 0x38, 0xae],
);
const NON_SCRIPTABLE4: Guid = Guid(
    0xf50fa8aa,
    0x1c7d,
    0x4f59,
    [0xb1, 0x5c, 0xa9, 0x0c, 0xac, 0xae, 0x1f, 0xcb],
);
const CLIENT: &str = "{A3BC03A0-041D-42E3-AD22-882B7865C9C5}";
const E_NOINTERFACE: i32 = 0x80004002u32 as i32;
const E_NOTIMPL: i32 = 0x80004001u32 as i32;
const DISP_E_EXCEPTION: i32 = 0x80020009u32 as i32;
const METHOD: u16 = 1;
const GET: u16 = 2;
const PUT: u16 = 4;
const VT_I4: u16 = 3;
const VT_BSTR: u16 = 8;
const VT_DISPATCH: u16 = 9;
const VT_BOOL: u16 = 11;
const VT_UI4: u16 = 19;

pub(super) const WM_EVENT: u32 = 0x8060;
pub(super) const LOGIN_COMPLETE: i32 = 3;
pub(super) const DISCONNECTED: i32 = 4;
pub(super) const ENTER_FULLSCREEN: i32 = 5;
pub(super) const LEAVE_FULLSCREEN: i32 = 6;
pub(super) const FATAL_ERROR: i32 = 10;

#[link(name = "ole32")]
unsafe extern "system" {
    fn OleInitialize(reserved: ComPtr) -> HResult;
    fn OleUninitialize();
}

#[link(name = "oleaut32")]
unsafe extern "system" {
    fn SysAllocStringLen(data: *const u16, length: u32) -> *mut u16;
    fn SysFreeString(data: *mut u16);
    fn SysStringLen(data: *const u16) -> u32;
    fn VariantClear(value: *mut Variant) -> HResult;
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetProcAddress(module: Handle, name: *const u8) -> *const c_void;
}

#[repr(C)]
struct Variant {
    kind: u16,
    reserved: [u16; 3],
    data: [usize; 2],
}

impl Variant {
    fn empty() -> Self {
        Self::value(0, 0)
    }

    fn value(kind: u16, data: usize) -> Self {
        Self {
            kind,
            reserved: [0; 3],
            data: [data, 0],
        }
    }

    fn integer(value: i32) -> Self {
        Self::value(VT_I4, value as u32 as usize)
    }

    fn boolean(value: bool) -> Self {
        Self::value(VT_BOOL, if value { 0xffff } else { 0 })
    }

    fn string(text: &str) -> Result<Self> {
        let wide: Vec<_> = text.encode_utf16().collect();
        let string = unsafe { SysAllocStringLen(wide.as_ptr(), wide.len() as u32) };
        if string.is_null() {
            return Err("SysAllocStringLen".into());
        }
        Ok(Self::value(VT_BSTR, string as usize))
    }

    fn into_dispatch(mut self, operation: &str) -> Result<Com> {
        if self.kind != VT_DISPATCH {
            return Err(operation.into());
        }
        let raw = self.data[0] as ComPtr;
        self.kind = 0;
        Com::from_raw(raw, operation)
    }
}

impl Drop for Variant {
    fn drop(&mut self) {
        unsafe { VariantClear(self) };
    }
}

#[repr(C)]
struct Params {
    args: *mut Variant,
    named: *mut i32,
    count: u32,
    named_count: u32,
}

#[repr(C)]
#[derive(Default)]
struct Exception {
    code: u16,
    reserved: u16,
    source: *mut u16,
    description: *mut u16,
    help_file: *mut u16,
    help_context: u32,
    pointer: ComPtr,
    fill: Option<unsafe extern "system" fn(*mut Exception) -> HResult>,
    status: HResult,
}

impl Drop for Exception {
    fn drop(&mut self) {
        unsafe {
            SysFreeString(self.source);
            SysFreeString(self.description);
            SysFreeString(self.help_file);
        }
    }
}

fn check(status: HResult, operation: &str) -> Result<()> {
    if status < 0 {
        Err(format!("{operation} (0x{:08X})", status as u32))
    } else {
        Ok(())
    }
}

struct Com(ComPtr);

impl Com {
    fn from_raw(raw: ComPtr, operation: &str) -> Result<Self> {
        if raw.is_null() {
            Err(operation.into())
        } else {
            Ok(Self(raw))
        }
    }

    // All interfaces used here are in-process COM interfaces from the Windows type library.
    fn slot(&self, index: usize) -> *const c_void {
        unsafe { *(*(self.0 as *const *const *const c_void)).add(index) }
    }

    fn query(&self, iid: &Guid, operation: &str) -> Result<Self> {
        let method: QueryInterface = unsafe { mem::transmute(self.slot(0)) };
        let mut result = ptr::null_mut();
        check(unsafe { method(self.0, iid, &mut result) }, operation)?;
        Self::from_raw(result, operation)
    }

    fn member_id(&self, name: &str) -> Result<i32> {
        let utf16 = win::wide(name);
        let get_ids: GetIds = unsafe { mem::transmute(self.slot(5)) };
        let mut id = 0;
        check(
            unsafe { get_ids(self.0, &NULL, &utf16.as_ptr(), 1, 0x0400, &mut id) },
            name,
        )?;
        Ok(id)
    }

    fn invoke(&self, name: &str, flags: u16, args: &mut [Variant]) -> Result<Variant> {
        let id = self.member_id(name)?;
        let invoke: Invoke = unsafe { mem::transmute(self.slot(6)) };
        let mut put_id = -3; // DISPID_PROPERTYPUT
        let mut params = Params {
            args: if args.is_empty() {
                ptr::null_mut()
            } else {
                args.as_mut_ptr()
            },
            named: if flags == PUT {
                &mut put_id
            } else {
                ptr::null_mut()
            },
            count: args.len() as u32,
            named_count: u32::from(flags == PUT),
        };
        let mut result = Variant::empty();
        let mut exception = Exception::default();
        let status = unsafe {
            invoke(
                self.0,
                id,
                &NULL,
                0x0400,
                flags,
                &mut params,
                &mut result,
                &mut exception,
                ptr::null_mut(),
            )
        };
        if status == DISP_E_EXCEPTION {
            if let Some(fill) = exception.fill {
                unsafe { fill(&mut exception) };
            }
            if exception.status < 0 {
                check(exception.status, name)?;
            }
        }
        check(status, name)?;
        Ok(result)
    }

    fn put(&self, name: &str, value: Variant) -> Result<()> {
        self.invoke(name, PUT, &mut [value]).map(drop)
    }
}

impl Drop for Com {
    fn drop(&mut self) {
        let release: Reference = unsafe { mem::transmute(self.slot(2)) };
        unsafe { release(self.0) };
    }
}

mod client;
mod sink;
pub(super) use client::{Client, desktop_size};
