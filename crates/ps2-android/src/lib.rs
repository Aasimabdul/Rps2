//! Android JNI boundary for the early RustPS2 prototype.
//!
//! This deliberately exposes diagnostics only. It does not claim to boot games.

use jni::objects::{JClass, JString};
use jni::sys::jstring;
use jni::JNIEnv;
use std::ptr;

/// Return a short, truthful capability summary for the Android UI.
#[no_mangle]
pub extern "system" fn Java_com_simbuild_rustps2_NativeCore_nativeCoreStatus(
    mut env: JNIEnv,
    _class: JClass,
) -> jstring {
    let status = format!(
        "Rust bridge connected · {}",
        ps2_core::android_capability_summary()
    );

    match env.new_string(status) {
        Ok(value) => value.into_raw(),
        Err(_) => ptr::null_mut(),
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn capability_summary_is_explicitly_prototype() {
        let summary = ps2_core::android_capability_summary();
        assert!(summary.contains("prototype"));
        assert!(summary.contains("not playable"));
    }
}
