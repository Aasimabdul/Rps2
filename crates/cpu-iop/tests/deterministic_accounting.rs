use cpu_iop::IopCpu;
use ps2_hash::Fnv1a64;
use ps2_memory::MemoryRegion;

// Golden values come from `tools/reference/state_hash_reference.py`, an
// independent Python model of the documented state serialization. They check
// the Rust implementation against that documented format, not against
// R3000A hardware.
const PROGRAM: [u32; 7] = [
    0x2408_0005, // ADDIU $t0,$zero,5
    0x2409_fffd, // ADDIU $t1,$zero,-3
    0x0109_0018, // MULT  $t0,$t1
    0x0000_5012, // MFLO  $t2
    0x1000_0001, // BEQ   $zero,$zero,+1
    0x240b_0007, // ADDIU $t3,$zero,7 (delay slot)
    0xac0a_0028, // SW    $t2,40($zero)
];
const RAM_SIZE: usize = 64;

struct Run {
    cpu: IopCpu,
    ram: MemoryRegion,
    trace_digest: u64,
}

fn ram_hash(ram: &MemoryRegion) -> u64 {
    let mut hasher = Fnv1a64::new();
    for address in 0..RAM_SIZE as u32 {
        hasher.write_u8(ram.read_u8(address).unwrap());
    }
    hasher.finish()
}

fn fresh() -> (IopCpu, MemoryRegion) {
    let mut ram = MemoryRegion::new(RAM_SIZE);
    for (index, word) in PROGRAM.iter().copied().enumerate() {
        ram.write_u32((index * 4) as u32, word).unwrap();
    }
    (
        IopCpu {
            pc: 0,
            ..IopCpu::default()
        },
        ram,
    )
}

fn run_program(mut cpu: IopCpu, mut ram: MemoryRegion) -> Run {
    let mut trace = Fnv1a64::new();
    for _ in 0..PROGRAM.len() {
        let pc = cpu.pc;
        let word = ram.read_u32(pc).unwrap();
        cpu.step(&mut ram).unwrap();
        trace.write_u32(pc);
        trace.write_u32(word);
        trace.write_u64(cpu.state_hash());
    }
    Run {
        cpu,
        ram,
        trace_digest: trace.finish(),
    }
}

#[test]
fn golden_program_matches_independent_reference() {
    let (cpu, ram) = fresh();
    let run = run_program(cpu, ram);

    assert_eq!(run.cpu.gpr[8], 0x0000_0005);
    assert_eq!(run.cpu.gpr[9], 0xffff_fffd);
    assert_eq!(run.cpu.gpr[10], 0xffff_fff1);
    assert_eq!(run.cpu.gpr[11], 0x0000_0007);
    assert_eq!(run.cpu.hi, 0xffff_ffff);
    assert_eq!(run.cpu.lo, 0xffff_fff1);
    assert_eq!(run.cpu.pc, 0x1c);
    assert_eq!(run.cpu.pending_branch, None);
    assert_eq!(run.ram.read_u32(40).unwrap(), 0xfffffff1);

    assert_eq!(run.cpu.instructions_executed, 7);
    assert_eq!(run.cpu.cycles(), 7);
    assert_eq!(run.cpu.state_hash(), 0xc13d_26fb_7d19_6966);
    assert_eq!(ram_hash(&run.ram), 0xab8c_036c_67c4_f42c);
    assert_eq!(run.trace_digest, 0x4ab2_3978_6ba8_6558);
}

#[test]
fn repeated_runs_produce_identical_counts_state_and_traces() {
    let (cpu, ram) = fresh();
    let first = run_program(cpu, ram);
    for _ in 0..4 {
        let (cpu, ram) = fresh();
        let again = run_program(cpu, ram);
        assert_eq!(
            again.cpu.instructions_executed,
            first.cpu.instructions_executed
        );
        assert_eq!(again.cpu.cycles(), first.cpu.cycles());
        assert_eq!(again.cpu.state_hash(), first.cpu.state_hash());
        assert_eq!(ram_hash(&again.ram), ram_hash(&first.ram));
        assert_eq!(again.trace_digest, first.trace_digest);
    }
}

#[test]
fn different_inputs_change_the_state_hash_but_not_the_counts() {
    let (cpu, ram) = fresh();
    let baseline = run_program(cpu, ram);

    let (mut cpu, ram) = fresh();
    cpu.gpr[16] = 1; // an input register the program never touches
    let changed = run_program(cpu, ram);

    assert_ne!(changed.cpu.state_hash(), baseline.cpu.state_hash());
    assert_ne!(changed.trace_digest, baseline.trace_digest);
    assert_eq!(ram_hash(&changed.ram), ram_hash(&baseline.ram));
    assert_eq!(
        changed.cpu.instructions_executed,
        baseline.cpu.instructions_executed
    );
}

#[test]
fn failed_steps_are_not_counted() {
    let mut ram = MemoryRegion::new(RAM_SIZE);
    let mut cpu = IopCpu {
        pc: 0x1000, // outside the 64-byte region
        ..IopCpu::default()
    };
    assert!(cpu.step(&mut ram).is_err());
    assert_eq!(cpu.instructions_executed, 0);
    assert_eq!(cpu.cycles(), 0);
}

#[test]
fn exception_entry_counts_as_one_executed_step() {
    let mut ram = MemoryRegion::new(RAM_SIZE);
    ram.write_u32(0, 0x0000_000c).unwrap(); // SYSCALL
    let mut cpu = IopCpu {
        pc: 0,
        ..IopCpu::default()
    };
    cpu.step(&mut ram).unwrap();
    assert_eq!(cpu.instructions_executed, 1);
    assert_eq!(cpu.cycles(), 1);
    assert_eq!(cpu.pc, 0x8000_0080);
}
