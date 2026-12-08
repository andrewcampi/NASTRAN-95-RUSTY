# Rusty Unit Trace: `INTERT` (`vendor/nastran95/mis/intert.f`)

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T14:11:22Z`
- **Steps**: 5

## Reasoning Log

### 1. `[ANALYZE]` select_unit · `intert`

Inspecting `vendor/nastran95/mis/intert.f`. Selecting `INTERT` next because it has no unresolved callees — clean leaf boundary. It touches no COMMON blocks.

### 2. `[CFG]` strategy_structured

Control flow (0 GO TOs, 0 labels) is cleanly reducible. Lifted directly to structured Rust `if`/`while`/`loop` with zero state-machine boilerplate.

### 3. `[CFG]` lift_do_loop · Fortran L12

Lifted Fortran `DO 100 I = 1, NM, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 4. `[ORACLE]` synthesize_driver · `intert`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/intert.f` and matching Rust parity test.

### 5. `[ORACLE]` golden_captured

Captured oracle golden `parity/golden/intert.txt` from pinned `vendor/nastran95/mis/intert.f`.
