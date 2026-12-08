# Rusty Unit Trace: `AMATRX` (`vendor/nastran95/mis/amatrx.f`)

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T13:53:36Z`
- **Steps**: 6

## Reasoning Log

### 1. `[ANALYZE]` select_unit · `amatrx`

Inspecting `vendor/nastran95/mis/amatrx.f`. `AMATRX` is a leaf routine with zero external calls, so it can be ported and verified in complete isolation. It touches no COMMON blocks.

### 2. `[CFG]` strategy_structured

Control flow (0 GO TOs, 0 labels) is cleanly reducible. Lifted directly to structured Rust `if`/`while`/`loop` with zero state-machine boilerplate.

### 3. `[CFG]` lift_do_loop · Fortran L95

Lifted Fortran `DO 147 I = 1, 10, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 4. `[CFG]` lift_do_loop · Fortran L96

Lifted Fortran `DO 147 J = 1, I, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 5. `[ORACLE]` synthesize_driver · `amatrx`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/amatrx.f` and matching Rust parity test.

### 6. `[ORACLE]` golden_captured

Captured oracle golden `parity/golden/amatrx.txt` from pinned `vendor/nastran95/mis/amatrx.f`.
