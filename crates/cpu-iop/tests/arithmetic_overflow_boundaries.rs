use cpu_iop::IopCpu;
use ps2_memory::MemoryRegion;

const GENERAL_EXCEPTION_VECTOR: u32 = 0x8000_0080;

fn run_instruction(instruction: u32, rs_value: u32, rt_value: u32) -> IopCpu {
    let mut ram = MemoryRegion::new(16);
    ram.write_u32(0, instruction).unwrap();
    let mut cpu = IopCpu {
        pc: 0,
        ..IopCpu::default()
    };
    cpu.gpr[8] = rs_value;
    cpu.gpr[9] = rt_value;
    cpu.gpr[10] = 0x5a5a_a5a5;
    cpu.step(&mut ram).unwrap();
    cpu
}

fn r_type(function: u32) -> u32 {
    (8 << 21) | (9 << 16) | (10 << 11) | function
}

#[test]
fn signed_add_and_subtract_accept_exact_non_overflow_boundaries() {
    // ADD: MAX + 0, MIN + 0; SUB: MAX - 0, MIN - 0.
    for (instruction, lhs, rhs, expected) in [
        (r_type(0x20), i32::MAX as u32, 0, i32::MAX as u32),
        (r_type(0x20), i32::MIN as u32, 0, i32::MIN as u32),
        (r_type(0x22), i32::MAX as u32, 0, i32::MAX as u32),
        (r_type(0x22), i32::MIN as u32, 0, i32::MIN as u32),
    ] {
        let cpu = run_instruction(instruction, lhs, rhs);
        assert_eq!(cpu.pc, 4, "instruction {instruction:#010x}");
        assert_eq!(cpu.gpr[10], expected, "instruction {instruction:#010x}");
        assert_eq!((cpu.cop0[13] >> 2) & 0x1f, 0);
    }
}

#[test]
fn unsigned_add_and_subtract_wrap_without_overflow_exception() {
    // ADDU wraps 0xffff_ffff + 1 to zero; SUBU wraps 0 - 1 to all ones.
    for (instruction, lhs, rhs, expected) in [
        (r_type(0x21), u32::MAX, 1, 0),
        (r_type(0x23), 0, 1, u32::MAX),
    ] {
        let cpu = run_instruction(instruction, lhs, rhs);
        assert_eq!(cpu.pc, 4, "instruction {instruction:#010x}");
        assert_eq!(cpu.gpr[10], expected, "instruction {instruction:#010x}");
        assert_eq!((cpu.cop0[13] >> 2) & 0x1f, 0);
        assert_eq!(cpu.pc, 4);
        assert_ne!(cpu.pc, GENERAL_EXCEPTION_VECTOR);
    }
}

#[test]
fn addi_accepts_signed_result_at_both_int32_edges() {
    // ADDI $t1,$t0,0 must preserve both signed endpoints without trapping.
    for value in [i32::MAX as u32, i32::MIN as u32] {
        let instruction = (0x08 << 26) | (8 << 21) | (9 << 16);
        let cpu = run_instruction(instruction, value, 0);
        assert_eq!(cpu.pc, 4);
        assert_eq!(cpu.gpr[9], value);
        assert_eq!((cpu.cop0[13] >> 2) & 0x1f, 0);
    }
}
