//! Minimal local panic hook. No crash information is uploaded.
use std::sync::Once;
static INSTALL: Once = Once::new();
pub fn install_panic_hook() {
    INSTALL.call_once(|| {
        std::panic::set_hook(Box::new(|info| {
            eprintln!("RustPS2 encountered a panic.");
            if let Some(loc) = info.location() {
                eprintln!("Location: {}:{}:{}", loc.file(), loc.line(), loc.column())
            }
            eprintln!("Details: {info}");
            eprintln!("No crash data was uploaded.");
        }))
    })
}
