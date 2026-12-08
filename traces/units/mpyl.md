# Rusty Unit Trace: `MPYL` (`vendor/nastran95/mis/mpyl.f`)

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T21:26:07Z`
- **Steps**: 10

## Reasoning Log

### 1. `[ANALYZE]` select_unit · `mpyl`

Inspecting `vendor/nastran95/mis/mpyl.f`. `MPYL` is a leaf routine with zero external calls, so it can be ported and verified in complete isolation. It touches no COMMON blocks.

### 2. `[CFG]` strategy_state_machine

Control flow (1 GO TOs, 4 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 3. `[CFG]` lift_do_loop · Fortran L12

Lifted Fortran `DO 10 N = 1, NCOLB, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 4. `[CFG]` lift_do_loop · Fortran L13

Lifted Fortran `DO 10 L = 1, NROWA, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 5. `[CFG]` lift_do_loop · Fortran L15

Lifted Fortran `DO 10 M = 1, NCOLA, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 6. `[CFG]` lift_do_loop · Fortran L47

Lifted Fortran `DO 20 N = 1, NCOLB, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 7. `[CFG]` lift_do_loop · Fortran L48

Lifted Fortran `DO 20 L = 1, NROWA, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 8. `[CFG]` lift_do_loop · Fortran L50

Lifted Fortran `DO 20 M = 1, NCOLA, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 9. `[ORACLE]` synthesize_driver · `mpyl`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/mpyl.f` and matching Rust parity test.

### 10. `[ORACLE]` golden_captured

Captured oracle golden `parity/golden/mpyl.txt` from pinned `vendor/nastran95/mis/mpyl.f`.
