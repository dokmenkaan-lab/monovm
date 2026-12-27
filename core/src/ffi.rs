use crate::accel::HostCapabilities;
use crate::advisor::advisor_to_json;
use crate::catalog::catalog_to_json;
use crate::config::VmConfig;
use crate::profiles::profiles_to_json;
use crate::runner::QemuCommand;
use std::ffi::{CStr, CString};
use std::os::raw::c_char;

fn into_c_string(s: String) -> *mut c_char {
    match CString::new(s) {
        Ok(c) => c.into_raw(),
        Err(_) => std::ptr::null_mut(),
    }
}

/// Returns host OS, CPU arch, core count, RAM, free disk, and detected hardware hypervisor as JSON.
#[no_mangle]
pub extern "C" fn monovm_detect_host_json() -> *mut c_char {
    let host = HostCapabilities::detect();
    into_c_string(host.to_json())
}

/// Returns all built-in guest OS profiles (Linux, Windows, macOS, Android, iOS/ARM64) as JSON.
#[no_mangle]
pub extern "C" fn monovm_list_profiles_json() -> *mut c_char {
    into_c_string(profiles_to_json())
}

/// Returns the downloadable OS catalog (ISO URLs, sizes, minimum specs) as JSON.
#[no_mangle]
pub extern "C" fn monovm_list_catalog_json() -> *mut c_char {
    into_c_string(catalog_to_json())
}

/// Returns host compatibility analysis and per-OS recommended CPU/RAM/Disk specs as JSON.
#[no_mangle]
pub extern "C" fn monovm_advisor_json() -> *mut c_char {
    let host = HostCapabilities::detect();
    into_c_string(advisor_to_json(&host))
}

/// Builds a QEMU launch specification JSON from a VM configuration JSON string.
///
/// # Safety
/// `vm_config_json` must be a valid NUL-terminated UTF-8 C string.
#[no_mangle]
pub unsafe extern "C" fn monovm_build_command_json(vm_config_json: *const c_char) -> *mut c_char {
    if vm_config_json.is_null() {
        return into_c_string("{\"error\":\"null input\"}".to_string());
    }
    let raw = match CStr::from_ptr(vm_config_json).to_str() {
        Ok(s) => s,
        Err(_) => return into_c_string("{\"error\":\"invalid utf-8\"}".to_string()),
    };
    match VmConfig::from_json(raw) {
        Ok(vm) => {
            let host = HostCapabilities::detect();
            let cmd = QemuCommand::build(&vm, &host);
            into_c_string(cmd.to_json())
        }
        Err(e) => into_c_string(format!(
            "{{\"error\":{}}}",
            crate::json::escape_json(&e)
        )),
    }
}

/// Frees any string returned by `monovm_*` C-FFI functions.
///
/// # Safety
/// `ptr` must be a pointer returned by a `monovm_*` function and freed at most once.
#[no_mangle]
pub unsafe extern "C" fn monovm_free_string(ptr: *mut c_char) {
    if !ptr.is_null() {
        let _ = CString::from_raw(ptr);
    }
}
