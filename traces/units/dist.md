# Rusty Unit Trace: `DIST` (`vendor/nastran95/mis/dist.f`)

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T20:32:15Z`
- **Steps**: 11

## Reasoning Log

### 1. `[ANALYZE]` select_unit · `dist`

Inspecting `vendor/nastran95/mis/dist.f`. Selecting `DIST` next because it has no unresolved callees — clean leaf boundary. It accesses COMMON blocks `/BANDS/`, `/SYSTEM/`.

### 2. `[MEMORY]` common_binding

Bound `COMMON /SYSTEM/` (ISYS, NOUT; 178 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 3. `[MEMORY]` common_binding

Bound `COMMON /BANDS/` (NN, MM; 11 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 4. `[CFG]` strategy_state_machine

Control flow (2 GO TOs, 2 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 5. `[CFG]` lift_do_loop · Fortran L16

Lifted Fortran `DO 10 I = 1, MM1, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 6. `[CFG]` lift_do_loop · Fortran L18

Lifted Fortran `DO 20 I = 1, NN, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 7. `[CFG]` lift_do_loop · Fortran L26

Lifted Fortran `DO 30 I = 1, MM1, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 8. `[CFG]` lift_do_loop · Fortran L35

Lifted Fortran `DO 40 I = 2, MM1, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 9. `[CFG]` lift_do_loop · Fortran L38

Lifted Fortran `DO 50 I = 1, MM1, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 10. `[ORACLE]` synthesize_driver · `dist`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/dist.f` and matching Rust parity test.

### 11. `[ORACLE]` golden_captured

Captured oracle golden `parity/golden/dist.txt` from pinned `vendor/nastran95/mis/dist.f`.
