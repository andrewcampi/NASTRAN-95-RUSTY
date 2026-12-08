# Rusty Unit Trace: `SMCCRD` (`vendor/nastran95/mis/smccrd.f`)

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T14:17:14Z`
- **Steps**: 5

## Reasoning Log

### 1. `[ANALYZE]` select_unit · `smccrd`

Inspecting `vendor/nastran95/mis/smccrd.f`. Selecting `SMCCRD` next because it has no unresolved callees — clean leaf boundary. It touches no COMMON blocks.

### 2. `[CFG]` strategy_structured

Control flow (0 GO TOs, 0 labels) is cleanly reducible. Lifted directly to structured Rust `if`/`while`/`loop` with zero state-machine boilerplate.

### 3. `[CFG]` lift_do_loop · Fortran L3

Lifted Fortran `DO 10 I = 1, ILIM, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 4. `[ORACLE]` synthesize_driver · `smccrd`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/smccrd.f` and matching Rust parity test.

### 5. `[ORACLE]` golden_captured

Captured oracle golden `parity/golden/smccrd.txt` from pinned `vendor/nastran95/mis/smccrd.f`.
