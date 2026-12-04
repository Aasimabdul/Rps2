# RustPS2

**Experimental research project — not a playable PS2 emulator yet.**

RustPS2 is a from-scratch Rust learning project targeting Android ARM64, with a performance-first goal for devices such as the Samsung Galaxy A16 5G (4 GB RAM).

## Current status

This starter repository contains a small deterministic MIPS-style interpreter prototype for synthetic tests, basic CPU state and word-addressed memory abstractions, and an early Android onboarding UI. A minimal JNI bridge now lets the Android UI display a capability summary from Rust. The bridge is diagnostic only: it does **not** run PS2 instructions or boot games.

The project does **not** yet emulate the full PlayStation 2 hardware, implement the Emotion Engine/IOP/VU/GS/SPU2, provide a working renderer/audio system, or include a JIT compiler. No FPS claims are made.

## Principles

1. Correctness before optimization.
2. The interpreter is the reference for validating a future ARM64 JIT.
3. Native 1× rendering is the first graphics target.
4. Renderer selection should probe Vulkan and fall back to OpenGL ES only after implementation and testing.
5. BIOS and game images are user-supplied; this repository does not distribute them.
6. Benchmark results must identify device, build, workload and settings.

## Workspace

- `crates/ps2-core`: early CPU/interpreter prototype and shared capability summary.
- `crates/ps2-android`: minimal JNI diagnostic bridge for Android.
- `apps/android`: Kotlin/Jetpack Compose onboarding UI with BIOS and game-folder selection. See [Android README](apps/android/README.md).
- `benchmarks`: benchmark protocol and report template.
- `docs`: milestones, architecture and licensing notes.

## Run tests

Install Rust stable, then run:

```sh
cargo test --workspace
cargo test -p ps2-core --release
```

## Android status

The Android shell has a minimal three-step UI (welcome notes → BIOS folder selection → game library listing), plus a safe JNI status wrapper. GitHub Actions is configured to build the ARM64 Rust bridge, run Rust tests, assemble a debug APK, and upload it as an artifact. The build must be checked in Actions before claiming it passed. See [Android build notes](docs/ANDROID_BUILD.md).

## License

Original starter code is licensed under MIT. Third-party components must retain their own licenses. See `LICENSE` and `THIRD_PARTY_NOTICES.md`.
