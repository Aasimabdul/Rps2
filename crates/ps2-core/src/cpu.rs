use crate::memory::{Memory, MemoryError};
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CpuError {
    UnsupportedInstruction { pc: u32, instruction: u32 },
    Memory(MemoryError),
}

impl From<MemoryError> for CpuError {
    fn from(value: MemoryError) -> Self {
        Self::Memory(value)
    }
}

impl fmt::Display for CpuError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnsupportedInstruction { pc, instruction } => write!(
                f,
                "unsupported instruction {instruction:#010x} at PC {pc:#010x}"
            ),
            Self::Memory(error) => write!(f, "{error}"),
        }
    }
}
impl std::error::Error for CpuError {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StepOutcome {
    Executed,
    Halted,
}

/// Minimal MIPS-like state for synthetic tests.
/// Not cycle-accurate and not a PS2 Emotion Engine implementation.
#[derive(Debug, Clone, Default)]
pub struct Cpu {
    pub gpr: [u64; 32],
    pub hi: u64,
    pub lo: u64,
    pub pc: u32,
    halted: bool,
}

impl Cpu {
    pub fn new(entry_pc: u32) -> Self {
        Self {
            pc: entry_pc,
            ..Self::default()
        }
    }
    pub fn is_halted(&self) -> bool {
        self.halted
    }

    /// Executes one instruction from synthetic test memory.
    /// Supported subset: SPECIAL ADDU/SUBU, ADDIU, ORI, LUI, LW, SW, BEQ, BNE, J.
    /// Branch delay slots and exception semantics are not implemented.
    pub fn step(&mut self, memory: &mut Memory) -> Result<StepOutcome, CpuError> {
        if self.halted {
            return Ok(StepOutcome::Halted);
        }

        let current_pc = self.pc;
        let instruction = memory.read_u32(current_pc)?;
        self.pc = self.pc.wrapping_add(4);

        let opcode = instruction >> 26;
        let rs = ((instruction >> 21) & 0x1f) as usize;
        let rt = ((instruction >> 16) & 0x1f) as usize;
        let rd = ((instruction >> 11) & 0x1f) as usize;
        let immediate = instruction as u16;
        let signed_imm = immediate as i16 as i64;

        match opcode {
            0x00 => match instruction & 0x3f {
                0x21 => self.write_gpr(rd, self.gpr[rs].wrapping_add(self.gpr[rt])),
                0x23 => self.write_gpr(rd, self.gpr[rs].wrapping_sub(self.gpr[rt])),
                0x00 if instruction == 0 => {} // NOP
                _ => {
                    return Err(CpuError::UnsupportedInstruction {
                        pc: current_pc,
                        instruction,
                    })
                }
            },
            0x09 => self.write_gpr(rt, self.gpr[rs].wrapping_add(signed_imm as u64)),
            0x0d => self.write_gpr(rt, self.gpr[rs] | immediate as u64),
            0x0f => self.write_gpr(rt, (immediate as u64) << 16),
            0x23 => {
                let address = self.gpr[rs].wrapping_add(signed_imm as u64) as u32;
                let value = memory.read_u32(address)? as i32 as i64 as u64;
                self.write_gpr(rt, value);
            }
            0x2b => {
                let address = self.gpr[rs].wrapping_add(signed_imm as u64) as u32;
                memory.write_u32(address, self.gpr[rt] as u32)?;
            }
            0x04 | 0x05 => {
                let equal = self.gpr[rs] == self.gpr[rt];
                let take = if opcode == 0x04 { equal } else { !equal };
                if take {
                    self.pc = self.pc.wrapping_add(((signed_imm as i32) << 2) as u32);
                }
            }
            0x02 => {
                self.pc = (self.pc & 0xf000_0000) | ((instruction & 0x03ff_ffff) << 2);
            }
            _ => {
                return Err(CpuError::UnsupportedInstruction {
                    pc: current_pc,
                    instruction,
                })
            }
        }

        self.gpr[0] = 0;
        Ok(StepOutcome::Executed)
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

    fn encode_i(op: u32, rs: u32, rt: u32, imm: i16) -> u32 {
        (op << 26) | (rs << 21) | (rt << 16) | (imm as u16 as u32)
    }

    #[test]
    fn addiu_sign_extends_and_preserves_zero_register() {
        let mut mem = Memory::new(64);
        mem.write_u32(0, encode_i(0x09, 0, 1, -1)).unwrap();
        let mut cpu = Cpu::new(0);
        cpu.step(&mut mem).unwrap();
        assert_eq!(cpu.gpr[1], u64::MAX);
        assert_eq!(cpu.gpr[0], 0);
    }

    #[test]
    fn ori_and_lui_work_for_synthetic_program() {
        let mut mem = Memory::new(64);
        mem.write_u32(0, encode_i(0x0f, 0, 1, 0x1234)).unwrap();
        mem.write_u32(4, encode_i(0x0d, 1, 2, 0x5678)).unwrap();
        let mut cpu = Cpu::new(0);
        cpu.step(&mut mem).unwrap();
        cpu.step(&mut mem).unwrap();
        assert_eq!(cpu.gpr[1], 0x1234_0000);
        assert_eq!(cpu.gpr[2], 0x1234_5678);
    }

    #[test]
    fn sw_then_lw_round_trip() {
        let mut mem = Memory::new(256);
        mem.write_u32(0, encode_i(0x2b, 0, 1, 64)).unwrap();
        mem.write_u32(4, encode_i(0x23, 0, 2, 64)).unwrap();
        let mut cpu = Cpu::new(0);
        cpu.gpr[1] = 0xfeed_beef;
        cpu.step(&mut mem).unwrap();
        cpu.step(&mut mem).unwrap();
        assert_eq!(cpu.gpr[2] as u32, 0xfeed_beef);
    }

    #[test]
    fn unsupported_instruction_returns_error() {
        let mut mem = Memory::new(16);
        mem.write_u32(0, 0xfc00_0000).unwrap();
        let mut cpu = Cpu::new(0);
        assert!(matches!(
            cpu.step(&mut mem),
            Err(CpuError::UnsupportedInstruction { .. })
        ));
    }
}
