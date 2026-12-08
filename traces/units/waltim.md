# Rusty Unit Trace: `WALTIM` (`vendor/nastran95/mds/waltim.f`)

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T21:12:35Z`
- **Steps**: 4

## Reasoning Log

### 1. `[ANALYZE]` select_unit · `waltim`

Inspecting `vendor/nastran95/mds/waltim.f`. `WALTIM` calls `ITIME`, all of which are already resolved in the port graph. It touches no COMMON blocks.

### 2. `[CFG]` strategy_structured

Control flow (0 GO TOs, 0 labels) is cleanly reducible. Lifted directly to structured Rust `if`/`while`/`loop` with zero state-machine boilerplate.

### 3. `[ORACLE]` synthesize_driver · `waltim`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/waltim.f` and matching Rust parity test.

### 4. `[ORACLE]` golden_captured

Captured oracle golden `parity/golden/waltim.txt` from pinned `vendor/nastran95/mds/waltim.f`.
