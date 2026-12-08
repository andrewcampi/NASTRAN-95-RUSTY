# Rusty Unit Trace: `ALGPB` (`vendor/nastran95/mis/algpb.f`)

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T20:04:51Z`
- **Steps**: 4

## Reasoning Log

### 1. `[ANALYZE]` select_unit · `algpb`

Inspecting `vendor/nastran95/mis/algpb.f`. `ALGPB` calls `NUMTYP`, all of which are already resolved in the port graph. It touches no COMMON blocks.

### 2. `[CFG]` strategy_structured

Control flow (0 GO TOs, 0 labels) is cleanly reducible. Lifted directly to structured Rust `if`/`while`/`loop` with zero state-machine boilerplate.

### 3. `[ORACLE]` synthesize_driver · `algpb`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/algpb.f` and matching Rust parity test.

### 4. `[ORACLE]` golden_captured

Captured oracle golden `parity/golden/algpb.txt` from pinned `vendor/nastran95/mis/algpb.f`.
