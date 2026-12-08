# Rusty Unit Trace: `GELOOP` (`vendor/nastran95/mis/geloop.f`)

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T14:23:24Z`
- **Steps**: 6

## Reasoning Log

### 1. `[ANALYZE]` select_unit · `geloop`

Inspecting `vendor/nastran95/mis/geloop.f`. `GELOOP` is a leaf routine with zero external calls, so it can be ported and verified in complete isolation. It touches no COMMON blocks.

### 2. `[CFG]` strategy_structured

Control flow (3 GO TOs, 1 labels) is cleanly reducible. Lifted directly to structured Rust `if`/`while`/`loop` with zero state-machine boilerplate.

### 3. `[CFG]` lift_do_loop · Fortran L22

Lifted Fortran `DO 10 I = 1, NPTSM1, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 4. `[CFG]` lift_do_loop · Fortran L47

Lifted Fortran `DO 5 II = 1, 3, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 5. `[ORACLE]` synthesize_driver · `geloop`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/geloop.f` and matching Rust parity test.

### 6. `[ORACLE]` golden_captured

Captured oracle golden `parity/golden/geloop.txt` from pinned `vendor/nastran95/mis/geloop.f`.
