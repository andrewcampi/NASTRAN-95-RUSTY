# Rusty Unit Trace: `ALG15` (`vendor/nastran95/mis/alg15.f`)

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T13:44:34Z`
- **Steps**: 22

## Reasoning Log

### 1. `[ANALYZE]` select_unit · `alg15`

Inspecting `vendor/nastran95/mis/alg15.f`. Selecting `ALG15` next because it has no unresolved callees — clean leaf boundary. It touches no COMMON blocks.

### 2. `[CFG]` strategy_state_machine

Control flow (27 GO TOs, 34 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 3. `[CFG]` lift_arith_if · Fortran L8

Line 8 `IF (NDATA-1) 10,10,30`: folded `<= 0` -> L10, `> 0` -> L30

### 4. `[CFG]` lift_do_loop · Fortran L9

Lifted Fortran `DO 20 I = 1, NXY, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 5. `[CFG]` lift_arith_if · Fortran L12

Line 12 `IF (NDATA-2) 50,50,40`: folded `<= 0` -> L50, `> 0` -> L40

### 6. `[CFG]` lift_arith_if · Fortran L13

Line 13 `IF (NTYPE) 180,180,50`: folded `<= 0` -> L180, `> 0` -> L50

### 7. `[CFG]` lift_arith_if · Fortran L16

Line 16 `IF (XIN(I)-XDATA(2)) 130,130,70`: folded `<= 0` -> L130, `> 0` -> L70

### 8. `[CFG]` lift_arith_if · Fortran L17

Line 17 `IF (XIN(I)-XDATA(NDATA-1)) 80,140,140`: folded `< 0` -> L80, `>= 0` -> L140

### 9. `[CFG]` lift_arith_if · Fortran L18

Line 18 `IF (XIN(I)-XDATA(J)) 100,120,90`: 3-way branch to L100/L120/L90

### 10. `[CFG]` lift_arith_if · Fortran L19

Line 19 `IF (XIN(I)-XDATA(J+1)) 120,120,100`: folded `<= 0` -> L120, `> 0` -> L100

### 11. `[CFG]` lift_arith_if · Fortran L21

Line 21 `IF (J-NDATA) 80,110,110`: folded `< 0` -> L80, `>= 0` -> L110

### 12. `[CFG]` lift_arith_if · Fortran L32

Line 32 `IF (I-NXY) 160,170,170`: folded `< 0` -> L160, `>= 0` -> L170

### 13. `[CFG]` lift_do_loop · Fortran L40

Lifted Fortran `DO 190 I = 2, N, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 14. `[CFG]` lift_do_loop · Fortran L47

Lifted Fortran `DO 200 II = 2, N, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 15. `[CFG]` lift_arith_if · Fortran L53

Line 53 `IF (XIN(I)-XDATA(1)) 230,260,220`: 3-way branch to L230/L260/L220

### 16. `[CFG]` lift_arith_if · Fortran L54

Line 54 `IF (XIN(I)-XDATA(NDATA)) 280,270,240`: 3-way branch to L280/L270/L240

### 17. `[CFG]` lift_arith_if · Fortran L68

Line 68 `IF (XIN(I)-XDATA(J)) 300,320,290`: 3-way branch to L300/L320/L290

### 18. `[CFG]` lift_arith_if · Fortran L69

Line 69 `IF (XIN(I)-XDATA(J+1)) 340,330,300`: 3-way branch to L340/L330/L300

### 19. `[CFG]` lift_arith_if · Fortran L71

Line 71 `IF (J-NDATA) 280,310,310`: folded `< 0` -> L280, `>= 0` -> L310

### 20. `[CFG]` lift_arith_if · Fortran L82

Line 82 `IF (I-NXY) 360,370,370`: folded `< 0` -> L360, `>= 0` -> L370

### 21. `[ORACLE]` synthesize_driver · `alg15`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/alg15.f` and matching Rust parity test.

### 22. `[ORACLE]` golden_captured

Captured oracle golden `parity/golden/alg15.txt` from pinned `vendor/nastran95/mis/alg15.f`.
