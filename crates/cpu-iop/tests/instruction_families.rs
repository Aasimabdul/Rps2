use cpu_iop::IopCpu;
use ps2_memory::MemoryRegion;

fn cpu_with(instruction: u32) -> (IopCpu, MemoryRegion) {
    let mut ram = MemoryRegion::new(128);
    ram.write_u32(0, instruction).unwrap();
    (
        IopCpu {
            pc: 0,
            ..IopCpu::default()
        },
        ram,
    )
}

fn i_type(op: u32, rs: u32, rt: u32, imm: u16) -> u32 {
    (op << 26) | (rs << 21) | (rt << 16) | u32::from(imm)
}

fn r_type(rs: u32, rt: u32, rd: u32, shamt: u32, funct: u32) -> u32 {
    (rs << 21) | (rt << 16) | (rd << 11) | (shamt << 6) | funct
}

#[test]
fn immediate_arithmetic_sign_extends_and_wraps() {
    let (mut cpu, mut ram) = cpu_with(i_type(0x09, 1, 2, 0xffff));
    cpu.gpr[1] = 0;
    cpu.step(&mut ram).unwrap();
    assert_eq!(cpu.gpr[2], u32::MAX);
    cpu.pc = 0;
    ram.write_u32(0, i_type(0x09, 1, 2, 1)).unwrap();
    cpu.gpr[1] = u32::MAX;
    cpu.step(&mut ram).unwrap();
    assert_eq!(cpu.gpr[2], 0);
}

#[test]
fn immediate_logic_and_lui_use_expected_immediates() {
    let (mut cpu, mut ram) = cpu_with(i_type(0x0c, 1, 2, 0x00f0));
    cpu.gpr[1] = 0x1234_00ff;
    cpu.step(&mut ram).unwrap();
    assert_eq!(cpu.gpr[2], 0xf0);
    cpu.pc = 0;
    ram.write_u32(0, i_type(0x0f, 0, 3, 0x8123)).unwrap();
    cpu.step(&mut ram).unwrap();
    assert_eq!(cpu.gpr[3], 0x8123_0000);
}

#[test]
fn register_alu_and_zero_register_invariant() {
    let (mut cpu, mut ram) = cpu_with(r_type(1, 2, 3, 0, 0x21));
    cpu.gpr[1] = u32::MAX;
    cpu.gpr[2] = 2;
    cpu.step(&mut ram).unwrap();
    assert_eq!(cpu.gpr[3], 1);
    cpu.pc = 0;
    ram.write_u32(0, r_type(1, 2, 0, 0, 0x21)).unwrap();
    cpu.step(&mut ram).unwrap();
    assert_eq!(cpu.gpr[0], 0);
}

#[test]
fn signed_and_unsigned_comparisons_differ_for_high_bit_values() {
    let (mut cpu, mut ram) = cpu_with(r_type(1, 2, 3, 0, 0x2a));
    cpu.gpr[1] = 0x8000_0000;
    cpu.gpr[2] = 1;
    cpu.step(&mut ram).unwrap();
    assert_eq!(cpu.gpr[3], 1);
    cpu.pc = 0;
    ram.write_u32(0, r_type(1, 2, 4, 0, 0x2b)).unwrap();
    cpu.step(&mut ram).unwrap();
    assert_eq!(cpu.gpr[4], 0);
}

#[test]
fn multiply_and_divide_update_hi_lo() {
    let (mut cpu, mut ram) = cpu_with(r_type(1, 2, 0, 0, 0x18));
    cpu.gpr[1] = (-7i32) as u32;
    cpu.gpr[2] = 3;
    cpu.step(&mut ram).unwrap();
    assert_eq!(cpu.lo, (-21i32) as u32);
    assert_eq!(cpu.hi, u32::MAX);
    cpu.pc = 0;
    ram.write_u32(0, r_type(1, 2, 0, 0, 0x1a)).unwrap();
    cpu.gpr[1] = 17;
    cpu.gpr[2] = 5;
    cpu.step(&mut ram).unwrap();
    assert_eq!(cpu.lo, 3);
    assert_eq!(cpu.hi, 2);
}

#[test]
fn load_store_byte_and_halfword_sign_extension_and_lanes() {
    let (mut cpu, mut ram) = cpu_with(i_type(0x20, 1, 2, 1));
    ram.write_u32(32, 0x0000_80fe).unwrap();
    cpu.gpr[1] = 32;
    cpu.step(&mut ram).unwrap();
    assert_eq!(cpu.gpr[2], 0xffff_ff80);
    cpu.pc = 0;
    ram.write_u32(0, i_type(0x24, 1, 3, 1)).unwrap();
    cpu.step(&mut ram).unwrap();
    assert_eq!(cpu.gpr[3], 0x80);
    cpu.pc = 0;
    ram.write_u32(0, i_type(0x29, 1, 4, 2)).unwrap();
    cpu.gpr[4] = 0xabcd;
    cpu.step(&mut ram).unwrap();
    assert_eq!(ram.read_u32(32).unwrap(), 0xabcd_80fe);
}

#[test]
fn branch_comparison_sets_pending_target_only_when_taken() {
    let (mut cpu, mut ram) = cpu_with(i_type(0x04, 1, 2, 3));
    cpu.gpr[1] = 9;
    cpu.gpr[2] = 9;
    cpu.step(&mut ram).unwrap();
    assert_eq!(cpu.pending_branch, Some(16));
    cpu.pc = 0;
    cpu.pending_branch = None;
    ram.write_u32(0, i_type(0x05, 1, 2, 3)).unwrap();
    cpu.step(&mut ram).unwrap();
    assert_eq!(cpu.pending_branch, None);
}
