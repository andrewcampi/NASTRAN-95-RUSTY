# Rusty Unit Trace: `SDCOM3` (`vendor/nastran95/mis/sdcom3.f`)

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T20:24:15Z`
- **Steps**: 9

## Reasoning Log

### 1. `[ANALYZE]` select_unit · `sdcom3`

Inspecting `vendor/nastran95/mis/sdcom3.f`. `SDCOM3` is a leaf routine with zero external calls, so it can be ported and verified in complete isolation. It accesses COMMON blocks `/SDCOMX/`.

### 2. `[MEMORY]` common_binding

Bound `COMMON /SDCOMX/` (ROW, C, SPFLG, START, FRSTPC, LASTPL, LASTI, SC; 66 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 3. `[CFG]` strategy_state_machine

Control flow (8 GO TOs, 6 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 4. `[CFG]` lift_do_loop · Fortran L22

Lifted Fortran `DO 48 I = START, LASTI, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 5. `[CFG]` lift_do_loop · Fortran L31

Lifted Fortran `DO 18 K = K1, C, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 6. `[CFG]` lift_do_loop · Fortran L45

Lifted Fortran `DO 28 K = I, C, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 7. `[CFG]` lift_do_loop · Fortran L55

Lifted Fortran `DO 38 K = I, LASTPL, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 8. `[ORACLE]` synthesize_driver · `sdcom3`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/sdcom3.f` and matching Rust parity test.

### 9. `[ORACLE]` golden_captured

Captured oracle golden `parity/golden/sdcom3.txt` from pinned `vendor/nastran95/mis/sdcom3.f`.
