// FFI Contract (template)
// Note: In production, AVSE is the entrypoint. This FFI is for ARS tests.

use std::ffi::{CStr, CString};
use std::os::raw::c_char;

use crate::surface_runtime::{SurfaceIntent, SurfaceRuntime, ArsModality};

#[no_mangle]
pub extern "C" fn avs_handle_intent(input: *const c_char) -> *mut c_char {
    if input.is_null() {
        let s = CString::new("ERR:null").unwrap();
        return s.into_raw();
    }

    let c_str = unsafe { CStr::from_ptr(input) };
    let srfn = c_str.to_str().unwrap_or_default().to_string();

    let runtime = SurfaceRuntime::new();
    let intent = SurfaceIntent {
        srfn,
        actor: "system://hace".to_string(),
        locale: "vi-85".to_string(),
        modality: ArsModality::DirectSrfn,
    };

    let result = runtime.handle_intent(intent);
    let out = match result {
        Ok(r) => r.mounted,
        Err(_) => "ERR:runtime".to_string(),
    };

    CString::new(out).unwrap().into_raw()
}
