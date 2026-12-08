# Rusty Unit Trace: `PIKLVL` (`vendor/nastran95/mis/piklvl.f`)

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T21:23:39Z`
- **Steps**: 14

## Reasoning Log

### 1. `[ANALYZE]` select_unit · `piklvl`

Inspecting `vendor/nastran95/mis/piklvl.f`. Selecting `PIKLVL` next because it has no unresolved callees — clean leaf boundary. It accesses COMMON blocks `/BANDG/`.

### 2. `[MEMORY]` common_binding

Bound `COMMON /BANDG/` (IDUM, IDPTH; 3 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 3. `[CFG]` strategy_state_machine

Control flow (7 GO TOs, 9 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 4. `[CFG]` lift_arith_if · Fortran L44

Line 44 `IF (SIZE(N)-SIZE(I)) 60,60,50`: folded `<= 0` -> L60, `> 0` -> L50

### 5. `[CFG]` lift_arith_if · Fortran L54

Line 54 `IF (J-K) 20,20,10`: folded `<= 0` -> L20, `> 0` -> L10

### 6. `[CFG]` lift_do_loop · Fortran L65

Lifted Fortran `DO 270 I = 1, XC, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 7. `[CFG]` lift_do_loop · Fortran L71

Lifted Fortran `DO 200 K = 1, IDPTH, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 8. `[CFG]` lift_do_loop · Fortran L78

Lifted Fortran `DO 210 K = J, END, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 9. `[CFG]` lift_do_loop · Fortran L91

Lifted Fortran `DO 220 K = 1, IDPTH, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 10. `[CFG]` lift_do_loop · Fortran L107

Lifted Fortran `DO 230 K = J, END, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 11. `[CFG]` lift_do_loop · Fortran L114

Lifted Fortran `DO 240 K = 1, IDPTH, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 12. `[CFG]` lift_do_loop · Fortran L121

Lifted Fortran `DO 260 K = 1, IDPTH, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 13. `[ORACLE]` synthesize_driver · `piklvl`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/piklvl.f` and matching Rust parity test.

### 14. `[ORACLE]` golden_captured

Captured oracle golden `parity/golden/piklvl.txt` from pinned `vendor/nastran95/mis/piklvl.f`.
