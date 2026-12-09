use cpu_ee::EeCpu;
use ps2_memory::MemoryRegion;

fn cpu_with_program(program: &[u32]) -> (EeCpu, MemoryRegion) {
    let mut memory = MemoryRegion::new(256);
    for (index, instruction) in program.iter().copied().enumerate() {
        memory.write_u32((index * 4) as u32, instruction).unwrap();
    }
    (
        EeCpu {
            pc: 0,
            ..EeCpu::default()
        },
        memory,
    )
}

fn i(op: u32, rs: u32, rt: u32, imm: u16) -> u32 {
    (op << 26) | (rs << 21) | (rt << 16) | imm as u32
}

fn r(rs: u32, rt: u32, rd: u32, shamt: u32, funct: u32) -> u32 {
    (rs << 21) | (rt << 16) | (rd << 11) | (shamt << 6) | funct
}

#[test]
fn immediate_arithmetic_and_logical_instruction_family() {
    let program = [
        i(0x09, 0, 1, (-7i16) as u16),
        i(0x09, 1, 2, 12),
        i(0x0c, 2, 3, 0x000f),
        i(0x0d, 3, 4, 0x00f0),
        i(0x0e, 4, 5, 0x00ff),
        i(0x0f, 0, 6, 0x8000),
        i(0x0a, 1, 7, 0xffff),
        i(0x0b, 1, 8, 0xffff),
    ];
    let (mut cpu, mut memory) = cpu_with_program(&program);
    for _ in &program {
        cpu.step(&mut memory).unwrap();
    }
    assert_eq!(cpu.gpr[1], (-7i64) as u64);
    assert_eq!(cpu.gpr[2], 5);
    assert_eq!(cpu.gpr[3], 5);
    assert_eq!(cpu.gpr[4], 0xf5);
    assert_eq!(cpu.gpr[5], 0x0a);
    assert_eq!(cpu.gpr[6], 0xffff_ffff_8000_0000);
    assert_eq!(cpu.gpr[7], 1);
    assert_eq!(cpu.gpr[8], 1);
}

#[test]
fn register_alu_instruction_family_and_zero_register_invariant() {
    let program = [
        r(1, 2, 3, 0, 0x21),
        r(1, 2, 4, 0, 0x23),
        r(1, 2, 5, 0, 0x24),
        r(1, 2, 6, 0, 0x25),
        r(1, 2, 7, 0, 0x26),
        r(1, 2, 8, 0, 0x27),
        r(1, 2, 9, 0, 0x2a),
        r(1, 2, 10, 0, 0x2b),
        r(1, 2, 0, 0, 0x21),
    ];
    let (mut cpu, mut memory) = cpu_with_program(&program);
    cpu.gpr[1] = 0xffff_ffff_ffff_fff0;
    cpu.gpr[2] = 0x0f;
    for _ in &program {
        cpu.step(&mut memory).unwrap();
    }
    assert_eq!(cpu.gpr[3], 0xffff_ffff_ffff_ffff);
    assert_eq!(cpu.gpr[4], 0xffff_ffff_ffff_ffe1);
    assert_eq!(cpu.gpr[5], 0);
    assert_eq!(cpu.gpr[6], u64::MAX);
    assert_eq!(cpu.gpr[7], 0xffff_ffff_ffff_fff0 ^ 0x0f);
    assert_eq!(cpu.gpr[8], !(0xffff_ffff_ffff_fff0 | 0x0f));
    assert_eq!(cpu.gpr[9], 1);
    assert_eq!(cpu.gpr[10], 0);
    assert_eq!(cpu.gpr[0], 0);
}

#[test]
fn fixed_and_variable_shift_instruction_family() {
    let program = [
        r(0, 1, 2, 3, 0x00),
        r(0, 1, 3, 2, 0x02),
        r(0, 1, 4, 2, 0x03),
        r(5, 1, 6, 0, 0x04),
        r(5, 1, 7, 0, 0x06),
        r(5, 1, 8, 0, 0x07),
    ];
    let (mut cpu, mut memory) = cpu_with_program(&program);
    cpu.gpr[1] = 0xffff_ffff_8000_0001;
    cpu.gpr[5] = 2;
    for _ in &program {
        cpu.step(&mut memory).unwrap();
    }
    assert_eq!(cpu.gpr[2], 8);
    assert_eq!(cpu.gpr[3], 0x2000_0000);
    assert_eq!(cpu.gpr[4], 0xffff_ffff_e000_0000);
    assert_eq!(cpu.gpr[6], 4);
    assert_eq!(cpu.gpr[7], 0x2000_0000);
    assert_eq!(cpu.gpr[8], 0xffff_ffff_e000_0000);
}

#[test]
fn signed_and_unsigned_byte_halfword_loads() {
    let program = [
        i(0x20, 1, 2, 0),
        i(0x24, 1, 3, 0),
        i(0x21, 1, 4, 2),
        i(0x25, 1, 5, 2),
    ];
    let (mut cpu, mut memory) = cpu_with_program(&program);
    memory.write_u32(64, 0x8001_7f80).unwrap();
    cpu.gpr[1] = 64;
    for _ in &program {
        cpu.step(&mut memory).unwrap();
    }
    assert_eq!(cpu.gpr[2], 0xffff_ffff_ffff_ff80);
    assert_eq!(cpu.gpr[3], 0x80);
    assert_eq!(cpu.gpr[4], 0xffff_ffff_ffff_8001);
    assert_eq!(cpu.gpr[5], 0x8001);
}
