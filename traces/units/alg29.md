# Rusty Unit Trace: `ALG29` (`vendor/nastran95/mis/alg29.f`)

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T13:46:32Z`
- **Steps**: 5

## Reasoning Log

### 1. `[ANALYZE]` select_unit · `alg29`

Inspecting `vendor/nastran95/mis/alg29.f`. `ALG29` is a leaf routine with zero external calls, so it can be ported and verified in complete isolation. It touches no COMMON blocks.

### 2. `[CFG]` strategy_structured

Control flow (0 GO TOs, 0 labels) is cleanly reducible. Lifted directly to structured Rust `if`/`while`/`loop` with zero state-machine boilerplate.

### 3. `[CFG]` lift_do_loop · Fortran L8

Lifted Fortran `DO 100 J = 3, N2, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 4. `[ORACLE]` synthesize_driver · `alg29`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/alg29.f` and matching Rust parity test.

### 5. `[ORACLE]` golden_captured

Captured oracle golden `parity/golden/alg29.txt` from pinned `vendor/nastran95/mis/alg29.f`.
