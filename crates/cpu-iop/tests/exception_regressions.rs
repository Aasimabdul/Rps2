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
