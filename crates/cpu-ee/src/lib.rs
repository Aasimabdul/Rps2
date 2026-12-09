//! Early Emotion Engine interpreter subset. Exceptions, MMI and COP execution are TODO.
use ps2_memory::{MemoryError, MemoryRegion};
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EeError {
    Memory(MemoryError),
    Bus(String),
    Unsupported { pc: u32, instruction: u32 },
}
impl From<MemoryError> for EeError {
    fn from(error: MemoryError) -> Self {
        Self::Memory(error)
    }
}
impl fmt::Display for EeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Memory(error) => write!(f, "{error}"),
            Self::Bus(error) => write!(f, "bus access failed: {error}"),
            Self::Unsupported { pc, instruction } => write!(
                f,
                "unsupported EE instruction {instruction:#010x} at {pc:#010x}"
            ),
        }
    }
}
impl std::error::Error for EeError {}

/// Memory interface consumed by the EE interpreter.
pub trait EeMemory {
    fn read_u32(&self, address: u32) -> Result<u32, EeError>;
    fn write_u32(&mut self, address: u32, value: u32) -> Result<(), EeError>;

    fn read_u8(&self, address: u32) -> Result<u8, EeError> {
        let word = self.read_u32(address & !3)?;
        Ok((word >> ((address & 3) * 8)) as u8)
    }
    fn read_u16(&self, address: u32) -> Result<u16, EeError> {
        if address & 1 != 0 {
            return Err(EeError::Memory(MemoryError::UnalignedHalfword { address }));
        }
        let word = self.read_u32(address & !3)?;
        Ok((word >> ((address & 2) * 8)) as u16)
    }
    fn write_u8(&mut self, address: u32, value: u8) -> Result<(), EeError> {
        let base = address & !3;
        let shift = (address & 3) * 8;
        let old = self.read_u32(base)?;
        self.write_u32(base, (old & !(0xff << shift)) | ((value as u32) << shift))
    }
    fn write_u16(&mut self, address: u32, value: u16) -> Result<(), EeError> {
        if address & 1 != 0 {
            return Err(EeError::Memory(MemoryError::UnalignedHalfword { address }));
        }
        let base = address & !3;
        let shift = (address & 2) * 8;
        let old = self.read_u32(base)?;
        self.write_u32(base, (old & !(0xffff << shift)) | ((value as u32) << shift))
    }
}
impl EeMemory for MemoryRegion {
    fn read_u32(&self, address: u32) -> Result<u32, EeError> {
        MemoryRegion::read_u32(self, address).map_err(EeError::Memory)
    }
    fn write_u32(&mut self, address: u32, value: u32) -> Result<(), EeError> {
        MemoryRegion::write_u32(self, address, value).map_err(EeError::Memory)
    }
}
impl EeMemory for ps2_bus::Ps2Bus {
    fn read_u32(&self, address: u32) -> Result<u32, EeError> {
        self.read_ee_u32(address)
            .map_err(|e| EeError::Bus(e.to_string()))
    }
    fn write_u32(&mut self, address: u32, value: u32) -> Result<(), EeError> {
        self.write_ee_u32(address, value)
            .map_err(|e| EeError::Bus(e.to_string()))
    }
}

#[derive(Debug, Clone)]
pub struct EeCpu {
    pub gpr: [u64; 32],
    pub hi: u64,
    pub lo: u64,
    pub pc: u32,
    /// Branch target applied after the following instruction executes.
    pub pending_branch: Option<u32>,
    pub cop0: [u32; 32],
    pub fpr: [u64; 32],
    /// Number of `step` calls that returned `Ok`. Steps that returned `Err`
    /// (for example unsupported instructions) are not counted.
    pub instructions_executed: u64,
}

/// Cycles charged per executed step by the deterministic timing model.
///
/// This is an intentionally approximate, fixed cost. It does not model the
/// dual-issue pipeline, caches, memory latency, or multiply/divide latency, so
/// it must not be read as Emotion Engine hardware timing.
pub const CYCLES_PER_INSTRUCTION: u64 = 1;

impl Default for EeCpu {
    fn default() -> Self {
        Self {
            gpr: [0; 32],
            hi: 0,
            lo: 0,
            pc: 0xbfc0_0000,
            pending_branch: None,
            cop0: [0; 32],
            fpr: [0; 32],
            instructions_executed: 0,
        }
    }
}
impl EeCpu {
    /// Execute one instruction, including the MIPS branch delay slot.
    ///
    /// Increments `instructions_executed` when the step returns `Ok`.
    pub fn step(&mut self, ram: &mut impl EeMemory) -> Result<(), EeError> {
        // A failed instruction must not consume a branch delay slot or advance
        // architectural state. The memory operations in step_inner either
        // complete as their final operation or return before mutating memory.
        let before = self.clone();
        if let Err(error) = self.step_inner(ram) {
            *self = before;
            return Err(error);
        }
        self.instructions_executed = self.instructions_executed.wrapping_add(1);
        Ok(())
    }

    /// Cycles elapsed under the fixed [`CYCLES_PER_INSTRUCTION`] model.
    pub fn cycles(&self) -> u64 {
        self.instructions_executed
            .wrapping_mul(CYCLES_PER_INSTRUCTION)
    }

    /// FNV-1a 64 hash of the architectural state (GPRs, HI/LO, PC, pending
    /// branch, COP0, FPRs). Little-endian fields in a fixed order after the
    /// domain tag `EECPU1\0\0`. Execution counters are excluded and compared
    /// separately.
    pub fn state_hash(&self) -> u64 {
        let mut hasher = ps2_hash::Fnv1a64::new();
        hasher.write_bytes(b"EECPU1\0\0");
        for value in self.gpr {
            hasher.write_u64(value);
        }
        hasher.write_u64(self.hi);
        hasher.write_u64(self.lo);
        hasher.write_u32(self.pc);
        match self.pending_branch {
            Some(target) => {
                hasher.write_u8(1);
                hasher.write_u32(target);
            }
            None => {
                hasher.write_u8(0);
                hasher.write_u32(0);
            }
        }
        for value in self.cop0 {
            hasher.write_u32(value);
        }
        for value in self.fpr {
            hasher.write_u64(value);
        }
        hasher.finish()
    }

    fn step_inner(&mut self, ram: &mut impl EeMemory) -> Result<(), EeError> {
        let pc = self.pc;
        let instruction = EeMemory::read_u32(ram, pc)?;
        let branch_from_previous = self.pending_branch.take();
        self.pc = self.pc.wrapping_add(4);
        let opcode = instruction >> 26;
        let rs = ((instruction >> 21) & 31) as usize;
        let rt = ((instruction >> 16) & 31) as usize;
        let rd = ((instruction >> 11) & 31) as usize;
        let shift = (instruction >> 6) & 31;
        let immediate = instruction as u16;
        let signed_immediate = immediate as i16 as i64 as u64;
        match opcode {
            0x00 => match instruction & 63 {
                0x00 => self.write_gpr(rd, ((self.gpr[rt] as u32) << shift) as i32 as i64 as u64),
                0x04 => self.write_gpr(
                    rd,
                    ((self.gpr[rt] as u32) << (self.gpr[rs] as u32 & 31)) as i32 as i64 as u64,
                ),
                0x02 => self.write_gpr(rd, ((self.gpr[rt] as u32) >> shift) as i32 as i64 as u64),
                0x06 => self.write_gpr(
                    rd,
                    ((self.gpr[rt] as u32) >> (self.gpr[rs] as u32 & 31)) as i32 as i64 as u64,
                ),
                0x03 => self.write_gpr(rd, (((self.gpr[rt] as u32 as i32) >> shift) as i64) as u64),
                0x07 => self.write_gpr(
                    rd,
                    (((self.gpr[rt] as u32 as i32) >> (self.gpr[rs] as u32 & 31)) as i64) as u64,
                ),
                0x10 => self.write_gpr(rd, self.hi),
                0x12 => self.write_gpr(rd, self.lo),
                0x11 => self.hi = self.gpr[rs],
                0x13 => self.lo = self.gpr[rs],
                // R5900 word multiply/divide operations update HI/LO.
                0x18 => {
                    let product = (self.gpr[rs] as u32 as i32 as i64)
                        .wrapping_mul(self.gpr[rt] as u32 as i32 as i64)
                        as u64;
                    self.lo = product as u32 as i32 as i64 as u64;
                    self.hi = ((product >> 32) as u32 as i32 as i64) as u64;
                }
                0x19 => {
                    let product =
                        (self.gpr[rs] as u32 as u64).wrapping_mul(self.gpr[rt] as u32 as u64);
                    self.lo = product as u32 as i32 as i64 as u64;
                    self.hi = ((product >> 32) as u32 as i32 as i64) as u64;
                }
                0x1a => {
                    let dividend = self.gpr[rs] as u32 as i32;
                    let divisor = self.gpr[rt] as u32 as i32;
                    let (quotient, remainder) = if divisor == 0 {
                        (if dividend < 0 { 1 } else { -1 }, dividend)
                    } else if dividend == i32::MIN && divisor == -1 {
                        (i32::MIN, 0)
                    } else {
                        (dividend / divisor, dividend % divisor)
                    };
                    self.lo = quotient as i64 as u64;
                    self.hi = remainder as i64 as u64;
                }
                0x1b => {
                    let dividend = self.gpr[rs] as u32;
                    let divisor = self.gpr[rt] as u32;
                    self.lo =
                        dividend.checked_div(divisor).unwrap_or(u32::MAX) as i32 as i64 as u64;
                    self.hi =
                        dividend.checked_rem(divisor).unwrap_or(dividend) as i32 as i64 as u64;
                }
                0x08 => self.pending_branch = Some(self.gpr[rs] as u32),
                0x09 => {
                    self.write_gpr(rd, self.pc.wrapping_add(4) as u64);
                    self.pending_branch = Some(self.gpr[rs] as u32);
                }
                0x21 => self.write_gpr(
                    rd,
                    ((self.gpr[rs] as u32).wrapping_add(self.gpr[rt] as u32)) as i32 as i64 as u64,
                ),
                0x23 => self.write_gpr(
                    rd,
                    ((self.gpr[rs] as u32).wrapping_sub(self.gpr[rt] as u32)) as i32 as i64 as u64,
                ),
                0x24 => self.write_gpr(rd, self.gpr[rs] & self.gpr[rt]),
                0x25 => self.write_gpr(rd, self.gpr[rs] | self.gpr[rt]),
                0x26 => self.write_gpr(rd, self.gpr[rs] ^ self.gpr[rt]),
                0x27 => self.write_gpr(rd, !(self.gpr[rs] | self.gpr[rt])),
                0x2a => self.write_gpr(rd, ((self.gpr[rs] as i64) < (self.gpr[rt] as i64)) as u64),
                0x2b => self.write_gpr(rd, (self.gpr[rs] < self.gpr[rt]) as u64),
                _ => return Err(EeError::Unsupported { pc, instruction }),
            },
            0x02 | 0x03 => {
                if opcode == 0x03 {
                    self.write_gpr(31, self.pc.wrapping_add(4) as u64);
                }
                self.pending_branch =
                    Some((self.pc & 0xf000_0000) | ((instruction & 0x03ff_ffff) << 2));
            }
            0x04 | 0x05 => {
                let equal = self.gpr[rs] == self.gpr[rt];
                if equal == (opcode == 0x04) {
                    self.pending_branch = Some(
                        self.pc
                            .wrapping_add(((immediate as i16 as i32) << 2) as u32),
                    );
                }
            }
            0x01 => {
                let value = self.gpr[rs] as i64;
                let is_negative = value < 0;
                let take = match rt {
                    0 | 16 => is_negative,
                    1 | 17 => !is_negative,
                    _ => return Err(EeError::Unsupported { pc, instruction }),
                };
                if take {
                    if rt == 16 || rt == 17 {
                        self.write_gpr(31, self.pc.wrapping_add(4) as u64);
                    }
                    self.pending_branch = Some(
                        self.pc
                            .wrapping_add(((immediate as i16 as i32) << 2) as u32),
                    );
                }
            }
            0x06 | 0x07 => {
                let value = self.gpr[rs] as i64;
                let take = if opcode == 0x06 {
                    value <= 0
                } else {
                    value > 0
                };
                if take {
                    self.pending_branch = Some(
                        self.pc
                            .wrapping_add(((immediate as i16 as i32) << 2) as u32),
                    );
                }
            }
            0x09 => self.write_gpr(
                rt,
                ((self.gpr[rs] as u32).wrapping_add(signed_immediate as u32)) as i32 as i64 as u64,
            ),
            0x19 => self.write_gpr(rt, self.gpr[rs].wrapping_add(signed_immediate)),
            0x0a => self.write_gpr(
                rt,
                ((self.gpr[rs] as i64) < (signed_immediate as i64)) as u64,
            ),
            0x0b => self.write_gpr(rt, (self.gpr[rs] < signed_immediate) as u64),
            0x0c => self.write_gpr(rt, self.gpr[rs] & immediate as u64),
            0x0d => self.write_gpr(rt, self.gpr[rs] | immediate as u64),
            0x0e => self.write_gpr(rt, self.gpr[rs] ^ immediate as u64),
            0x0f => self.write_gpr(rt, (((immediate as u32) << 16) as i32 as i64) as u64),
            0x20 | 0x24 => {
                let address = self.gpr[rs].wrapping_add(signed_immediate) as u32;
                let value = EeMemory::read_u8(ram, address)?;
                self.write_gpr(
                    rt,
                    if opcode == 0x20 {
                        (value as i8 as i64) as u64
                    } else {
                        value as u64
                    },
                );
            }
            0x21 | 0x25 => {
                let address = self.gpr[rs].wrapping_add(signed_immediate) as u32;
                let value = EeMemory::read_u16(ram, address)?;
                self.write_gpr(
                    rt,
                    if opcode == 0x21 {
                        (value as i16 as i64) as u64
                    } else {
                        value as u64
                    },
                );
            }
            0x23 => {
                let address = self.gpr[rs].wrapping_add(signed_immediate) as u32;
                self.write_gpr(rt, EeMemory::read_u32(ram, address)? as i32 as i64 as u64);
            }
            0x28 => {
                let address = self.gpr[rs].wrapping_add(signed_immediate) as u32;
                EeMemory::write_u8(ram, address, self.gpr[rt] as u8)?;
            }
            0x29 => {
                let address = self.gpr[rs].wrapping_add(signed_immediate) as u32;
                EeMemory::write_u16(ram, address, self.gpr[rt] as u16)?;
            }
            0x2b => {
                let address = self.gpr[rs].wrapping_add(signed_immediate) as u32;
                EeMemory::write_u32(ram, address, self.gpr[rt] as u32)?;
            }
            _ => return Err(EeError::Unsupported { pc, instruction }),
        }
        if let Some(target) = branch_from_previous {
            self.pc = target;
        }
        self.gpr[0] = 0;
        Ok(())
    }

    fn write_gpr(&mut self, index: usize, value: u64) {
        if index != 0 {
            self.gpr[index] = value;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn addiu_and_zero_register() {
        let mut ram = MemoryRegion::new(32);
        ram.write_u32(0, (9 << 26) | (1 << 16) | 7).unwrap();
        let mut cpu = EeCpu {
            pc: 0,
            ..EeCpu::default()
        };
        cpu.step(&mut ram).unwrap();
        assert_eq!(cpu.gpr[1], 7);
        assert_eq!(cpu.gpr[0], 0);
    }
    #[test]
    fn store_then_load_word() {
        let mut ram = MemoryRegion::new(128);
        ram.write_u32(0, (0x2b << 26) | (1 << 16) | 64).unwrap();
        ram.write_u32(4, (0x23 << 26) | (2 << 16) | 64).unwrap();
        let mut cpu = EeCpu {
            pc: 0,
            ..EeCpu::default()
        };
        cpu.gpr[1] = 0x1234_abcd;
        cpu.step(&mut ram).unwrap();
        cpu.step(&mut ram).unwrap();
        assert_eq!(cpu.gpr[2], 0x1234_abcd);
    }
    #[test]
    fn branch_executes_delay_slot_before_target() {
        let mut ram = MemoryRegion::new(64);
        ram.write_u32(0, (0x04 << 26) | (1 << 21) | (1 << 16) | 2)
            .unwrap();
        ram.write_u32(4, (9 << 26) | (2 << 16) | 7).unwrap();
        ram.write_u32(12, (9 << 26) | (3 << 16) | 9).unwrap();
        let mut cpu = EeCpu {
            pc: 0,
            ..EeCpu::default()
        };
        cpu.step(&mut ram).unwrap();
        assert_eq!(cpu.pc, 4);
        cpu.step(&mut ram).unwrap();
        assert_eq!(cpu.pc, 12);
        assert_eq!(cpu.gpr[2], 7);
        cpu.step(&mut ram).unwrap();
        assert_eq!(cpu.gpr[3], 9);
    }
    #[test]
    fn executes_through_ee_bus_mapping() {
        let mut bus = ps2_bus::Ps2Bus::default();
        bus.memory
            .ee_ram
            .write_u32(0, (9 << 26) | (1 << 16) | 42)
            .unwrap();
        let mut cpu = EeCpu {
            pc: 0,
            ..EeCpu::default()
        };
        cpu.step(&mut bus).unwrap();
        assert_eq!(cpu.gpr[1], 42);
    }
    #[test]
    fn bltz_executes_delay_slot_and_takes_branch() {
        let mut ram = MemoryRegion::new(64);
        ram.write_u32(0, (0x01 << 26) | (1 << 21) | 2).unwrap();
        ram.write_u32(4, (9 << 26) | (2 << 16) | 7).unwrap();
        ram.write_u32(12, (9 << 26) | (3 << 16) | 9).unwrap();
        let mut cpu = EeCpu {
            pc: 0,
            ..EeCpu::default()
        };
        cpu.gpr[1] = u64::MAX;
        cpu.step(&mut ram).unwrap();
        cpu.step(&mut ram).unwrap();
        assert_eq!(cpu.pc, 12);
        assert_eq!(cpu.gpr[2], 7);
        cpu.step(&mut ram).unwrap();
        assert_eq!(cpu.gpr[3], 9);
    }

    #[test]
    fn bltzal_links_only_when_branch_is_taken() {
        let instruction = (0x01 << 26) | (1 << 21) | (16 << 16) | 2;
        let mut ram = MemoryRegion::new(32);
        ram.write_u32(0, instruction).unwrap();
        let mut cpu = EeCpu {
            pc: 0,
            ..EeCpu::default()
        };
        cpu.gpr[1] = 1;
        cpu.step(&mut ram).unwrap();
        assert_eq!(cpu.gpr[31], 0);
        assert_eq!(cpu.pending_branch, None);
        cpu.pc = 0;
        cpu.gpr[1] = u64::MAX;
        cpu.step(&mut ram).unwrap();
        assert_eq!(cpu.gpr[31], 8);
        assert_eq!(cpu.pending_branch, Some(12));
    }

    #[test]
    fn word_arithmetic_sign_extends_results_to_64_bits() {
        let mut ram = MemoryRegion::new(32);
        // addiu $t0, $zero, -1; addu $t1, $t0, $zero; lui $t2, 0x8000
        ram.write_u32(0, (0x09 << 26) | (8 << 16) | 0xffff).unwrap();
        ram.write_u32(4, (8 << 21) | (9 << 11) | 0x21).unwrap();
        ram.write_u32(8, (0x0f << 26) | (10 << 16) | 0x8000)
            .unwrap();
        let mut cpu = EeCpu {
            pc: 0,
            ..EeCpu::default()
        };
        cpu.step(&mut ram).unwrap();
        assert_eq!(cpu.gpr[8], u64::MAX);
        cpu.step(&mut ram).unwrap();
        assert_eq!(cpu.gpr[9], u64::MAX);
        cpu.step(&mut ram).unwrap();
        assert_eq!(cpu.gpr[10], 0xffff_ffff_8000_0000);
    }

    #[test]
    fn variable_shifts_and_hi_lo_moves_work() {
        let mut ram = MemoryRegion::new(32);
        // sllv $t0,$t1,$t2; mtlo $t0; mflo $t3
        ram.write_u32(0, (0x0a << 21) | (9 << 16) | (8 << 11) | 0x04)
            .unwrap();
        ram.write_u32(4, (8 << 21) | 0x13).unwrap();
        ram.write_u32(8, (11 << 11) | 0x12).unwrap();
        let mut cpu = EeCpu {
            pc: 0,
            ..EeCpu::default()
        };
        cpu.gpr[9] = 3;
        cpu.gpr[10] = 2;
        cpu.step(&mut ram).unwrap();
        assert_eq!(cpu.gpr[8], 12);
        cpu.step(&mut ram).unwrap();
        cpu.step(&mut ram).unwrap();
        assert_eq!(cpu.gpr[11], 12);
    }

    #[test]
    fn byte_and_halfword_load_store_sign_extension() {
        let mut ram = MemoryRegion::new(32);
        // sb $t0,16($zero); lb $t1,16($zero); lbu $t2,16($zero)
        ram.write_u32(0, (0x28 << 26) | (8 << 16) | 16).unwrap();
        ram.write_u32(4, (0x20 << 26) | (9 << 16) | 16).unwrap();
        ram.write_u32(8, (0x24 << 26) | (10 << 16) | 16).unwrap();
        let mut cpu = EeCpu {
            pc: 0,
            ..EeCpu::default()
        };
        cpu.gpr[8] = 0x80;
        cpu.step(&mut ram).unwrap();
        cpu.step(&mut ram).unwrap();
        cpu.step(&mut ram).unwrap();
        assert_eq!(cpu.gpr[9], u64::MAX - 127);
        assert_eq!(cpu.gpr[10], 0x80);
    }

    #[test]
    fn word_multiply_and_divide_update_hi_lo() {
        let mut ram = MemoryRegion::new(32);
        // MULT $t0,$t1; MFLO $t2; MFHI $t3; DIV $t0,$t1
        ram.write_u32(0, (8 << 21) | (9 << 16) | 0x18).unwrap();
        ram.write_u32(4, (10 << 11) | 0x12).unwrap();
        ram.write_u32(8, (11 << 11) | 0x10).unwrap();
        ram.write_u32(12, (8 << 21) | (9 << 16) | 0x1a).unwrap();
        let mut cpu = EeCpu {
            pc: 0,
            ..EeCpu::default()
        };
        cpu.gpr[8] = (-21i32) as u64;
        cpu.gpr[9] = 6;
        cpu.step(&mut ram).unwrap();
        assert_eq!(cpu.lo, (-126i32) as i64 as u64);
        assert_eq!(cpu.hi, u64::MAX);
        cpu.step(&mut ram).unwrap();
        cpu.step(&mut ram).unwrap();
        assert_eq!(cpu.gpr[10], (-126i32) as i64 as u64);
        assert_eq!(cpu.gpr[11], u64::MAX);
        cpu.step(&mut ram).unwrap();
        assert_eq!(cpu.lo, (-3i32) as i64 as u64);
        assert_eq!(cpu.hi, (-3i32) as i64 as u64);
    }

    #[test]
    fn unsigned_word_multiply_splits_product_into_hi_lo() {
        let mut ram = MemoryRegion::new(16);
        ram.write_u32(0, (8 << 21) | (9 << 16) | 0x19).unwrap();
        let mut cpu = EeCpu {
            pc: 0,
            ..EeCpu::default()
        };
        cpu.gpr[8] = 0xffff_ffff;
        cpu.gpr[9] = 2;
        cpu.step(&mut ram).unwrap();
        assert_eq!(cpu.lo, u64::MAX - 1);
        assert_eq!(cpu.hi, 1);
    }

    #[test]
    fn unsigned_word_divide_handles_normal_and_zero_divisors() {
        let mut ram = MemoryRegion::new(16);
        // DIVU $t0,$t1
        ram.write_u32(0, (8 << 21) | (9 << 16) | 0x1b).unwrap();
        let mut cpu = EeCpu {
            pc: 0,
            ..EeCpu::default()
        };

        cpu.gpr[8] = 100;
        cpu.gpr[9] = 9;
        cpu.step(&mut ram).unwrap();
        assert_eq!(cpu.lo, 11);
        assert_eq!(cpu.hi, 1);

        // R5900 word results are sign-extended to the EE's 64-bit GPR width.
        cpu.pc = 0;
        cpu.gpr[8] = 0x8000_0000;
        cpu.gpr[9] = 0;
        cpu.step(&mut ram).unwrap();
        assert_eq!(cpu.lo, u64::MAX);
        assert_eq!(cpu.hi, 0xffff_ffff_8000_0000);
    }

    #[test]
    fn unsupported_instruction_is_reported() {
        let mut ram = MemoryRegion::new(16);
        ram.write_u32(0, 0xfc00_0000).unwrap();
        let mut cpu = EeCpu {
            pc: 0,
            ..EeCpu::default()
        };
        assert!(matches!(
            cpu.step(&mut ram),
            Err(EeError::Unsupported { .. })
        ));
    }
}
