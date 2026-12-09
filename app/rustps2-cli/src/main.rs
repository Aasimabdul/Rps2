use clap::Parser;
use cpu_ee::EeCpu;
use ps2_cdvd::IsoImage;
use ps2_memory::MemoryRegion;
use std::{error::Error, path::PathBuf};

#[derive(Debug, Parser)]
#[command(name = "rustps2", version, about = "RustPS2 Phase 1 diagnostic CLI")]
struct Args {
    /// Open a user-supplied ISO image.
    #[arg(long, value_name = "PATH")]
    iso: Option<PathBuf>,
    /// Check the ISO9660 primary volume descriptor signature at LBA 16.
    #[arg(long, requires = "iso")]
    inspect_iso: bool,
    /// Dump the synthetic EE register state after optional trace steps.
    #[arg(long)]
    dump_state: bool,
    /// Execute N steps in the synthetic EE interpreter test memory.
    #[arg(long, value_name = "N", default_value_t = 0)]
    trace_steps: usize,
}

fn main() {
    ps2_crashreport::install_panic_hook();
    if let Err(error) = run(Args::parse()) {
        eprintln!("rustps2: {error}");
        std::process::exit(2);
    }
}

fn run(args: Args) -> Result<(), Box<dyn Error>> {
    if let Some(path) = args.iso {
        let mut iso = IsoImage::open(&path)?;
        println!("ISO: {}", iso.path().display());
        println!("Size: {} bytes", iso.size_bytes());
        println!("Sectors (2048 bytes): {}", iso.sector_count());
        if args.inspect_iso {
            println!("ISO9660 PVD at LBA 16: {}", iso.has_iso9660_pvd()?);
        }
        println!("Note: ISO inspection only; PS2 boot executable loading is not implemented.");
    }

    if args.trace_steps > 0 || args.dump_state {
        let mut ram = MemoryRegion::new(64);
        let mut cpu = EeCpu {
            pc: 0,
            ..EeCpu::default()
        };
        for step in 0..args.trace_steps {
            println!("step={step} pc={:#010x} r1={:#018x}", cpu.pc, cpu.gpr[1]);
            cpu.step(&mut ram)?;
        }
        if args.dump_state {
            println!(
                "Synthetic EE state: pc={:#010x} hi={:#018x} lo={:#018x}",
                cpu.pc, cpu.hi, cpu.lo
            );
            for (index, value) in cpu.gpr.iter().enumerate() {
                println!("r{index:02} = {value:#018x}");
            }
        }
        println!("Note: synthetic trace only; no BIOS was booted.");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cli_defaults_are_safe() {
        let args = Args::try_parse_from(["rustps2"]).unwrap();
        assert!(args.iso.is_none());
        assert!(!args.inspect_iso);
        assert_eq!(args.trace_steps, 0);
    }
}
