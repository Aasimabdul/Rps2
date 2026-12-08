# RustPS2 Roadmap

This roadmap is aspirational. A phase is accepted only when its criteria are met by code and repeatable tests; planned features must not be described as implemented.

## Phase 1 — Skeleton and bring-up
**Scope:** workspace boundaries, bounded memory regions, early EE/IOP instruction subsets, timer/INTC/DMA scaffolding, read-only ISO sector access, panic diagnostics, CLI, baseline CI and project docs.

**Acceptance criteria**
- [x] Isolated memory, EE, IOP, bus, CDVD and crash-report crates exist.
- [x] Unit tests cover memory bounds, interpreter smoke instructions, timer/INTC/DMA state and ISO bounds.
- [x] CLI can inspect a user-provided ISO and dump synthetic register state.
- [ ] Complete EE MIPS III/MMI/COP0/COP1 and IOP R3000A semantics.
- [x] Read-only user-supplied BIOS ROM region and basic EE RAM/scratchpad/IOP RAM address decoding are present.
- [ ] Complete EE/IOP virtual-address translation and cycle-accurate timers, interrupts and DMA transfers.
- [ ] Boot a legally obtained BIOS and reach game code; verify against known test ROMs.
- [ ] CI clean on Linux, macOS and Windows with fmt, clippy, tests, cargo-audit and cargo-deny.

## Phase 2 — JIT and persistent cache
**Acceptance:** interpreter remains reference; ARM64 and x86_64 JIT blocks match interpreter traces on differential tests; self-modifying-code invalidation tests pass; disk cache keys include CPU/JIT version and guest code; cold/warm benchmarks publish measured results. No speedup claim before measurement.

## Phase 3 — Vector units
**Acceptance:** VU0 macro/micro and VU1 micro instruction subsets have documented coverage; interpreter/JIT differential tests pass; decoder fuzzing runs in scheduled CI without reproducible crashes.

## Phase 4 — Graphics Synthesizer
**Acceptance:** GS register and GIF packet tests pass; software rasterizer produces deterministic reference images; renderer trait separates swrast and wgpu; tests cover texture/CLUT, blending, swizzling, mipmaps, readback, scaling and device loss. FSR requires image-quality and performance tests.

## Phase 5 — SPU2 audio
**Acceptance:** ADPCM, ADSR, voice and reverb tests; deterministic offline mixer tests; backend trait isolates cpal; latency and underrun measurements recorded on supported targets.

## Phase 6 — Peripherals
**Acceptance:** controller mapping tests; memory-card format documented and tested; save-state round trips and version migration tests; BIOS checksum detection uses a documented database and never redistributes firmware; ISO boot executable parsing validated.

## Phase 7 — UI
**Acceptance:** egui library/settings/debug screens are keyboard accessible; neumorphic light/dark themes meet contrast checks; configuration hot reload is tested; BIOS setup never uploads or copies firmware without user intent.

## Phase 8 — Compatibility and content
**Acceptance:** patch DB schema is versioned and CRC-resolved; headless runner produces reproducible metadata and screenshots for homebrew tests; compatibility docs are generated from actual runs; crash reporting and telemetry are opt-in with documented data fields.

## Phase 9 — Android and WASM
**Acceptance:** Android ARM64 Vulkan smoke test and touch controls pass on physical hardware; APK release artifact installs and launches; WASM demo builds without unsupported native dependencies and is published only after a verified release. Commercial games remain user-supplied.

## Current gaps
JIT, VU execution, GS rendering, SPU2 audio, BIOS mapping/boot, full instruction coverage, game compatibility, desktop UI, and Android emulation are incomplete.
