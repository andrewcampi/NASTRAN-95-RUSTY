# Rusty Unit Trace: `ALG14` (`vendor/nastran95/mis/alg14.f`)

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T13:44:33Z`
- **Steps**: 22

## Reasoning Log

### 1. `[ANALYZE]` select_unit · `alg14`

Inspecting `vendor/nastran95/mis/alg14.f`. Selecting `ALG14` next because it has no unresolved callees — clean leaf boundary. It touches no COMMON blocks.

### 2. `[CFG]` strategy_state_machine

Control flow (17 GO TOs, 20 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 3. `[CFG]` lift_arith_if · Fortran L12

Line 12 `IF (NDATA-2) 240,10,70`: 3-way branch to L240/L10/L70

### 4. `[CFG]` lift_arith_if · Fortran L13

Line 13 `IF (NWOT-1) 20,40,20`: 3-way branch to L20/L40/L20

### 5. `[CFG]` lift_do_loop · Fortran L14

Lifted Fortran `DO 30 I = 1, NXY, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 6. `[CFG]` lift_arith_if · Fortran L17

Line 17 `IF (NWOT) 240,240,50`: folded `<= 0` -> L240, `> 0` -> L50

### 7. `[CFG]` lift_do_loop · Fortran L18

Lifted Fortran `DO 60 I = 1, NXY, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 8. `[CFG]` lift_do_loop · Fortran L28

Lifted Fortran `DO 80 I = 2, N, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 9. `[CFG]` lift_do_loop · Fortran L38

Lifted Fortran `DO 90 II = 2, NDATA, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 10. `[CFG]` lift_arith_if · Fortran L43

Line 43 `IF (XIN(I)-XDATA(1)) 190,190,110`: folded `<= 0` -> L190, `> 0` -> L110

### 11. `[CFG]` lift_arith_if · Fortran L44

Line 44 `IF (XIN(I)-XDATA(J+1)) 140,140,120`: folded `<= 0` -> L140, `> 0` -> L120

### 12. `[CFG]` lift_arith_if · Fortran L45

Line 45 `IF (J+1-NDATA) 130,140,140`: folded `< 0` -> L130, `>= 0` -> L140

### 13. `[CFG]` lift_arith_if · Fortran L48

Line 48 `IF (XIN(I)-XDATA(NDATA)) 150,220,220`: folded `< 0` -> L150, `>= 0` -> L220

### 14. `[CFG]` lift_arith_if · Fortran L50

Line 50 `IF (NWOT-1) 160,170,160`: 3-way branch to L160/L170/L160

### 15. `[CFG]` lift_arith_if · Fortran L54

Line 54 `IF (NWOT) 170,180,170`: 3-way branch to L170/L180/L170

### 16. `[CFG]` lift_arith_if · Fortran L58

Line 58 `IF (I-NXY) 100,100,240`: folded `<= 0` -> L100, `> 0` -> L240

### 17. `[CFG]` lift_arith_if · Fortran L61

Line 61 `IF (NWOT-1) 200,210,200`: 3-way branch to L200/L210/L200

### 18. `[CFG]` lift_arith_if · Fortran L63

Line 63 `IF (NWOT) 210,180,210`: 3-way branch to L210/L180/L210

### 19. `[CFG]` lift_arith_if · Fortran L68

Line 68 `IF (NWOT-1) 230,210,230`: 3-way branch to L230/L210/L230

### 20. `[CFG]` lift_arith_if · Fortran L70

Line 70 `IF (NWOT) 210,180,210`: 3-way branch to L210/L180/L210

### 21. `[ORACLE]` synthesize_driver · `alg14`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/alg14.f` and matching Rust parity test.

### 22. `[ORACLE]` golden_captured

Captured oracle golden `parity/golden/alg14.txt` from pinned `vendor/nastran95/mis/alg14.f`.
