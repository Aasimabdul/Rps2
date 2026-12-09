//! Early IOP R3000A interpreter subset. General exception coverage and COP2 remain incomplete.
use ps2_memory::{MemoryError, MemoryRegion};
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IopError {
    Memory(MemoryError),
    Bus(String),
    Unsupported { pc: u32, instruction: u32 },
}
impl From<MemoryError> for IopError {
    fn from(error: MemoryError) -> Self {
        Self::Memory(error)
    }
}
impl fmt::Display for IopError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Memory(error) => write!(f, "{error}"),
            Self::Bus(error) => write!(f, "bus access failed: {error}"),
            Self::Unsupported { pc, instruction } => write!(
                f,
                "unsupported IOP instruction {instruction:#010x} at {pc:#010x}"
            ),
        }
    }
}
impl std::error::Error for IopError {}

/// Memory interface consumed by the IOP interpreter.
pub trait IopMemory {
    fn read_u32(&self, address: u32) -> Result<u32, IopError>;
    fn write_u32(&mut self, address: u32, value: u32) -> Result<(), IopError>;

    fn read_u8(&self, address: u32) -> Result<u8, IopError> {
        let word = self.read_u32(address & !3)?;
        Ok((word >> ((address & 3) * 8)) as u8)
    }
    fn read_u16(&self, address: u32) -> Result<u16, IopError> {
        if address & 1 != 0 {
            return Err(IopError::Memory(MemoryError::UnalignedHalfword { address }));
        }
        let word = self.read_u32(address & !3)?;
        Ok((word >> ((address & 2) * 8)) as u16)
    }
    fn write_u8(&mut self, address: u32, value: u8) -> Result<(), IopError> {
        let base = address & !3;
        let shift = (address & 3) * 8;
        let old = self.read_u32(base)?;
        self.write_u32(base, (old & !(0xff << shift)) | ((value as u32) << shift))
    }
    fn write_u16(&mut self, address: u32, value: u16) -> Result<(), IopError> {
        if address & 1 != 0 {
            return Err(IopError::Memory(MemoryError::UnalignedHalfword { address }));
        }
        let base = address & !3;
        let shift = (address & 2) * 8;
        let old = self.read_u32(base)?;
        self.write_u32(base, (old & !(0xffff << shift)) | ((value as u32) << shift))
    }
}
impl IopMemory for MemoryRegion {
    fn read_u32(&self, address: u32) -> Result<u32, IopError> {
        MemoryRegion::read_u32(self, address).map_err(IopError::Memory)
    }
    fn write_u32(&mut self, address: u32, value: u32) -> Result<(), IopError> {
        MemoryRegion::write_u32(self, address, value).map_err(IopError::Memory)
    }
}
impl IopMemory for ps2_bus::Ps2Bus {
    fn read_u32(&self, address: u32) -> Result<u32, IopError> {
        self.read_iop_u32(address)
            .map_err(|e| IopError::Bus(e.to_string()))
    }
    fn write_u32(&mut self, address: u32, value: u32) -> Result<(), IopError> {
        self.write_iop_u32(address, value)
            .map_err(|e| IopError::Bus(e.to_string()))
    }
}

#[derive(Debug, Clone)]
pub struct IopCpu {
    pub gpr: [u32; 32],
    pub hi: u32,
    pub lo: u32,
    pub pc: u32,
    pub pending_branch: Option<u32>,
    pub cop0: [u32; 32],
    /// Number of `step` calls that returned `Ok`, including steps that entered
    /// an exception. Steps that returned `Err` are not counted.
    pub instructions_executed: u64,
}

/// Cycles charged per executed step by the deterministic timing model.
///
/// This is an intentionally approximate, fixed cost. It does not model memory
/// wait states, cache behavior, bus contention, or multiply/divide latency, so
/// it must not be read as R3000A hardware timing.
pub const CYCLES_PER_INSTRUCTION: u64 = 1;

impl Default for IopCpu {
    fn default() -> Self {
        Self {
            gpr: [0; 32],
            hi: 0,
            lo: 0,
            pc: 0xbfc0_0000,
            pending_branch: None,
            cop0: [0; 32],
            instructions_executed: 0,
        }
    }
}
impl IopCpu {
    /// Execute one instruction, including the MIPS branch delay slot.
    ///
    /// Increments `instructions_executed` when the step returns `Ok`.
    pub fn step(&mut self, ram: &mut impl IopMemory) -> Result<(), IopError> {
        self.step_inner(ram)?;
        self.instructions_executed = self.instructions_executed.wrapping_add(1);
        Ok(())
    }

    /// Cycles elapsed under the fixed [`CYCLES_PER_INSTRUCTION`] model.
    pub fn cycles(&self) -> u64 {
        self.instructions_executed
            .wrapping_mul(CYCLES_PER_INSTRUCTION)
    }

    /// FNV-1a 64 hash of the architectural state (GPRs, HI/LO, PC, pending
    /// branch, COP0). Little-endian fields in a fixed order after the domain
    /// tag `IOPCPU1\0`. Execution counters are excluded and compared separately.
    pub fn state_hash(&self) -> u64 {
        let mut hasher = ps2_hash::Fnv1a64::new();
        hasher.write_bytes(b"IOPCPU1\0");
        for value in self.gpr {
            hasher.write_u32(value);
        }
        hasher.write_u32(self.hi);
        hasher.write_u32(self.lo);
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
        hasher.finish()
    }

    fn step_inner(&mut self, ram: &mut impl IopMemory) -> Result<(), IopError> {
        let pc = self.pc;
        let mut branch_from_previous = self.pending_branch.take();
        if pc & 3 != 0 {
            self.enter_exception(pc, 4, branch_from_previous.is_some());
            self.gpr[0] = 0;
            return Ok(());
        }
        let instruction = IopMemory::read_u32(ram, pc)?;
        self.pc = self.pc.wrapping_add(4);
        let opcode = instruction >> 26;
        let rs = ((instruction >> 21) & 31) as usize;
        let rt = ((instruction >> 16) & 31) as usize;
        let rd = ((instruction >> 11) & 31) as usize;
        let shift = (instruction >> 6) & 31;
        let immediate = instruction as u16;
        let signed_immediate = immediate as i16 as i32 as u32;
        match opcode {
            0x00 => match instruction & 63 {
                0x00 => self.write_gpr(rd, self.gpr[rt] << shift),
                0x04 => self.write_gpr(rd, self.gpr[rt] << (self.gpr[rs] & 31)),
                0x02 => self.write_gpr(rd, self.gpr[rt] >> shift),
                0x06 => self.write_gpr(rd, self.gpr[rt] >> (self.gpr[rs] & 31)),
                0x03 => self.write_gpr(rd, ((self.gpr[rt] as i32) >> shift) as u32),
                0x07 => self.write_gpr(rd, ((self.gpr[rt] as i32) >> (self.gpr[rs] & 31)) as u32),
                0x10 => self.write_gpr(rd, self.hi),
                0x12 => self.write_gpr(rd, self.lo),
                0x11 => self.hi = self.gpr[rs],
                0x13 => self.lo = self.gpr[rs],
                // R3000A MULT/MULTU write the full 64-bit product to HI:LO.
                0x18 => {
                    let product = (self.gpr[rs] as i32 as i64)
                        .wrapping_mul(self.gpr[rt] as i32 as i64)
                        as u64;
                    self.lo = product as u32;
                    self.hi = (product >> 32) as u32;
                }
                0x19 => {
                    let product = (self.gpr[rs] as u64) * (self.gpr[rt] as u64);
                    self.lo = product as u32;
                    self.hi = (product >> 32) as u32;
                }
                // R3000A defines useful HI/LO results for division by zero.
                0x1a => {
                    let numerator = self.gpr[rs] as i32;
                    let denominator = self.gpr[rt] as i32;
                    if denominator == 0 {
                        self.hi = numerator as u32;
                        self.lo = if numerator < 0 { 1 } else { u32::MAX };
                    } else if numerator == i32::MIN && denominator == -1 {
                        self.hi = 0;
                        self.lo = i32::MIN as u32;
                    } else {
                        self.hi = (numerator % denominator) as u32;
                        self.lo = (numerator / denominator) as u32;
                    }
                }
                0x1b => {
                    let numerator = self.gpr[rs];
                    let denominator = self.gpr[rt];
                    if denominator == 0 {
                        self.hi = numerator;
                        self.lo = u32::MAX;
                    } else {
                        self.hi = numerator % denominator;
                        self.lo = numerator / denominator;
                    }
                }
                0x08 => self.pending_branch = Some(self.gpr[rs]),
                0x0c => {
                    self.enter_exception(pc, 8, branch_from_previous.is_some());
                    branch_from_previous = None;
                }
                0x0d => {
                    self.enter_exception(pc, 9, branch_from_previous.is_some());
                    branch_from_previous = None;
                }
                0x09 => {
                    self.write_gpr(rd, self.pc.wrapping_add(4));
                    self.pending_branch = Some(self.gpr[rs]);
                }
                0x20 => {
                    let (value, overflow) =
                        (self.gpr[rs] as i32).overflowing_add(self.gpr[rt] as i32);
                    if overflow {
                        self.enter_exception(pc, 12, branch_from_previous.is_some());
                        branch_from_previous = None;
                    } else {
                        self.write_gpr(rd, value as u32);
                    }
                }
                0x21 => self.write_gpr(rd, self.gpr[rs].wrapping_add(self.gpr[rt])),
                0x22 => {
                    let (value, overflow) =
                        (self.gpr[rs] as i32).overflowing_sub(self.gpr[rt] as i32);
                    if overflow {
                        self.enter_exception(pc, 12, branch_from_previous.is_some());
                        branch_from_previous = None;
                    } else {
                        self.write_gpr(rd, value as u32);
                    }
                }
                0x23 => self.write_gpr(rd, self.gpr[rs].wrapping_sub(self.gpr[rt])),
                0x24 => self.write_gpr(rd, self.gpr[rs] & self.gpr[rt]),
                0x25 => self.write_gpr(rd, self.gpr[rs] | self.gpr[rt]),
                0x26 => self.write_gpr(rd, self.gpr[rs] ^ self.gpr[rt]),
                0x27 => self.write_gpr(rd, !(self.gpr[rs] | self.gpr[rt])),
                0x2a => self.write_gpr(rd, ((self.gpr[rs] as i32) < (self.gpr[rt] as i32)) as u32),
                0x2b => self.write_gpr(rd, (self.gpr[rs] < self.gpr[rt]) as u32),
                _ => {
                    self.enter_exception(pc, 10, branch_from_previous.is_some());
                    branch_from_previous = None;
                }
            },
            0x02 | 0x03 => {
                if opcode == 0x03 {
                    self.write_gpr(31, self.pc.wrapping_add(4));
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
                let value = self.gpr[rs] as i32;
                let is_negative = value < 0;
                let take = match rt {
                    0 | 16 => is_negative,
                    1 | 17 => !is_negative,
                    _ => {
                        self.enter_exception(pc, 10, branch_from_previous.is_some());
                        branch_from_previous = None;
                        false
                    }
                };
                if take {
                    if rt == 16 || rt == 17 {
                        self.write_gpr(31, self.pc.wrapping_add(4));
                    }
                    self.pending_branch = Some(
                        self.pc
                            .wrapping_add(((immediate as i16 as i32) << 2) as u32),
                    );
                }
            }
            0x06 | 0x07 => {
                let value = self.gpr[rs] as i32;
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
            // The IOP has COP0 but no usable COP1/COP2/COP3; attempting
            // those instructions raises Coprocessor Unusable (ExcCode 11).
            0x11..=0x13 => {
                self.enter_exception(pc, 11, branch_from_previous.is_some());
                // Cause.CE identifies the unusable coprocessor (COP1=1, COP2=2, COP3=3).
                self.cop0[13] = (self.cop0[13] & !(0x3 << 28)) | ((opcode - 0x10) << 28);
                branch_from_previous = None;
            }
            // R3000A COP0 moves and RFE status-stack restore.
            0x10 => match rs {
                0x00 => self.write_gpr(rt, self.cop0[rd]), // MFC0
                0x04 => self.cop0[rd] = self.gpr[rt],      // MTC0
                0x10 if instruction & 0x3f == 0x10 => {
                    // RFE restores Status bits 5:2 into bits 3:0.
                    let status = self.cop0[12];
                    self.cop0[12] = (status & !0x0f) | ((status >> 2) & 0x0f);
                }
                _ => {
                    self.enter_exception(pc, 10, branch_from_previous.is_some());
                    branch_from_previous = None;
                }
            },
            0x08 => {
                let (value, overflow) =
                    (self.gpr[rs] as i32).overflowing_add(signed_immediate as i32);
                if overflow {
                    self.enter_exception(pc, 12, branch_from_previous.is_some());
                    branch_from_previous = None;
                } else {
                    self.write_gpr(rt, value as u32);
                }
            }
            0x09 => self.write_gpr(rt, self.gpr[rs].wrapping_add(signed_immediate)),
            0x0a => self.write_gpr(
                rt,
                ((self.gpr[rs] as i32) < (signed_immediate as i32)) as u32,
            ),
            0x0b => self.write_gpr(rt, (self.gpr[rs] < signed_immediate) as u32),
            0x0c => self.write_gpr(rt, self.gpr[rs] & immediate as u32),
            0x0d => self.write_gpr(rt, self.gpr[rs] | immediate as u32),
            0x0e => self.write_gpr(rt, self.gpr[rs] ^ immediate as u32),
            0x0f => self.write_gpr(rt, (immediate as u32) << 16),
            0x20 | 0x24 => {
                let address = self.gpr[rs].wrapping_add(signed_immediate);
                let value = IopMemory::read_u8(ram, address)?;
                self.write_gpr(
                    rt,
                    if opcode == 0x20 {
                        value as i8 as i32 as u32
                    } else {
                        value as u32
                    },
                );
            }
            0x21 | 0x25 => {
                let address = self.gpr[rs].wrapping_add(signed_immediate);
                if address & 1 != 0 {
                    self.enter_exception(pc, 4, branch_from_previous.is_some());
                    branch_from_previous = None;
                } else {
                    let value = IopMemory::read_u16(ram, address)?;
                    self.write_gpr(
                        rt,
                        if opcode == 0x21 {
                            value as i16 as i32 as u32
                        } else {
                            value as u32
                        },
                    );
                }
            }
            0x22 => {
                // LWL merges the addressed word's left side into the high
                // bytes of rt, preserving untouched low bytes.
                let address = self.gpr[rs].wrapping_add(signed_immediate);
                let word = IopMemory::read_u32(ram, address & !3)?;
                let shift = (3 - (address & 3)) * 8;
                let preserve = if shift == 0 { 0 } else { (1u32 << shift) - 1 };
                self.write_gpr(rt, (self.gpr[rt] & preserve) | (word << shift));
            }
            0x23 => {
                let address = self.gpr[rs].wrapping_add(signed_immediate);
                if address & 3 != 0 {
                    self.enter_exception(pc, 4, branch_from_previous.is_some());
                    branch_from_previous = None;
                } else {
                    self.write_gpr(rt, IopMemory::read_u32(ram, address)?);
                }
            }
            0x26 => {
                // LWR merges the addressed word's right side into the low
                // bytes of rt, preserving untouched high bytes.
                let address = self.gpr[rs].wrapping_add(signed_immediate);
                let word = IopMemory::read_u32(ram, address & !3)?;
                let shift = (address & 3) * 8;
                let preserve = if shift == 0 {
                    0
                } else {
                    u32::MAX << (32 - shift)
                };
                self.write_gpr(rt, (self.gpr[rt] & preserve) | (word >> shift));
            }
            0x28 => {
                let address = self.gpr[rs].wrapping_add(signed_immediate);
                IopMemory::write_u8(ram, address, self.gpr[rt] as u8)?;
            }
            0x29 => {
                let address = self.gpr[rs].wrapping_add(signed_immediate);
                if address & 1 != 0 {
                    self.enter_exception(pc, 5, branch_from_previous.is_some());
                    branch_from_previous = None;
                } else {
                    IopMemory::write_u16(ram, address, self.gpr[rt] as u16)?;
                }
            }
            0x2a => {
                // SWL writes the high register bytes into low-addressed lanes.
                let address = self.gpr[rs].wrapping_add(signed_immediate);
                let base = address & !3;
                let shift = (3 - (address & 3)) * 8;
                let byte_count = (address & 3) + 1;
                let preserve = if byte_count == 4 {
                    0
                } else {
                    u32::MAX << (byte_count * 8)
                };
                let old = IopMemory::read_u32(ram, base)?;
                IopMemory::write_u32(ram, base, (old & preserve) | (self.gpr[rt] >> shift))?;
            }
            0x2b => {
                let address = self.gpr[rs].wrapping_add(signed_immediate);
                if address & 3 != 0 {
                    self.enter_exception(pc, 5, branch_from_previous.is_some());
                    branch_from_previous = None;
                } else {
                    IopMemory::write_u32(ram, address, self.gpr[rt])?;
                }
            }
            0x2e => {
                // SWR writes the low register bytes into high-addressed lanes.
                let address = self.gpr[rs].wrapping_add(signed_immediate);
                let base = address & !3;
                let shift = (address & 3) * 8;
                let preserve = if shift == 0 { 0 } else { (1u32 << shift) - 1 };
                let old = IopMemory::read_u32(ram, base)?;
                IopMemory::write_u32(ram, base, (old & preserve) | (self.gpr[rt] << shift))?;
            }
            _ => {
                self.enter_exception(pc, 10, branch_from_previous.is_some());
                branch_from_previous = None;
            }
        }
        if let Some(target) = branch_from_previous {
            self.pc = target;
        }
        self.gpr[0] = 0;
        Ok(())
    }
    /// Enter an R3000A exception for an instruction at `pc`.
    fn enter_exception(&mut self, pc: u32, exception_code: u32, in_delay_slot: bool) {
        let status = self.cop0[12];
        let vector = if status & (1 << 22) != 0 {
            0xbfc0_0180
        } else {
            0x8000_0080
        };
        self.cop0[14] = if in_delay_slot {
            pc.wrapping_sub(4)
        } else {
            pc
        };
        let cause = (self.cop0[13] & !0x7c) | ((exception_code & 0x1f) << 2);
        self.cop0[13] = if in_delay_slot {
            cause | (1 << 31)
        } else {
            cause & !(1 << 31)
        };
        self.cop0[12] = (status & !0x3f) | ((status << 2) & 0x3f);
        self.pending_branch = None;
        self.pc = vector;
    }

    fn write_gpr(&mut self, index: usize, value: u32) {
        if index != 0 {
            self.gpr[index] = value;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn multiply_and_divide_write_hi_lo() {
        let mut ram = MemoryRegion::new(64);
        // MULT $t0,$t1; MFLO $t2; MFHI $t3; DIV $t0,$t1; DIVU $t0,$t1
        ram.write_u32(0, (8 << 21) | (9 << 16) | 0x18).unwrap();
        ram.write_u32(4, (10 << 11) | 0x12).unwrap();
        ram.write_u32(8, (11 << 11) | 0x10).unwrap();
        ram.write_u32(12, (8 << 21) | (9 << 16) | 0x1a).unwrap();
        ram.write_u32(16, (8 << 21) | (9 << 16) | 0x1b).unwrap();
        let mut cpu = IopCpu {
            pc: 0,
            ..IopCpu::default()
        };
        cpu.gpr[8] = (-21i32) as u32;
        cpu.gpr[9] = 6;
        cpu.step(&mut ram).unwrap();
        assert_eq!(cpu.lo, (-126i32) as u32);
        assert_eq!(cpu.hi, u32::MAX);
        cpu.step(&mut ram).unwrap();
        cpu.step(&mut ram).unwrap();
        assert_eq!(cpu.gpr[10], (-126i32) as u32);
        assert_eq!(cpu.gpr[11], u32::MAX);
        cpu.step(&mut ram).unwrap();
        assert_eq!(cpu.lo, (-3i32) as u32);
        assert_eq!(cpu.hi, (-3i32) as u32);
        cpu.step(&mut ram).unwrap();
        assert_eq!(cpu.lo, 715_827_879);
        assert_eq!(cpu.hi, 1);
    }

    #[test]
    fn division_by_zero_has_defined_r3000_results() {
        let mut ram = MemoryRegion::new(16);
        // DIV $t0,$t1; DIVU $t0,$t1
        ram.write_u32(0, (8 << 21) | (9 << 16) | 0x1a).unwrap();
        ram.write_u32(4, (8 << 21) | (9 << 16) | 0x1b).unwrap();
        let mut cpu = IopCpu {
            pc: 0,
            ..IopCpu::default()
        };
        cpu.gpr[8] = (-7i32) as u32;
        cpu.gpr[9] = 0;
        cpu.step(&mut ram).unwrap();
        assert_eq!(cpu.hi, (-7i32) as u32);
        assert_eq!(cpu.lo, 1);
        cpu.step(&mut ram).unwrap();
        assert_eq!(cpu.hi, (-7i32) as u32);
        assert_eq!(cpu.lo, u32::MAX);
    }

    #[test]
    fn variable_shifts_and_hi_lo_moves_work() {
        let mut ram = MemoryRegion::new(32);
        // sllv $t0,$t1,$t2; mtlo $t0; mflo $t3
        ram.write_u32(0, (10 << 21) | (9 << 16) | (8 << 11) | 0x04)
            .unwrap();
        ram.write_u32(4, (8 << 21) | 0x13).unwrap();
        ram.write_u32(8, (11 << 11) | 0x12).unwrap();
        let mut cpu = IopCpu {
            pc: 0,
            ..IopCpu::default()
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
        let mut cpu = IopCpu {
            pc: 0,
            ..IopCpu::default()
        };
        cpu.gpr[8] = 0x80;
        cpu.step(&mut ram).unwrap();
        cpu.step(&mut ram).unwrap();
        cpu.step(&mut ram).unwrap();
        assert_eq!(cpu.gpr[9], 0xffff_ff80);
        assert_eq!(cpu.gpr[10], 0x80);
    }

    #[test]
    fn addiu() {
        let mut ram = MemoryRegion::new(32);
        ram.write_u32(0, (9 << 26) | (1 << 16) | 5).unwrap();
        let mut cpu = IopCpu {
            pc: 0,
            ..IopCpu::default()
        };
        cpu.step(&mut ram).unwrap();
        assert_eq!(cpu.gpr[1], 5);
    }
    #[test]
    fn branch_executes_delay_slot_before_target() {
        let mut ram = MemoryRegion::new(64);
        ram.write_u32(0, (0x04 << 26) | (1 << 21) | (1 << 16) | 2)
            .unwrap();
        ram.write_u32(4, (9 << 26) | (2 << 16) | 7).unwrap();
        ram.write_u32(12, (9 << 26) | (3 << 16) | 9).unwrap();
        let mut cpu = IopCpu {
            pc: 0,
            ..IopCpu::default()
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
    fn executes_through_iop_bus_mapping() {
        let mut bus = ps2_bus::Ps2Bus::default();
        bus.memory
            .iop_ram
            .write_u32(0, (9 << 26) | (1 << 16) | 42)
            .unwrap();
        let mut cpu = IopCpu {
            pc: 0,
            ..IopCpu::default()
        };
        cpu.step(&mut bus).unwrap();
        assert_eq!(cpu.gpr[1], 42);
    }
    #[test]
    fn blez_executes_delay_slot_and_takes_branch() {
        let mut ram = MemoryRegion::new(64);
        ram.write_u32(0, (0x06 << 26) | (1 << 21) | 2).unwrap();
        ram.write_u32(4, (9 << 26) | (2 << 16) | 7).unwrap();
        ram.write_u32(12, (9 << 26) | (3 << 16) | 9).unwrap();
        let mut cpu = IopCpu {
            pc: 0,
            ..IopCpu::default()
        };
        cpu.gpr[1] = 0;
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
        let mut cpu = IopCpu {
            pc: 0,
            ..IopCpu::default()
        };
        cpu.gpr[1] = 1;
        cpu.step(&mut ram).unwrap();
        assert_eq!(cpu.gpr[31], 0);
        assert_eq!(cpu.pending_branch, None);
        cpu.pc = 0;
        cpu.gpr[1] = u32::MAX;
        cpu.step(&mut ram).unwrap();
        assert_eq!(cpu.gpr[31], 8);
        assert_eq!(cpu.pending_branch, Some(12));
    }

    #[test]
    fn store_then_load_word() {
        let mut ram = MemoryRegion::new(128);
        ram.write_u32(0, (0x2b << 26) | (1 << 16) | 64).unwrap();
        ram.write_u32(4, (0x23 << 26) | (2 << 16) | 64).unwrap();
        let mut cpu = IopCpu {
            pc: 0,
            ..IopCpu::default()
        };
        cpu.gpr[1] = 0x9876_5432;
        cpu.step(&mut ram).unwrap();
        cpu.step(&mut ram).unwrap();
        assert_eq!(cpu.gpr[2], 0x9876_5432);
    }
    #[test]
    fn unaligned_merge_loads_cover_all_word_offsets() {
        // Little-endian merge semantics, with the register's untouched bytes
        // initialized to a pattern that makes accidental clobbering visible.
        let lwl_expected = [0x11bb_ccdd, 0x2211_ccdd, 0x3322_11dd, 0x4433_2211];
        let lwr_expected = [0x4433_2211, 0xaa44_3322, 0xaabb_4433, 0xaabb_cc44];

        for offset in 0..4u32 {
            let mut ram = MemoryRegion::new(32);
            ram.write_u32(8, 0x4433_2211).unwrap();
            ram.write_u32(0, (0x22 << 26) | (2 << 21) | (1 << 16) | offset)
                .unwrap();
            let mut cpu = IopCpu {
                pc: 0,
                ..IopCpu::default()
            };
            cpu.gpr[2] = 8;
            cpu.gpr[1] = 0xaabb_ccdd;
            cpu.step(&mut ram).unwrap();
            assert_eq!(
                cpu.gpr[1], lwl_expected[offset as usize],
                "LWL offset {offset}"
            );
        }

        for offset in 0..4u32 {
            let mut ram = MemoryRegion::new(32);
            ram.write_u32(8, 0x4433_2211).unwrap();
            ram.write_u32(0, (0x26 << 26) | (2 << 21) | (1 << 16) | offset)
                .unwrap();
            let mut cpu = IopCpu {
                pc: 0,
                ..IopCpu::default()
            };
            cpu.gpr[2] = 8;
            cpu.gpr[1] = 0xaabb_ccdd;
            cpu.step(&mut ram).unwrap();
            assert_eq!(
                cpu.gpr[1], lwr_expected[offset as usize],
                "LWR offset {offset}"
            );
        }
    }

    #[test]
    fn unaligned_merge_stores_cover_all_word_offsets() {
        let swl_expected = [0xaabb_cc11, 0xaabb_1122, 0xaa11_2233, 0x1122_3344];
        let swr_expected = [0x1122_3344, 0x2233_44dd, 0x3344_ccdd, 0x44bb_ccdd];

        for offset in 0..4u32 {
            let mut ram = MemoryRegion::new(32);
            ram.write_u32(8, 0xaabb_ccdd).unwrap();
            ram.write_u32(0, (0x2a << 26) | (2 << 21) | (1 << 16) | offset)
                .unwrap();
            let mut cpu = IopCpu {
                pc: 0,
                ..IopCpu::default()
            };
            cpu.gpr[2] = 8;
            cpu.gpr[1] = 0x1122_3344;
            cpu.step(&mut ram).unwrap();
            assert_eq!(
                ram.read_u32(8).unwrap(),
                swl_expected[offset as usize],
                "SWL offset {offset}"
            );
        }

        for offset in 0..4u32 {
            let mut ram = MemoryRegion::new(32);
            ram.write_u32(8, 0xaabb_ccdd).unwrap();
            ram.write_u32(0, (0x2e << 26) | (2 << 21) | (1 << 16) | offset)
                .unwrap();
            let mut cpu = IopCpu {
                pc: 0,
                ..IopCpu::default()
            };
            cpu.gpr[2] = 8;
            cpu.gpr[1] = 0x1122_3344;
            cpu.step(&mut ram).unwrap();
            assert_eq!(
                ram.read_u32(8).unwrap(),
                swr_expected[offset as usize],
                "SWR offset {offset}"
            );
        }
    }

    #[test]
    fn syscall_and_break_enter_architectural_exception_vectors() {
        for (instruction, code) in [(0x0000_000c, 8), (0x0000_000d, 9)] {
            let mut ram = MemoryRegion::new(16);
            ram.write_u32(0, instruction).unwrap();
            let mut cpu = IopCpu {
                pc: 0,
                ..IopCpu::default()
            };
            cpu.cop0[12] = 0x3f;
            cpu.step(&mut ram).unwrap();
            assert_eq!(cpu.pc, 0x8000_0080);
            assert_eq!(cpu.cop0[14], 0);
            assert_eq!(cpu.cop0[13] & 0x7c, code << 2);
            assert_eq!(cpu.cop0[12] & 0x3f, 0x3c);
            assert_eq!(cpu.pending_branch, None);
        }
    }

    #[test]
    fn exception_in_branch_delay_slot_sets_bd_and_branch_epc() {
        let mut ram = MemoryRegion::new(32);
        // beq $zero,$zero,+2; syscall in the delay slot
        ram.write_u32(0, (0x04 << 26) | 2).unwrap();
        ram.write_u32(4, 0x0000_000c).unwrap();
        let mut cpu = IopCpu {
            pc: 0,
            ..IopCpu::default()
        };

        cpu.step(&mut ram).unwrap();
        assert_eq!(cpu.pending_branch, Some(12));
        cpu.step(&mut ram).unwrap();

        assert_eq!(cpu.pc, 0x8000_0080);
        assert_eq!(cpu.cop0[14], 0);
        assert_eq!(cpu.cop0[13] & 0x7c, 8 << 2);
        assert_ne!(cpu.cop0[13] & (1 << 31), 0);
        assert_eq!(cpu.pending_branch, None);
    }

    #[test]
    fn exception_outside_delay_slot_clears_stale_bd_bit() {
        let mut ram = MemoryRegion::new(16);
        ram.write_u32(0, 0x0000_000c).unwrap();
        let mut cpu = IopCpu {
            pc: 0,
            cop0: {
                let mut cop0 = [0; 32];
                cop0[13] = 1 << 31;
                cop0
            },
            ..IopCpu::default()
        };

        cpu.step(&mut ram).unwrap();

        assert_eq!(cpu.cop0[14], 0);
        assert_eq!(cpu.cop0[13] & (1 << 31), 0);
    }

    #[test]
    fn reserved_instruction_enters_exception_vector_and_sets_cause() {
        let mut ram = MemoryRegion::new(16);
        ram.write_u32(0, 0xfc00_0000).unwrap();
        let mut cpu = IopCpu {
            pc: 0,
            ..IopCpu::default()
        };
        cpu.step(&mut ram).unwrap();
        assert_eq!(cpu.pc, 0x8000_0080);
        assert_eq!(cpu.cop0[14], 0);
        assert_eq!(cpu.cop0[13] & 0x7c, 10 << 2);
    }

    #[test]
    fn boot_exception_vector_is_selected_when_bev_is_set() {
        let mut ram = MemoryRegion::new(16);
        ram.write_u32(0, 0x0000_000c).unwrap();
        let mut cpu = IopCpu {
            pc: 0,
            ..IopCpu::default()
        };
        cpu.cop0[12] = 1 << 22;
        cpu.step(&mut ram).unwrap();
        assert_eq!(cpu.pc, 0xbfc0_0180);
    }

    #[test]
    fn cop0_moves_and_rfe_status_stack_are_supported() {
        let mut ram = MemoryRegion::new(16);
        // MFC0 $t0, Status; MTC0 $t1, Status; RFE
        ram.write_u32(0, (0x10 << 26) | (8 << 16) | (12 << 11))
            .unwrap();
        ram.write_u32(4, (0x10 << 26) | (4 << 21) | (9 << 16) | (12 << 11))
            .unwrap();
        ram.write_u32(8, 0x4200_0010).unwrap();
        let mut cpu = IopCpu {
            pc: 0,
            ..IopCpu::default()
        };
        cpu.cop0[12] = 0x2d;
        cpu.step(&mut ram).unwrap();
        assert_eq!(cpu.gpr[8], 0x2d);
        cpu.gpr[9] = 0x3b;
        cpu.step(&mut ram).unwrap();
        assert_eq!(cpu.cop0[12], 0x3b);
        cpu.step(&mut ram).unwrap();
        assert_eq!(cpu.cop0[12], (0x3b & !0x0f) | ((0x3b >> 2) & 0x0f));
    }
}
