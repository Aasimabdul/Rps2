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

#[test]
fn fixed_and_variable_shifts_preserve_mips_shift_semantics() {
    let (mut cpu, mut ram) = cpu_with(r_type(0, 1, 2, 4, 0x00)); // sll
    cpu.gpr[1] = 0x8000_0001;
    cpu.step(&mut ram).unwrap();
    assert_eq!(cpu.gpr[2], 0x10);

    cpu.pc = 0;
    ram.write_u32(0, r_type(3, 1, 4, 0, 0x07)).unwrap(); // srav
    cpu.gpr[1] = 0x8000_0000;
    cpu.gpr[3] = 33; // shift amount is masked to five bits
    cpu.step(&mut ram).unwrap();
    assert_eq!(cpu.gpr[4], 0xc000_0000);

    cpu.pc = 0;
    ram.write_u32(0, r_type(0, 1, 5, 4, 0x03)).unwrap(); // sra
    cpu.step(&mut ram).unwrap();
    assert_eq!(cpu.gpr[5], 0xf800_0000);
}

#[test]
fn immediate_signed_and_unsigned_comparisons_use_distinct_rules() {
    let (mut cpu, mut ram) = cpu_with(i_type(0x0a, 1, 2, 0xffff)); // slti
    cpu.gpr[1] = 0x8000_0000;
    cpu.step(&mut ram).unwrap();
    assert_eq!(cpu.gpr[2], 1); // i32::MIN < -1

    cpu.pc = 0;
    ram.write_u32(0, i_type(0x0b, 1, 3, 0xffff)).unwrap(); // sltiu
    cpu.step(&mut ram).unwrap();
    assert_eq!(cpu.gpr[3], 1); // 0x80000000 < sign-extended 0xffffffff

    cpu.pc = 0;
    ram.write_u32(0, i_type(0x0b, 1, 4, 1)).unwrap();
    cpu.step(&mut ram).unwrap();
    assert_eq!(cpu.gpr[4], 0);
}

#[test]
fn jump_and_link_preserve_delay_slot_and_link_address() {
    let (mut cpu, mut ram) = cpu_with((0x03 << 26) | 4); // jal 0x10
    ram.write_u32(4, i_type(0x09, 0, 8, 7)).unwrap(); // delay slot
    ram.write_u32(16, i_type(0x09, 0, 9, 9)).unwrap();
    cpu.step(&mut ram).unwrap();
    assert_eq!(cpu.gpr[31], 8);
    assert_eq!(cpu.pending_branch, Some(16));
    assert_eq!(cpu.pc, 4);
    cpu.step(&mut ram).unwrap();
    assert_eq!(cpu.gpr[8], 7);
    assert_eq!(cpu.pc, 16);
    cpu.step(&mut ram).unwrap();
    assert_eq!(cpu.gpr[9], 9);
}

#[test]
fn jump_register_and_link_register_use_architectural_return_address() {
    let (mut cpu, mut ram) = cpu_with(r_type(1, 0, 0, 0, 0x08)); // jr $at
    ram.write_u32(4, i_type(0x09, 0, 8, 3)).unwrap();
    ram.write_u32(20, i_type(0x09, 0, 9, 5)).unwrap();
    cpu.gpr[1] = 20;
    cpu.step(&mut ram).unwrap();
    assert_eq!(cpu.pending_branch, Some(20));
    cpu.step(&mut ram).unwrap();
    assert_eq!(cpu.gpr[8], 3);
    assert_eq!(cpu.pc, 20);

    cpu.pc = 0;
    ram.write_u32(0, r_type(1, 0, 10, 0, 0x09)).unwrap(); // jalr $t2,$at
    cpu.step(&mut ram).unwrap();
    assert_eq!(cpu.gpr[10], 8);
    assert_eq!(cpu.pending_branch, Some(20));
}

#[test]
fn signed_branch_variants_and_linking_branch_are_covered() {
    let (mut cpu, mut ram) = cpu_with(i_type(0x01, 1, 0, 2)); // bltz
    cpu.gpr[1] = 0xffff_ffff;
    cpu.step(&mut ram).unwrap();
    assert_eq!(cpu.pending_branch, Some(12));

    cpu.pc = 0;
    cpu.pending_branch = None;
    ram.write_u32(0, i_type(0x07, 1, 0, 2)).unwrap(); // bgtz
    cpu.gpr[1] = 1;
    cpu.step(&mut ram).unwrap();
    assert_eq!(cpu.pending_branch, Some(12));

    cpu.pc = 0;
    cpu.pending_branch = None;
    ram.write_u32(0, i_type(0x01, 1, 17, 2)).unwrap(); // bgezal
    cpu.gpr[1] = 0;
    cpu.step(&mut ram).unwrap();
    assert_eq!(cpu.gpr[31], 8);
    assert_eq!(cpu.pending_branch, Some(12));
}

#[test]
fn unaligned_word_load_merge_instructions_cover_all_lanes() {
    // LWL/LWR are intentionally unaligned operations. Each lane has a distinct
    // merge mask so regressions cannot hide behind a single aligned case.
    let word = 0x1122_3344;
    let initial = 0xaabb_ccdd;
    let expected_lwl = [0x44bb_ccdd, 0x3344_ccdd, 0x2233_44dd, 0x1122_3344];
    let expected_lwr = [0x1122_3344, 0xaa11_2233, 0xaabb_1122, 0xaabb_cc11];

    for lane in 0..4u16 {
        let (mut cpu, mut ram) = cpu_with(i_type(0x22, 1, 2, lane)); // LWL
        cpu.gpr[1] = 32;
        cpu.gpr[2] = initial;
        ram.write_u32(32, word).unwrap();
        cpu.step(&mut ram).unwrap();
        assert_eq!(cpu.gpr[2], expected_lwl[lane as usize], "LWL lane {lane}");

        cpu.pc = 0;
        cpu.gpr[2] = initial;
        ram.write_u32(0, i_type(0x26, 1, 2, lane)).unwrap(); // LWR
        cpu.step(&mut ram).unwrap();
        assert_eq!(cpu.gpr[2], expected_lwr[lane as usize], "LWR lane {lane}");
    }
}

#[test]
fn unaligned_word_store_merge_instructions_preserve_other_lanes() {
    let original = 0xaabb_ccdd;
    let value = 0x1122_3344;
    let expected_swl = [0xaabb_cc11, 0xaabb_1122, 0xaa11_2233, 0x1122_3344];
    let expected_swr = [0x1122_3344, 0x2233_44dd, 0x3344_ccdd, 0x44bb_ccdd];

    for lane in 0..4u16 {
        let (mut cpu, mut ram) = cpu_with(i_type(0x2a, 1, 2, lane)); // SWL
        cpu.gpr[1] = 32;
        cpu.gpr[2] = value;
        ram.write_u32(32, original).unwrap();
        cpu.step(&mut ram).unwrap();
        assert_eq!(
            ram.read_u32(32).unwrap(),
            expected_swl[lane as usize],
            "SWL lane {lane}"
        );

        cpu.pc = 0;
        ram.write_u32(32, original).unwrap();
        ram.write_u32(0, i_type(0x2e, 1, 2, lane)).unwrap(); // SWR
        cpu.step(&mut ram).unwrap();
        assert_eq!(
            ram.read_u32(32).unwrap(),
            expected_swr[lane as usize],
            "SWR lane {lane}"
        );
    }
}

#[test]
fn blez_and_bgez_cover_zero_and_sign_boundaries() {
    let (mut cpu, mut ram) = cpu_with(i_type(0x06, 1, 0, 2)); // BLEZ
    for (value, expected) in [(0, Some(12)), (1, None), (u32::MAX, Some(12))] {
        cpu.pc = 0;
        cpu.pending_branch = None;
        cpu.gpr[1] = value;
        ram.write_u32(0, i_type(0x06, 1, 0, 2)).unwrap();
        cpu.step(&mut ram).unwrap();
        assert_eq!(cpu.pending_branch, expected, "BLEZ value {value:#010x}");
    }

    cpu.pc = 0;
    cpu.pending_branch = None;
    cpu.gpr[1] = 0;
    ram.write_u32(0, i_type(0x01, 1, 1, 2)).unwrap(); // BGEZ
    cpu.step(&mut ram).unwrap();
    assert_eq!(cpu.pending_branch, Some(12));

    cpu.pc = 0;
    cpu.pending_branch = None;
    cpu.gpr[1] = u32::MAX;
    cpu.step(&mut ram).unwrap();
    assert_eq!(cpu.pending_branch, None);
}
