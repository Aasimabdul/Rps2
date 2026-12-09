# Deterministic accounting and state hashing

**Status:** partial. This is groundwork for Phase 1 items "deterministic
instruction/cycle accounting" and "trace/hash comparison". It is not hardware
timing, not a boot result, and not a comparison against a reference emulator
or console.

## What exists

| Piece | Where | Meaning |
|---|---|---|
| `instructions_executed` | `EeCpu`, `IopCpu` | Count of `step()` calls that returned `Ok`, including steps that entered an exception. Steps that returned `Err` (bus error, unsupported EE opcode) are not counted. |
| `cycles()` | `EeCpu`, `IopCpu` | `instructions_executed * CYCLES_PER_INSTRUCTION`, with `CYCLES_PER_INSTRUCTION = 1`. |
| `state_hash()` | `EeCpu`, `IopCpu` | FNV-1a 64 over the architectural state in a fixed little-endian layout (see the doc comments for the exact field order and domain tag). Counters are excluded. |
| `ps2_hash::Fnv1a64` | `crates/hash` | Non-cryptographic hasher; checked against published FNV-1a vectors. |

## Intentionally approximate timing

The fixed 1-cycle cost ignores dual issue, caches, memory and bus wait states,
multiply/divide latency, and device timing. Do not compare these cycle counts
with real hardware or with other emulators.

## Evidence

`crates/cpu-iop/tests/deterministic_accounting.rs` and
`crates/cpu-ee/tests/deterministic_accounting.rs` run one fixed seven-instruction
program (arithmetic, HI/LO, a taken branch with delay slot, a store) and check:

- repeated runs give identical counts, state hash, RAM hash, and per-step trace digest;
- the final state hash, RAM hash, and trace digest equal values computed by
  `tools/reference/state_hash_reference.py`, an independent Python model of the
  documented layout;
- changing an input register changes the state hash and trace digest;
- failed steps are not counted, and exception entry is counted.

Reproduce:

```
cargo test -p cpu-iop -p cpu-ee --test deterministic_accounting
python3 tools/reference/state_hash_reference.py
```

The Python model checks that the Rust code matches the *documented format*. It
does not check that the format or instruction semantics match PS2 hardware.

## Not done

- No hashing of full system state (bus devices, timers, DMA) and no hashed boot trace.
- Coverage is one program per CPU, not an opcode-by-opcode trace suite.
- No comparison against a trustworthy external reference (legal test ROM, reference
  emulator trace, or hardware). Any future mismatch must be recorded, not
  silently re-baselined.
