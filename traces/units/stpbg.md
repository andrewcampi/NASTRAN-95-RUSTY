# Rusty Unit Trace: `STPBG` (`vendor/nastran95/mis/stpbg.f`)

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T20:21:35Z`
- **Steps**: 9

## Reasoning Log

### 1. `[ANALYZE]` select_unit · `stpbg`

Inspecting `vendor/nastran95/mis/stpbg.f`. Selecting `STPBG` next because it has no unresolved callees — clean leaf boundary. It touches no COMMON blocks.

### 2. `[CFG]` strategy_state_machine

Control flow (1 GO TOs, 1 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 3. `[CFG]` lift_do_loop · Fortran L4

Lifted Fortran `DO 100 N = 1, NS, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 4. `[CFG]` lift_do_loop · Fortran L5

Lifted Fortran `DO 10 I = 1, 4, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 5. `[CFG]` lift_do_loop · Fortran L6

Lifted Fortran `DO 10 J = 1, 4, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 6. `[CFG]` lift_do_loop · Fortran L8

Lifted Fortran `DO 15 I = 1, 4, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 7. `[CFG]` lift_do_loop · Fortran L9

Lifted Fortran `DO 15 J = 1, 3, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 8. `[ORACLE]` synthesize_driver · `stpbg`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/stpbg.f` and matching Rust parity test.

### 9. `[ORACLE]` golden_captured

Captured oracle golden `parity/golden/stpbg.txt` from pinned `vendor/nastran95/mis/stpbg.f`.
