# Rusty Unit Trace: `DAPOLY` (`vendor/nastran95/mis/dapoly.f`)

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T01:17:27Z`
- **Steps**: 7

## Reasoning Log

### 1. `[ANALYZE]` select_unit · `dapoly`

Inspecting `vendor/nastran95/mis/dapoly.f`. Selecting `DAPOLY` next because it has no unresolved callees — clean leaf boundary. It touches no COMMON blocks.

### 2. `[CFG]` strategy_structured

Control flow (0 GO TOs, 0 labels) is cleanly reducible. Lifted directly to structured Rust `if`/`while`/`loop` with zero state-machine boilerplate.

### 3. `[CFG]` lift_do_loop · Fortran L17

Lifted Fortran `DO 10 I = 1, 2, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 4. `[CFG]` lift_do_loop · Fortran L18

Lifted Fortran `DO 10 J = 1, N, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 5. `[CFG]` lift_do_loop · Fortran L23

Lifted Fortran `DO 20 NN = 1, N, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 6. `[ORACLE]` synthesize_driver · `dapoly`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/dapoly.f` and matching Rust parity test.

### 7. `[ORACLE]` golden_captured

Captured oracle golden `parity/golden/dapoly.txt` from pinned `vendor/nastran95/mis/dapoly.f`.
