# Rusty Unit Trace: `EQSCOD` (`vendor/nastran95/mis/eqscod.f`)

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T21:37:17Z`
- **Steps**: 5

## Reasoning Log

### 1. `[ANALYZE]` select_unit · `eqscod`

Inspecting `vendor/nastran95/mis/eqscod.f`. `EQSCOD` is a leaf routine with zero external calls, so it can be ported and verified in complete isolation. It touches no COMMON blocks.

### 2. `[CFG]` strategy_state_machine

Control flow (8 GO TOs, 5 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 3. `[CFG]` lift_do_loop · Fortran L21

Lifted Fortran `DO 5 J = 1, NG, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 4. `[ORACLE]` synthesize_driver · `eqscod`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/eqscod.f` and matching Rust parity test.

### 5. `[ORACLE]` golden_captured

Captured oracle golden `parity/golden/eqscod.txt` from pinned `vendor/nastran95/mis/eqscod.f`.
