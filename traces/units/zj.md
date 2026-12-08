# Rusty Unit Trace: `ZJ` (`vendor/nastran95/mis/zj.f`)

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T14:15:13Z`
- **Steps**: 5

## Reasoning Log

### 1. `[ANALYZE]` select_unit · `zj`

Inspecting `vendor/nastran95/mis/zj.f`. Selecting `ZJ` next because it has no unresolved callees — clean leaf boundary. It touches no COMMON blocks.

### 2. `[CFG]` strategy_structured

Control flow (0 GO TOs, 0 labels) is cleanly reducible. Lifted directly to structured Rust `if`/`while`/`loop` with zero state-machine boilerplate.

### 3. `[CFG]` lift_do_loop · Fortran L10

Lifted Fortran `DO 200 I = 1, 20, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 4. `[ORACLE]` synthesize_driver · `zj`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/zj.f` and matching Rust parity test.

### 5. `[ORACLE]` golden_captured

Captured oracle golden `parity/golden/zj.txt` from pinned `vendor/nastran95/mis/zj.f`.
