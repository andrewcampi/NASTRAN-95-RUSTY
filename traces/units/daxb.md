# Rusty Unit Trace: `DAXB` (`vendor/nastran95/mis/daxb.f`)

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T01:12:05Z`
- **Steps**: 4

## Reasoning Log

### 1. `[ANALYZE]` select_unit · `daxb`

Inspecting `vendor/nastran95/mis/daxb.f`. Selecting `DAXB` next because it has no unresolved callees — clean leaf boundary. It touches no COMMON blocks.

### 2. `[CFG]` strategy_structured

Control flow (0 GO TOs, 0 labels) is cleanly reducible. Lifted directly to structured Rust `if`/`while`/`loop` with zero state-machine boilerplate.

### 3. `[ORACLE]` synthesize_driver · `daxb`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/daxb.f` and matching Rust parity test.

### 4. `[ORACLE]` golden_captured

Captured oracle golden `parity/golden/daxb.txt` from pinned `vendor/nastran95/mis/daxb.f`.
