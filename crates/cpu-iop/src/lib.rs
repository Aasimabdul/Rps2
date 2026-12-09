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
            // R3000A COP0 moves and RFE status-stack restore.
            0x10 => match rs {
                0x00 => self.write_gpr(rt, self.cop0[rd]), // MFC0
                0x04 => self.cop0[rd] = self.gpr[rt],      // MTC0
                0x10 if instruction & 0x3f == 0x10 => {
                    // RFE restores the previous KU/IE pair (Status bits 5:2) into bits 3:0.
                    let status = self.cop0[12];
                    self.cop0[12] = (status & !0x0f) | ((status >> 2) & 0x0f);
                }
                _ => return Err(IopError::Unsupported { pc, instruction }),
            },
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
                self.write_gpr(rt, IopMemory::read_u32(ram, address)?);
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
                IopMemory::write_u16(ram, address, self.gpr[rt] as u16)?;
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
                IopMemory::write_u32(ram, address, self.gpr[rt])?;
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
            _ => return Err(IopError::Unsupported { pc, instruction }),
        }
        if let Some(target) = branch_from_previous {
            self.pc = target;
        }
        self.gpr[0] = 0;
        Ok(())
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
    fn cop0_moves_and_rfe_status_stack_are_supported() {
        let mut ram = MemoryRegion::new(16);
        // MFC0 $t0, Status; MTC0 $t1, Status; RFE
        ram.write_u32(0, (0x10 << 26) | (0 << 21) | (8 << 16) | (12 << 11))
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
