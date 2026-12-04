# RustPS2

**Experimental research project — not a playable PS2 emulator yet.**

RustPS2 is a from-scratch Rust learning project targeting Android ARM64, with a Rust-first UI direction and a performance-first goal for devices such as the Samsung Galaxy A16 5G (4 GB RAM).

## Current status

This starter repository contains a small deterministic MIPS-style interpreter prototype for synthetic tests, basic CPU state and word-addressed memory abstractions, unit tests for a small instruction subset, and an initial workspace layout. It does **not** yet emulate the full PlayStation 2 hardware, boot commercial games, implement the Emotion Engine/IOP/VU/GS/SPU2, provide a working Android UI, or include a JIT compiler. No FPS claims are made.

## Principles

1. Correctness before optimization.
2. The interpreter is the reference for validating a future ARM64 JIT.
3. Native 1× rendering is the first graphics target.
4. Renderer selection should probe Vulkan and fall back to OpenGL ES only after implementation and testing.
5. BIOS and game images are user-supplied; this repository does not distribute them.
6. Benchmark results must identify device, build, workload and settings.

## Workspace

- `crates/ps2-core`: early CPU/interpreter prototype.
- `apps/android`: early Kotlin/Jetpack Compose onboarding UI with BIOS and game-folder selection. See [`apps/android/README.md`](apps/android/README.md).
- `benchmarks`: benchmark protocol and report template.
- `docs`: milestones, architecture and licensing notes.

## Run tests

Install Rust stable, then run `cargo test --workspace` and `cargo test -p ps2-core --release`.

## Android status

The Android shell now has a minimal three-step UI (welcome notes → BIOS folder selection → game library listing). It is not yet connected to the Rust core and cannot boot games. Android Gradle build and on-device behavior have not been verified in this environment. See [`apps/android/README.md`](apps/android/README.md) and [`docs/ANDROID_BUILD.md`](docs/ANDROID_BUILD.md).

## License

Original starter code is licensed under MIT. Third-party components must retain their own licenses. See `LICENSE` and `THIRD_PARTY_NOTICES.md`.