//! Early interpreter prototype.
//!
//! This is NOT a complete PlayStation 2 CPU implementation. It implements a
//! small instruction subset for deterministic unit tests and future development.

pub mod cpu;
pub mod memory;

pub use cpu::{Cpu, CpuError, StepOutcome};
pub use memory::{Memory, MemoryError};

/// A truthful capability summary consumed by the Android diagnostic UI.
pub fn android_capability_summary() -> &'static str {
    "CPU interpreter prototype · not playable yet"
}

/// PS2 games and real hardware require much more: exceptions, delay slots,
/// coprocessors, vector units, timing, DMA, interrupts, memory-mapped devices,
/// and exact hardware semantics remain unimplemented.
#[cfg(test)]
mod tests {
    use super::android_capability_summary;

    #[test]
    fn android_summary_does_not_claim_playability() {
        let summary = android_capability_summary();
        assert!(summary.contains("prototype"));
        assert!(summary.contains("not playable"));
    }
}
