# Rusty Unit Trace: `CDIVID` (`vendor/nastran95/mis/cdivid.f`)

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T21:31:39Z`
- **Steps**: 5

## Reasoning Log

### 1. `[ANALYZE]` select_unit · `cdivid`

Inspecting `vendor/nastran95/mis/cdivid.f`. Selecting `CDIVID` next because it has no unresolved callees — clean leaf boundary. It touches no COMMON blocks.

### 2. `[CFG]` strategy_structured

Control flow (0 GO TOs, 0 labels) is cleanly reducible. Lifted directly to structured Rust `if`/`while`/`loop` with zero state-machine boilerplate.

### 3. `[CFG]` lift_do_loop · Fortran L7

Lifted Fortran `DO 10 I = 1, NCOL, 2` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 4. `[ORACLE]` synthesize_driver · `cdivid`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/cdivid.f` and matching Rust parity test.

### 5. `[ORACLE]` golden_captured

Captured oracle golden `parity/golden/cdivid.txt` from pinned `vendor/nastran95/mis/cdivid.f`.
