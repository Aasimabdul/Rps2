use cpu_iop::IopCpu;
use ps2_memory::MemoryRegion;

const GENERAL_EXCEPTION_VECTOR: u32 = 0x8000_0080;

fn cpu_with_instruction(instruction: u32) -> (IopCpu, MemoryRegion) {
    let mut ram = MemoryRegion::new(64);
    ram.write_u32(0, instruction).unwrap();
    (
        IopCpu {
            pc: 0,
            ..IopCpu::default()
        },
        ram,
    )
}

#[test]
fn syscall_sets_epc_cause_and_general_vector() {
    let (mut cpu, mut ram) = cpu_with_instruction(0x0000_000c);

    cpu.step(&mut ram).unwrap();

    assert_eq!(cpu.pc, GENERAL_EXCEPTION_VECTOR);
    assert_eq!(cpu.cop0[14], 0);
    assert_eq!((cpu.cop0[13] >> 2) & 0x1f, 8);
    assert_eq!(cpu.cop0[13] & (1 << 31), 0);
}

#[test]
fn reserved_instruction_enters_reserved_instruction_exception() {
    let (mut cpu, mut ram) = cpu_with_instruction(0xfc00_0000);

    cpu.step(&mut ram).unwrap();

    assert_eq!(cpu.pc, GENERAL_EXCEPTION_VECTOR);
    assert_eq!(cpu.cop0[14], 0);
    assert_eq!((cpu.cop0[13] >> 2) & 0x1f, 10);
    assert_eq!(cpu.cop0[13] & (1 << 31), 0);
}

#[test]
fn exception_in_branch_delay_slot_sets_bd_and_branch_epc() {
    let (mut cpu, mut ram) = cpu_with_instruction((0x04 << 26) | 2);
    // SYSCALL in the delay slot of BEQ $zero,$zero,+2.
    ram.write_u32(4, 0x0000_000c).unwrap();

    cpu.step(&mut ram).unwrap();
    assert_eq!(cpu.pc, 4);

    cpu.step(&mut ram).unwrap();

    assert_eq!(cpu.pc, GENERAL_EXCEPTION_VECTOR);
    assert_eq!(cpu.cop0[14], 0);
    assert_eq!((cpu.cop0[13] >> 2) & 0x1f, 8);
    assert_ne!(cpu.cop0[13] & (1 << 31), 0);
}

#[test]
fn rfe_restores_previous_status_stack_bits() {
    let instruction = (0x10 << 26) | (0x10 << 21) | 0x10;
    let (mut cpu, mut ram) = cpu_with_instruction(instruction);
    cpu.cop0[12] = 0x3c;

    cpu.step(&mut ram).unwrap();

    assert_eq!(cpu.cop0[12], 0x3f);
}

#[test]
fn break_sets_breakpoint_exception_code() {
    let (mut cpu, mut ram) = cpu_with_instruction(0x0000_000d);

    cpu.step(&mut ram).unwrap();

    assert_eq!(cpu.pc, GENERAL_EXCEPTION_VECTOR);
    assert_eq!(cpu.cop0[14], 0);
    assert_eq!((cpu.cop0[13] >> 2) & 0x1f, 9);
}

#[test]
fn bev_selects_boot_exception_vector_and_status_pushes_mode_stack() {
    let (mut cpu, mut ram) = cpu_with_instruction(0xfc00_0000);
    cpu.cop0[12] = (1 << 22) | 0b01_0110;

    cpu.step(&mut ram).unwrap();

    assert_eq!(cpu.pc, 0xbfc0_0180);
    assert_eq!(cpu.cop0[12] & 0x3f, 0b01_1000);
}

#[test]
fn cop0_mfc0_and_mtc0_move_register_values() {
    let mut ram = MemoryRegion::new(32);
    // MFC0 $t0, Status; MTC0 $t1, Status
    ram.write_u32(0, (0x10 << 26) | (8 << 16) | (12 << 11))
        .unwrap();
    ram.write_u32(4, (0x10 << 26) | (4 << 21) | (9 << 16) | (12 << 11))
        .unwrap();
    let mut cpu = IopCpu {
        pc: 0,
        ..IopCpu::default()
    };
    cpu.cop0[12] = 0x1234_5678;
    cpu.gpr[9] = 0x8765_4321;

    cpu.step(&mut ram).unwrap();
    assert_eq!(cpu.gpr[8], 0x1234_5678);

    cpu.step(&mut ram).unwrap();
    assert_eq!(cpu.cop0[12], 0x8765_4321);
}

#[test]
fn exception_updates_code_and_bd_without_clobbering_other_cause_bits() {
    let (mut cpu, mut ram) = cpu_with_instruction(0x0000_000d);
    cpu.cop0[13] = 0x0000_0300 | (1 << 31) | (8 << 2);

    cpu.step(&mut ram).unwrap();

    assert_eq!((cpu.cop0[13] >> 2) & 0x1f, 9);
    assert_eq!(cpu.cop0[13] & (1 << 31), 0);
    assert_eq!(cpu.cop0[13] & 0x0000_0300, 0x0000_0300);
}

#[test]
fn misaligned_word_load_enters_address_error_load_exception() {
    // LW $t0,1($zero)
    let (mut cpu, mut ram) = cpu_with_instruction((0x23 << 26) | 1);

    cpu.step(&mut ram).unwrap();

    assert_eq!(cpu.pc, GENERAL_EXCEPTION_VECTOR);
    assert_eq!(cpu.cop0[14], 0);
    assert_eq!((cpu.cop0[13] >> 2) & 0x1f, 4);
    assert_eq!(cpu.gpr[8], 0);
}

#[test]
fn misaligned_halfword_load_enters_address_error_load_exception() {
    // LH $t0,1($zero)
    let (mut cpu, mut ram) = cpu_with_instruction((0x21 << 26) | (8 << 16) | 1);

    cpu.step(&mut ram).unwrap();

    assert_eq!(cpu.pc, GENERAL_EXCEPTION_VECTOR);
    assert_eq!((cpu.cop0[13] >> 2) & 0x1f, 4);
    assert_eq!(cpu.gpr[8], 0);
}

#[test]
fn misaligned_word_store_enters_address_error_store_exception() {
    // SW $t0,2($zero)
    let (mut cpu, mut ram) = cpu_with_instruction((0x2b << 26) | (8 << 16) | 2);
    cpu.gpr[8] = 0xdead_beef;
    ram.write_u32(0, (0x2b << 26) | (8 << 16) | 2).unwrap();

    cpu.step(&mut ram).unwrap();

    assert_eq!(cpu.pc, GENERAL_EXCEPTION_VECTOR);
    assert_eq!(cpu.cop0[14], 0);
    assert_eq!((cpu.cop0[13] >> 2) & 0x1f, 5);
    assert_eq!(ram.read_u32(4).unwrap(), 0);
}

#[test]
fn misaligned_halfword_store_enters_address_error_store_exception() {
    // SH $t0,1($zero)
    let (mut cpu, mut ram) = cpu_with_instruction((0x29 << 26) | (8 << 16) | 1);
    cpu.gpr[8] = 0xbeef;

    cpu.step(&mut ram).unwrap();

    assert_eq!(cpu.pc, GENERAL_EXCEPTION_VECTOR);
    assert_eq!((cpu.cop0[13] >> 2) & 0x1f, 5);
    assert_eq!(ram.read_u32(4).unwrap(), 0);
}

#[test]
fn misaligned_unsigned_halfword_load_enters_address_error_load_exception() {
    // LHU $t0,1($zero)
    let (mut cpu, mut ram) = cpu_with_instruction((0x25 << 26) | (8 << 16) | 1);

    cpu.step(&mut ram).unwrap();

    assert_eq!(cpu.pc, GENERAL_EXCEPTION_VECTOR);
    assert_eq!(cpu.cop0[14], 0);
    assert_eq!((cpu.cop0[13] >> 2) & 0x1f, 4);
    assert_eq!(cpu.gpr[8], 0);
}

#[test]
fn misaligned_load_in_branch_delay_slot_sets_bd_and_branch_epc() {
    let (mut cpu, mut ram) = cpu_with_instruction((0x04 << 26) | 2);
    // LW $t0,1($zero) in the delay slot of BEQ $zero,$zero,+2.
    ram.write_u32(4, (0x23 << 26) | (8 << 16) | 1).unwrap();

    cpu.step(&mut ram).unwrap();
    cpu.step(&mut ram).unwrap();

    assert_eq!(cpu.pc, GENERAL_EXCEPTION_VECTOR);
    assert_eq!(cpu.cop0[14], 0);
    assert_eq!((cpu.cop0[13] >> 2) & 0x1f, 4);
    assert_ne!(cpu.cop0[13] & (1 << 31), 0);
    assert_eq!(cpu.gpr[8], 0);
    assert_eq!(cpu.pending_branch, None);
}

#[test]
fn misaligned_store_in_branch_delay_slot_sets_bd_and_preserves_memory() {
    let (mut cpu, mut ram) = cpu_with_instruction((0x04 << 26) | 2);
    // SW $t0,2($zero) in the delay slot of BEQ $zero,$zero,+2.
    ram.write_u32(4, (0x2b << 26) | (8 << 16) | 2).unwrap();
    cpu.gpr[8] = 0xdead_beef;

    cpu.step(&mut ram).unwrap();
    cpu.step(&mut ram).unwrap();

    assert_eq!(cpu.pc, GENERAL_EXCEPTION_VECTOR);
    assert_eq!(cpu.cop0[14], 0);
    assert_eq!((cpu.cop0[13] >> 2) & 0x1f, 5);
    assert_ne!(cpu.cop0[13] & (1 << 31), 0);
    assert_eq!(ram.read_u32(4).unwrap(), (0x2b << 26) | (8 << 16) | 2);
    assert_eq!(cpu.pending_branch, None);
}

#[test]
fn signed_add_overflow_enters_overflow_exception_without_writing_destination() {
    for instruction in [
        (0x08 << 26) | (8 << 21) | (9 << 16) | 1,  // ADDI $t1,$t0,1
        (8 << 21) | (9 << 16) | (10 << 11) | 0x20, // ADD $t2,$t0,$t1
        (8 << 21) | (9 << 16) | (10 << 11) | 0x22, // SUB $t2,$t0,$t1
    ] {
        let (mut cpu, mut ram) = cpu_with_instruction(instruction);
        cpu.gpr[8] = i32::MAX as u32;
        cpu.gpr[9] = if instruction & 0x3f == 0x22 {
            0xffff_ffff
        } else {
            1
        };
        cpu.gpr[10] = 0x1234_5678;

        cpu.step(&mut ram).unwrap();

        assert_eq!(cpu.pc, GENERAL_EXCEPTION_VECTOR);
        assert_eq!(cpu.cop0[14], 0);
        assert_eq!((cpu.cop0[13] >> 2) & 0x1f, 12);
        assert_eq!(
            cpu.gpr[9],
            if instruction >> 26 == 0x08 {
                1
            } else {
                cpu.gpr[9]
            }
        );
        if instruction >> 26 == 0 {
            assert_eq!(cpu.gpr[10], 0x1234_5678);
        }
    }
}

#[test]
fn signed_add_overflow_in_delay_slot_sets_bd_and_branch_epc() {
    let (mut cpu, mut ram) = cpu_with_instruction((0x04 << 26) | 2);
    ram.write_u32(4, (0x08 << 26) | (8 << 21) | (9 << 16) | 1)
        .unwrap();
    cpu.gpr[8] = i32::MAX as u32;

    cpu.step(&mut ram).unwrap();
    cpu.step(&mut ram).unwrap();

    assert_eq!(cpu.pc, GENERAL_EXCEPTION_VECTOR);
    assert_eq!(cpu.cop0[14], 0);
    assert_eq!((cpu.cop0[13] >> 2) & 0x1f, 12);
    assert_ne!(cpu.cop0[13] & (1 << 31), 0);
    assert_eq!(cpu.gpr[9], 0);
    assert_eq!(cpu.pending_branch, None);
}

#[test]
fn misaligned_instruction_fetch_enters_address_error_load_exception() {
    let (mut cpu, mut ram) = cpu_with_instruction(0);
    cpu.pc = 1;

    cpu.step(&mut ram).unwrap();

    assert_eq!(cpu.pc, GENERAL_EXCEPTION_VECTOR);
    assert_eq!(cpu.cop0[14], 1);
    assert_eq!((cpu.cop0[13] >> 2) & 0x1f, 4);
    assert_eq!(cpu.cop0[13] & (1 << 31), 0);
}

#[test]
fn misaligned_instruction_fetch_uses_boot_vector_when_bev_is_set() {
    let (mut cpu, mut ram) = cpu_with_instruction(0);
    cpu.pc = 2;
    cpu.cop0[12] = 1 << 22;

    cpu.step(&mut ram).unwrap();

    assert_eq!(cpu.pc, 0xbfc0_0180);
    assert_eq!(cpu.cop0[14], 2);
    assert_eq!((cpu.cop0[13] >> 2) & 0x1f, 4);
}

#[test]
fn unavailable_coprocessor_opcodes_raise_coprocessor_unusable() {
    for opcode in 0x11..=0x13 {
        let (mut cpu, mut ram) = cpu_with_instruction(opcode << 26);

        cpu.step(&mut ram).unwrap();

        assert_eq!(cpu.pc, GENERAL_EXCEPTION_VECTOR, "opcode {opcode:#x}");
        assert_eq!(cpu.cop0[14], 0, "opcode {opcode:#x}");
        assert_eq!((cpu.cop0[13] >> 2) & 0x1f, 11, "opcode {opcode:#x}");
        assert_eq!(
            (cpu.cop0[13] >> 28) & 0x3,
            opcode - 0x10,
            "Cause.CE for opcode {opcode:#x}"
        );
        assert_eq!(cpu.cop0[13] & (1 << 31), 0, "opcode {opcode:#x}");
        assert_eq!(cpu.pending_branch, None, "opcode {opcode:#x}");
    }
}

#[test]
fn unavailable_coprocessor_in_delay_slot_sets_bd_and_branch_epc() {
    let (mut cpu, mut ram) = cpu_with_instruction((0x04 << 26) | 2);
    // COP1 instruction in the delay slot of BEQ $zero,$zero,+2.
    ram.write_u32(4, 0x4400_0000).unwrap();

    cpu.step(&mut ram).unwrap();
    cpu.step(&mut ram).unwrap();

    assert_eq!(cpu.pc, GENERAL_EXCEPTION_VECTOR);
    assert_eq!(cpu.cop0[14], 0);
    assert_eq!((cpu.cop0[13] >> 2) & 0x1f, 11);
    assert_eq!((cpu.cop0[13] >> 28) & 0x3, 1); // COP1 encoded in Cause.CE.
    assert_ne!(cpu.cop0[13] & (1 << 31), 0);
    assert_eq!(cpu.pending_branch, None);
}

#[test]
fn invalid_cop0_operation_enters_reserved_instruction_exception() {
    // COP0 with an unsupported rs encoding is a Reserved Instruction here.
    let instruction = (0x10 << 26) | (0x08 << 21);
    let (mut cpu, mut ram) = cpu_with_instruction(instruction);
    cpu.gpr[8] = 0xfeed_beef;
    cpu.cop0[12] = 0x15;

    cpu.step(&mut ram).unwrap();

    assert_eq!(cpu.pc, GENERAL_EXCEPTION_VECTOR);
    assert_eq!(cpu.cop0[14], 0);
    assert_eq!((cpu.cop0[13] >> 2) & 0x1f, 10);
    assert_eq!(cpu.cop0[13] & (1 << 31), 0);
    // Exception entry pushes the current low Status stack.
    assert_eq!(cpu.cop0[12] & 0x3f, 0x14);
    assert_eq!(cpu.pending_branch, None);
}

#[test]
fn reserved_instruction_in_delay_slot_sets_bd_and_branch_epc() {
    let (mut cpu, mut ram) = cpu_with_instruction((0x04 << 26) | 2);
    // Unsupported SPECIAL function in BEQ's delay slot.
    ram.write_u32(4, 0x0000_003f).unwrap();

    cpu.step(&mut ram).unwrap();
    cpu.step(&mut ram).unwrap();

    assert_eq!(cpu.pc, GENERAL_EXCEPTION_VECTOR);
    assert_eq!(cpu.cop0[14], 0);
    assert_eq!((cpu.cop0[13] >> 2) & 0x1f, 10);
    assert_ne!(cpu.cop0[13] & (1 << 31), 0);
    assert_eq!(cpu.pending_branch, None);
}

#[test]
fn invalid_cop0_encoding_raises_reserved_instruction() {
    // COP0 rs=2 is not an implemented R3000A transfer operation.
    let (mut cpu, mut ram) =
        cpu_with_instruction((0x10 << 26) | (2 << 21) | (8 << 16) | (12 << 11));

    cpu.step(&mut ram).unwrap();

    assert_eq!(cpu.pc, GENERAL_EXCEPTION_VECTOR);
    assert_eq!(cpu.cop0[14], 0);
    assert_eq!((cpu.cop0[13] >> 2) & 0x1f, 10);
    assert_eq!(cpu.cop0[13] & (1 << 31), 0);
    assert_eq!(cpu.gpr[8], 0);
}

#[test]
fn invalid_cop0_encoding_in_delay_slot_sets_bd_and_branch_epc() {
    let (mut cpu, mut ram) = cpu_with_instruction((0x04 << 26) | 2);
    // Unsupported COP0 rs=2 in the delay slot.
    ram.write_u32(4, (0x10 << 26) | (2 << 21) | (8 << 16) | (12 << 11))
        .unwrap();

    cpu.step(&mut ram).unwrap();
    cpu.step(&mut ram).unwrap();

    assert_eq!(cpu.pc, GENERAL_EXCEPTION_VECTOR);
    assert_eq!(cpu.cop0[14], 0);
    assert_eq!((cpu.cop0[13] >> 2) & 0x1f, 10);
    assert_ne!(cpu.cop0[13] & (1 << 31), 0);
    assert_eq!(cpu.pending_branch, None);
}

#[test]
fn invalid_regimm_rt_encodings_raise_reserved_instruction_without_linking() {
    // REGIMM only defines BLTZ/BGEZ and their link variants in this
    // interpreter. Every other rt encoding must trap rather than branch.
    for rt in (0u32..32).filter(|rt| !matches!(rt, 0 | 1 | 16 | 17)) {
        let instruction = (0x01 << 26) | (1 << 21) | (rt << 16) | 2;
        let (mut cpu, mut ram) = cpu_with_instruction(instruction);
        cpu.gpr[1] = 0;
        cpu.gpr[31] = 0x1234_5678;
        cpu.pending_branch = None;

        cpu.step(&mut ram).unwrap();

        assert_eq!(cpu.pc, GENERAL_EXCEPTION_VECTOR, "REGIMM rt={rt}");
        assert_eq!(cpu.cop0[14], 0, "REGIMM rt={rt}");
        assert_eq!((cpu.cop0[13] >> 2) & 0x1f, 10, "REGIMM rt={rt}");
        assert_eq!(cpu.cop0[13] & (1 << 31), 0, "REGIMM rt={rt}");
        assert_eq!(cpu.gpr[31], 0x1234_5678, "REGIMM rt={rt}");
        assert_eq!(cpu.pending_branch, None, "REGIMM rt={rt}");
    }
}

#[test]
fn invalid_regimm_encoding_in_delay_slot_sets_bd_and_branch_epc() {
    let (mut cpu, mut ram) = cpu_with_instruction((0x04 << 26) | 2);
    // BLTZAL-like encoding with an unsupported REGIMM rt value in the delay slot.
    ram.write_u32(4, (0x01 << 26) | (1 << 21) | (2 << 16) | 2)
        .unwrap();

    cpu.step(&mut ram).unwrap();
    cpu.step(&mut ram).unwrap();

    assert_eq!(cpu.pc, GENERAL_EXCEPTION_VECTOR);
    assert_eq!(cpu.cop0[14], 0);
    assert_eq!((cpu.cop0[13] >> 2) & 0x1f, 10);
    assert_ne!(cpu.cop0[13] & (1 << 31), 0);
    assert_eq!(cpu.pending_branch, None);
}
