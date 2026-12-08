# Contributing

RustPS2 is experimental. Avoid claiming hardware compatibility without reproducible tests.

1. Open an issue for architectural changes.
2. Use a focused feature branch and Conventional Commits (`feat:`, `fix:`, `perf:`, `refactor:`, `docs:`, `chore:`, `test:`, `ci:`).
3. Run `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace`.
4. Include tests for CPU semantics, bounds, parser inputs, and state transitions.
5. Never commit BIOS files, game ISOs, memory cards, save states, crash dumps, or personal device data.

The interpreter is the reference implementation. JIT changes should include differential tests. Every unsafe block needs a precise `// SAFETY:` comment and safe wrapper where possible. Do not claim performance improvements without reproducible benchmark metadata.
