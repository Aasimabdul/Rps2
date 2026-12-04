//! Early interpreter prototype.
//!
//! This is NOT a complete PlayStation 2 CPU implementation. It implements a
//! small instruction subset for deterministic unit tests and future development.

pub mod cpu;
pub mod memory;

pub use cpu::{Cpu, CpuError, StepOutcome};
pub use memory::{Memory, MemoryError};

/// PS2 games and real hardware require much more: exceptions, delay slots,
/// coprocessors, vector units, timing, DMA, interrupts, memory-mapped devices,
/// and exact hardware semantics remain unimplemented.
