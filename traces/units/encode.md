# Rusty Unit Trace: `ENCODE` (`vendor/nastran95/mis/encode.f`)

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T14:23:24Z`
- **Steps**: 5

## Reasoning Log

### 1. `[ANALYZE]` select_unit · `encode`

Inspecting `vendor/nastran95/mis/encode.f`. Selecting `ENCODE` next because it has no unresolved callees — clean leaf boundary. It touches no COMMON blocks.

### 2. `[CFG]` strategy_structured

Control flow (1 GO TOs, 1 labels) is cleanly reducible. Lifted directly to structured Rust `if`/`while`/`loop` with zero state-machine boilerplate.

### 3. `[CFG]` lift_do_loop · Fortran L11

Lifted Fortran `DO 1 I = 1, 6, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 4. `[ORACLE]` synthesize_driver · `encode`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/encode.f` and matching Rust parity test.

### 5. `[ORACLE]` golden_captured

Captured oracle golden `parity/golden/encode.txt` from pinned `vendor/nastran95/mis/encode.f`.
