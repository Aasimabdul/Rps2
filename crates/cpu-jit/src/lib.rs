//! JIT is intentionally not implemented in Phase 1.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JitArchitecture {
    Aarch64,
    X86_64,
    Unsupported,
}
pub fn host_architecture() -> JitArchitecture {
    #[cfg(target_arch = "aarch64")]
    {
        JitArchitecture::Aarch64
    }
    #[cfg(target_arch = "x86_64")]
    {
        JitArchitecture::X86_64
    }
    #[cfg(not(any(target_arch = "aarch64", target_arch = "x86_64")))]
    {
        JitArchitecture::Unsupported
    }
}
