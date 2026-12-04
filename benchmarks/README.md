# Benchmark protocol

Record exact build commit, device model, Android version, game/test workload, renderer, internal resolution, power state, and ambient/thermal conditions.

Run at least three repetitions. Report median, spread, average FPS, median/p95 frame time, emulation speed, peak process memory, and start/end thermal state.

Do not compare unlike games or settings. Do not use a synthetic CPU benchmark as evidence of whole-emulator FPS.

## Initial targets (not measured results)

- 100% emulation speed on a defined supported workload.
- Native 1× rendering as the baseline.
- Peak app RAM target: <= 1 GB during a 30-minute test, subject to revision.
- JIT target: >= 20% faster than the Rust interpreter on the same synthetic instruction workload.
- No crashes or progressive memory growth during a 30-minute stability run.
