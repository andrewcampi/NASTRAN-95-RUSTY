# Rusty Unit Trace: `SXLOOP` (`vendor/nastran95/mis/sxloop.f`)

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T21:28:50Z`
- **Steps**: 6

## Reasoning Log

### 1. `[ANALYZE]` select_unit · `sxloop`

Inspecting `vendor/nastran95/mis/sxloop.f`. `SXLOOP` is a leaf routine with zero external calls, so it can be ported and verified in complete isolation. It touches no COMMON blocks.

### 2. `[CFG]` strategy_state_machine

Control flow (0 GO TOs, 1 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 3. `[CFG]` lift_do_loop · Fortran L8

Lifted Fortran `DO 10 I = 1, NN, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 4. `[CFG]` lift_do_loop · Fortran L14

Lifted Fortran `DO 20 I = 1, MM, 2` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 5. `[ORACLE]` synthesize_driver · `sxloop`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/sxloop.f` and matching Rust parity test.

### 6. `[ORACLE]` golden_captured

Captured oracle golden `parity/golden/sxloop.txt` from pinned `vendor/nastran95/mis/sxloop.f`.
