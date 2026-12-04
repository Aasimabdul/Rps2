# Architecture notes

## Current prototype

The implemented component is a tiny synthetic MIPS-like interpreter and test memory. It is not cycle-accurate, does not implement branch delay slots or PS2-specific coprocessors, and cannot boot a PS2 BIOS or game.

## Planned dependency direction

`frontend -> ps2-core -> hardware modules`

Renderer and audio modules should consume explicit commands/events from the core and must not mutate CPU state unsafely. Keep timing and synchronization visible and testable.

## Correctness strategy

- Write unit tests for every implemented instruction.
- Add property tests and reference vectors as implementation grows.
- Keep a slow reference interpreter even after adding a JIT.
- Compare interpreter and JIT architectural state after every test block.
- Never treat FPS alone as correctness.
