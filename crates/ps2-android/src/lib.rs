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

/// Runs a tiny synthetic instruction sequence to prove the Rust CPU interpreter
/// can be called through JNI. This is a development diagnostic, not a PS2 boot.
#[no_mangle]
pub extern "system" fn Java_com_simbuild_rustps2_NativeCore_nativeRunSyntheticDemo(
    mut env: JNIEnv,
    _class: JClass,
) -> jstring {
    use ps2_core::{Cpu, Memory, StepOutcome};

    let result = (|| -> Result<String, String> {
        let mut memory = Memory::new(64);
        // addiu $t0, $zero, 7
        memory.write_u32(0, (0x09_u32 << 26) | (8_u32 << 16) | 7)
            .map_err(|e| e.to_string())?;
        // addiu $t1, $t0, 5
        memory.write_u32(4, (0x09_u32 << 26) | (8_u32 << 21) | (9_u32 << 16) | 5)
            .map_err(|e| e.to_string())?;
        let mut cpu = Cpu::new(0);
        for _ in 0..2 {
            match cpu.step(&mut memory).map_err(|e| e.to_string())? {
                StepOutcome::Executed => {}
                StepOutcome::Halted => return Err("synthetic CPU halted unexpectedly".into()),
            }
        }
        Ok(format!(
            "Rust CPU demo passed · $t0={} · $t1={} · PC={:#06x}. Synthetic test only; no PS2 game boot.",
            cpu.gpr[8], cpu.gpr[9], cpu.pc
        ))
    })().unwrap_or_else(|error| format!("Rust CPU demo failed: {error}"));

    match env.new_string(result) {
        Ok(value) => value.into_raw(),
        Err(_) => std::ptr::null_mut(),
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
