# RustPS2

**Experimental Rust research project — not yet a playable PlayStation 2 emulator.**

RustPS2 is a from-scratch, workspace-based project for learning and implementing PS2 hardware emulation. It prioritizes correctness, ARM64 support, explicit subsystem boundaries, and reproducible testing. BIOS images and game ISOs must be supplied by the user; this repository does not distribute copyrighted firmware or games.

## Current state

Phase 1 bring-up scaffolding is being added while preserving the existing Android onboarding/JNI work and synthetic CPU prototype. New crates provide bounded memory regions, small interpreter subsets, timer/interrupt/DMA models, ISO sector reading, panic diagnostics, and a command-line inspection tool. These components are **not** a full EE/IOP implementation and cannot currently boot commercial games.

## Workspace

- `crates/ps2-core`: original synthetic MIPS-style prototype (kept for compatibility).
- `crates/memory`: bounded memory regions and PS2-sized RAM/scratchpad allocations.
- `crates/cpu-ee`, `crates/cpu-iop`: early interpreter subsets; unsupported instructions return errors.
- `crates/bus`: basic timer, interrupt-controller, and DMA channel models.
- `crates/cdvd`: user-provided ISO sector reader and basic ISO9660 signature inspection.
- `crates/crashreport`: local panic diagnostics.
- `app/rustps2-cli`: ISO inspection and synthetic CPU trace CLI.
- `crates/ps2-android`, `apps/android`: existing Android diagnostic bridge and UI.

## Build and test

Install stable Rust with rustfmt and clippy.

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo run -p rustps2-cli -- --help
cargo run -p rustps2-cli -- --iso /path/to/your-own-disc.iso --inspect-iso
```

ISO inspection reports size, 2048-byte sector count, and whether the ISO9660 primary-volume-descriptor signature exists at LBA 16. It does not parse or run the PS2 boot executable.

## Android and future targets

The existing Android shell offers BIOS/game-folder onboarding and a diagnostic status bridge; it does not yet execute PS2 firmware or render games. See [Android build notes](docs/ANDROID_BUILD.md). Desktop UI, wgpu renderer, audio, dynasm JIT, Android native rendering, and WASM are later-phase goals. Cross-compilation and APK builds must be verified in CI before being described as successful.

## BIOS, games and privacy

- Use only BIOS files and game images you are legally entitled to use.
- BIOS files, ISOs, memory cards, save states, crash dumps, and JIT caches are local user data and must not be committed.
- Telemetry is not implemented; future telemetry must be opt-in and disabled by default.
- No online play or network services are part of v1.

## Roadmap

See [docs/ROADMAP.md](docs/ROADMAP.md), [compatibility status](docs/COMPATIBILITY.md), and [patch format proposal](docs/PATCH_FORMAT.md).

## License

Dual-licensed under MIT or Apache-2.0. See `LICENSE-MIT`, `LICENSE-APACHE`, and `THIRD_PARTY_NOTICES.md`.
