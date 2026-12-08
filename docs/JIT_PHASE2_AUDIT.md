# Phase 2 JIT Readiness Audit

**Audit date:** 2026-12-08  
**Repository:** `Aasimabdul/Rps2`  
**Decision:** **BLOCKED — Phase 1 acceptance is not met. Do not begin native JIT implementation yet.**

This is a design/readiness audit, not evidence that a JIT exists or that any performance target has been measured.

## Phase 1 gates that remain open

- [ ] Complete EE MIPS III/R5900 instruction coverage, including MMI and required COP behavior.
- [ ] Complete IOP R3000A instruction and exception behavior.
- [ ] Deterministic interpreter-vs-reference tests with documented cycle accounting.
- [ ] Complete/validated address translation, MMIO, timers, interrupts and DMA data movement.
- [ ] Boot a legally obtained BIOS and known test ROMs; record reproducible traces and hashes.
- [ ] Verify clean fmt, Clippy, tests and Nextest on supported CI platforms.
- [ ] Verify Android JNI/APK workflow completion separately from source inspection.

The current EE and IOP sources explicitly describe unsupported instruction families; the roadmap leaves test-ROM boot, full semantics, timing, and device behavior open. Workspace membership alone does not prove CPU completeness.

## Phase 2 design findings

### 1. JIT execution boundary and unsafe policy

The workspace currently sets `unsafe_code = "forbid"`. A native-code runtime typically needs a narrowly scoped unsafe call boundary to invoke generated machine code. Keep all such code inside `cpu-jit`, document each unsafe block with a `// SAFETY:` rationale, and expose a safe wrapper. Do not relax the workspace-wide policy for other crates.

### 2. Feature matrix

Use explicit target features and compile-time checks:

- `jit-arm64`: ARM64 emitter/runtime only on supported ARM64 hosts.
- `jit-x86_64`: x86_64 emitter/runtime only on supported x86_64 hosts.
- `jit-interp-only`: no executable-memory dependency at runtime; interpreter always remains usable.
- Runtime `RUSTPS2_JIT=0`: select interpreter execution without attempting compilation.

CI must test each supported feature on its matching native runner. Cross-compilation alone is not proof that emitted code executes correctly.

### 3. Shared decode and per-instruction fallback

Decode guest instructions once into a shared `IrBlock`; architecture emitters must consume that IR rather than implement separate MIPS decoders. Preserve guest PC, delay-slot semantics, exception behavior, and cycle accounting in the IR. Unsupported or architecturally unsafe-to-compile instructions must call the interpreter for that instruction and then continue safely; never silently skip an instruction or fall back only after losing block state.

### 4. SMC and block identity

Invalidate every compiled block overlapping any guest code byte written through all relevant stores and DMA paths. An interval map can accelerate overlap lookup, but correctness tests must cover writes at the beginning, middle, end, partial-word boundaries, and aliases. Cache identity must include guest-code bytes/hash and relevant CPU mode/state, not just the block start PC.

### 5. Persistent cache correction

Do **not** serialize a live `native_fn` pointer. Function pointers and executable addresses are process-local and cannot be restored safely. Persist a versioned record of guest block identity, IR/code hash, target architecture/features, optimization level, machine-code bytes and any relocation/fixup metadata. On load, validate all fields and re-materialize executable memory through the backend; reject malformed or stale records. Hash checking alone is not a complete trust boundary.

The global cache namespace should include emulator/JIT format version, architecture, optimization level and ISO identity. Per-block records also need guest bytes/hash and CPU mode. Include BIOS identity if cached compilation can depend on BIOS-derived state. Treat cache data as disposable and corruption as a cache miss, never as a fatal boot error.

### 6. Correctness and performance evidence

Before reporting speedups, add differential golden tests that compare all architecturally relevant registers, memory hashes, PC/branch-delay state, exceptions and cycle totals against the interpreter. Seed tests with legal homebrew/test ROMs only; do not bundle proprietary BIOS or game images. Benchmarks must publish raw Criterion output, host CPU/OS/toolchain, warm/cold methodology, and workload details. No 5–20x or warm-cache claim is valid until measured on named hardware.

### 7. Ordered implementation gate

1. Close Phase 1 acceptance gaps and make the interpreter a reliable oracle.
2. Implement Phase 2.1 scaffolding/cache model with tests and no performance claims.
3. Implement ARM64 baseline emitter; pass differential golden suite before x86_64.
4. Implement x86_64 emitter over the same IR; run cross-architecture golden checks.
5. Add IOP emitters only after EE baseline correctness is established.
6. Add persistent cache only after versioned records, guest-code validation, relocation and corruption tests exist.
7. Add benchmark/fuzz/CI dashboards last; report measured shortfalls rather than marking Phase 2 complete.

## Current audit verdict

- Phase 2.1–2.6: **not implemented / not accepted**.
- Native ARM64 or x86_64 JIT: **not present**; current `cpu-jit` is a scaffold.
- SMC invalidation and disk-persistent machine-code cache: **not present**.
- Criterion speedup results: **none verified**.
- Next action: continue Phase 1 fixes and acceptance testing. Re-run this audit when the Phase 1 gate is genuinely green.
