# Architecture

RustPS2 uses a Cargo workspace to keep hardware models and platform integrations separate. Existing `ps2-core` remains as a synthetic prototype; new `cpu-ee` and `cpu-iop` crates are independent early interpreter scaffolds. `memory` owns bounded RAM regions, `bus` models early timer/INTC/DMA state, and `cdvd` reads user-provided ISO sectors.

`plugin-api` defines renderer, audio, and input contracts so future implementations can be swapped without changing emulation-core interfaces. `gs`, `spu2`, `vu`, `cpu-jit`, and peripheral crates currently expose types/interfaces only; they do not implement hardware-complete behavior.

BIOS ROM storage and a read-only EE bus window now exist. The EE bus translates KSEG0/KSEG1 addresses to physical addresses for its current RAM/BIOS mappings; this is not a complete TLB or MMU implementation, and the interpreter crates do not yet execute through the bus. BIOS checksum detection/boot flow, DMA data transfers, cycle scheduling, instruction exceptions/delay slots, GS rendering, SPU2 mixing, JIT compilation, and the desktop UI remain future work. No crate should claim game boot support until a reproducible BIOS/game boot test passes.
