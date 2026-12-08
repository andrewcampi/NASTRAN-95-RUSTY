# Rusty Unit Trace: `SDCOM2` (`vendor/nastran95/mis/sdcom2.f`)

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T20:24:14Z`
- **Steps**: 16

## Reasoning Log

### 1. `[ANALYZE]` select_unit · `sdcom2`

Inspecting `vendor/nastran95/mis/sdcom2.f`. `SDCOM2` is a leaf routine with zero external calls, so it can be ported and verified in complete isolation. It accesses COMMON blocks `/SDCOMX/`.

### 2. `[MEMORY]` common_binding

Bound `COMMON /SDCOMX/` (ROW, C, SPFLG, START, FRSTPC, LASTPL, LASTI; 66 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 3. `[CFG]` strategy_state_machine

Control flow (13 GO TOs, 13 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 4. `[CFG]` lift_do_loop · Fortran L15

Lifted Fortran `DO 48 I = START, IEND, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 5. `[CFG]` lift_do_loop · Fortran L20

Lifted Fortran `DO 10 K = I, LASTPL, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 6. `[CFG]` lift_do_loop · Fortran L24

Lifted Fortran `DO 18 K = K1, C, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 7. `[CFG]` lift_do_loop · Fortran L35

Lifted Fortran `DO 148 I = ISTART, LASTI, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 8. `[CFG]` lift_do_loop · Fortran L40

Lifted Fortran `DO 118 K = I, C, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 9. `[CFG]` lift_do_loop · Fortran L48

Lifted Fortran `DO 128 K = I, C, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 10. `[CFG]` lift_do_loop · Fortran L57

Lifted Fortran `DO 248 I = START, IEND, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 11. `[CFG]` lift_do_loop · Fortran L62

Lifted Fortran `DO 238 K = I, LASTPL, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 12. `[CFG]` lift_do_loop · Fortran L70

Lifted Fortran `DO 348 I = ISTART, LASTI, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 13. `[CFG]` lift_do_loop · Fortran L75

Lifted Fortran `DO 318 K = I, C, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 14. `[CFG]` lift_do_loop · Fortran L83

Lifted Fortran `DO 328 K = I, C, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 15. `[ORACLE]` synthesize_driver · `sdcom2`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/sdcom2.f` and matching Rust parity test.

### 16. `[ORACLE]` golden_captured

Captured oracle golden `parity/golden/sdcom2.txt` from pinned `vendor/nastran95/mis/sdcom2.f`.
