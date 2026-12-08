# Rusty Unit Trace: `MAKMCB` (`vendor/nastran95/mis/makmcb.f`)

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T13:29:00Z`
- **Steps**: 4

## Reasoning Log

### 1. `[ANALYZE]` select_unit · `makmcb`

Inspecting `vendor/nastran95/mis/makmcb.f`. `MAKMCB` is a leaf routine with zero external calls, so it can be ported and verified in complete isolation. It touches no COMMON blocks.

### 2. `[CFG]` strategy_structured

Control flow (0 GO TOs, 0 labels) is cleanly reducible. Lifted directly to structured Rust `if`/`while`/`loop` with zero state-machine boilerplate.

### 3. `[ORACLE]` synthesize_driver · `makmcb`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/makmcb.f` and matching Rust parity test.

### 4. `[ORACLE]` golden_captured

Captured oracle golden `parity/golden/makmcb.txt` from pinned `vendor/nastran95/mis/makmcb.f`.
