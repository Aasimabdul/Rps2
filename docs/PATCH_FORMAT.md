# Per-game patch format (planned)

Patch definitions will use TOML under `patches/` and resolve against a normalized disc CRC. This schema is a proposal only; patch application is not implemented.

```toml
schema_version = 1
game_id = "SLUS-00000"
crc32 = "00000000"
title = "Example (replace with verified metadata)"
region = "NTSC-U"

[[patches]]
id = "widescreen-example"
kind = "widescreen"
enabled_by_default = false
description = "Example only; no executable patch bytes supplied."
```

Rules: verify CRC and game identifiers against user-provided images; fail closed on unknown schema versions; make patches opt-in and individually named; never commit copyrighted game data, executable dumps, or BIOS content.
