# Rusty Unit Trace: `ATEIG` (`vendor/nastran95/mis/ateig.f`)

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T20:29:45Z`
- **Steps**: 46

## Reasoning Log

### 1. `[ANALYZE]` select_unit · `ateig`

Inspecting `vendor/nastran95/mis/ateig.f`. `ATEIG` is a leaf routine with zero external calls, so it can be ported and verified in complete isolation. It touches no COMMON blocks.

### 2. `[CFG]` strategy_state_machine

Control flow (47 GO TOs, 66 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 3. `[CFG]` lift_arith_if · Fortran L65

Line 65 `IF (N1) 30,1300,30`: 3-way branch to L30/L1300/L30

### 4. `[CFG]` lift_do_loop · Fortran L75

Lifted Fortran `DO 40 I = 1, 2, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 5. `[CFG]` lift_arith_if · Fortran L99

Line 99 `IF (DABS(V)-U*E7) 100,100,65`: folded `<= 0` -> L100, `> 0` -> L65

### 6. `[CFG]` lift_arith_if · Fortran L101

Line 101 `IF (DABS(T)-DMAX1(U,DABS(V))*E6) 67,67,68`: folded `<= 0` -> L67, `> 0` -> L68

### 7. `[CFG]` lift_arith_if · Fortran L105

Line 105 `IF (T) 140,70,70`: folded `< 0` -> L140, `>= 0` -> L70

### 8. `[CFG]` lift_arith_if · Fortran L106

Line 106 `IF (U) 80,75,75`: folded `< 0` -> L80, `>= 0` -> L75

### 9. `[CFG]` lift_arith_if · Fortran L113

Line 113 `IF (T) 120,110,110`: folded `< 0` -> L120, `>= 0` -> L110

### 10. `[CFG]` lift_arith_if · Fortran L126

Line 126 `IF (N2) 1280,1280,180`: folded `<= 0` -> L1280, `> 0` -> L180

### 11. `[CFG]` lift_arith_if · Fortran L133

Line 133 `IF (DABS(A(N1N2))-EPS) 1280,1280,240`: folded `<= 0` -> L1280, `> 0` -> L240

### 12. `[CFG]` lift_arith_if · Fortran L134

Line 134 `IF (DABS(A(NN1))-E10*DABS(A(NN))) 1300,1300,250`: folded `<= 0` -> L1300, `> 0` -> L250

### 13. `[CFG]` lift_arith_if · Fortran L135

Line 135 `IF (DABS(PAN1-A(N1N2))-DABS(A(N1N2))*E6) 1240,1240,260`: folded `<= 0` -> L1240, `> 0` -> L260

### 14. `[CFG]` lift_arith_if · Fortran L136

Line 136 `IF (DABS(PAN-A(NN1))-DABS(A(NN1))*E6) 1240,1240,300`: folded `<= 0` -> L1240, `> 0` -> L300

### 15. `[CFG]` lift_arith_if · Fortran L137

Line 137 `IF (IT-MAXIT) 320,1240,1240`: folded `< 0` -> L320, `>= 0` -> L1240

### 16. `[CFG]` lift_do_loop · Fortran L142

Lifted Fortran `DO 360 I = 1, 2, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 17. `[CFG]` lift_arith_if · Fortran L144

Line 144 `IF (DABS(RR(K)-PRR(I))+DABS(RI(K)-PRI(I))-DELTA*(DABS(RR(K))   +DABS(RI(K)))) 340,360,360`: folded `< 0` -> L340, `>= 0` -> L360

### 18. `[CFG]` lift_do_loop · Fortran L164

Lifted Fortran `DO 520 I = 1, 2, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 19. `[CFG]` lift_do_loop · Fortran L173

Lifted Fortran `DO 580 J = 2, N2, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 20. `[CFG]` lift_arith_if · Fortran L175

Line 175 `IF (DABS(A(IPI))-EPS) 600,600,530`: folded `<= 0` -> L600, `> 0` -> L530

### 21. `[CFG]` lift_arith_if · Fortran L179

Line 179 `IF (D) 540,560,540`: 3-way branch to L540/L560/L540

### 22. `[CFG]` lift_arith_if · Fortran L180

Line 180 `IF (DABS(A(IPI)*A(IPIP+1))*(DABS(A(IPIP)+A(IPIP2+1)-S)+ DABS(A(IPIP2+2)))-DABS(D)*EPS) 620,620,560`: folded `<= 0` -> L620, `> 0` -> L560

### 23. `[CFG]` lift_do_loop · Fortran L188

Lifted Fortran `DO 660 I = 1, P1, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 24. `[CFG]` lift_arith_if · Fortran L190

Line 190 `IF (DABS(A(IPI))-EPS) 680,680,660`: folded `<= 0` -> L680, `> 0` -> L660

### 25. `[CFG]` lift_do_loop · Fortran L196

Lifted Fortran `DO 1220 I = P, N1, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 26. `[CFG]` lift_arith_if · Fortran L199

Line 199 `IF (I-P) 720,700,720`: 3-way branch to L720/L700/L720

### 27. `[CFG]` lift_arith_if · Fortran L212

Line 212 `IF (I-N2) 740,740,760`: folded `<= 0` -> L740, `> 0` -> L760

### 28. `[CFG]` lift_arith_if · Fortran L217

Line 217 `IF (CAP) 800,860,800`: 3-way branch to L800/L860/L800

### 29. `[CFG]` lift_arith_if · Fortran L218

Line 218 `IF (G1) 820,840,840`: folded `< 0` -> L820, `>= 0` -> L840

### 30. `[CFG]` lift_arith_if · Fortran L228

Line 228 `IF (I-Q) 900,960,900`: 3-way branch to L900/L960/L900

### 31. `[CFG]` lift_arith_if · Fortran L229

Line 229 `IF (I-P) 920,940,920`: 3-way branch to L920/L940/L920

### 32. `[CFG]` lift_do_loop · Fortran L237

Lifted Fortran `DO 1040 J = I, N, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 33. `[CFG]` lift_arith_if · Fortran L239

Line 239 `IF (I-N1) 980,1000,1000`: folded `< 0` -> L980, `>= 0` -> L1000

### 34. `[CFG]` lift_arith_if · Fortran L245

Line 245 `IF (I-N1) 1020,1040,1040`: folded `< 0` -> L1020, `>= 0` -> L1040

### 35. `[CFG]` lift_arith_if · Fortran L251

Line 251 `IF (I-N1) 1080,1060,1060`: folded `< 0` -> L1080, `>= 0` -> L1060

### 36. `[CFG]` lift_do_loop · Fortran L256

Lifted Fortran `DO 1180 J = Q, K, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 37. `[CFG]` lift_arith_if · Fortran L260

Line 260 `IF (I-N1) 1120,1140,1140`: folded `< 0` -> L1120, `>= 0` -> L1140

### 38. `[CFG]` lift_arith_if · Fortran L266

Line 266 `IF (I-N1) 1160,1180,1180`: folded `< 0` -> L1160, `>= 0` -> L1180

### 39. `[CFG]` lift_arith_if · Fortran L269

Line 269 `IF (I-N2) 1200,1220,1220`: folded `< 0` -> L1200, `>= 0` -> L1220

### 40. `[CFG]` lift_arith_if · Fortran L283

Line 283 `IF (DABS(A(NN1))-DABS(A(N1N2))) 1300,1280,1280`: folded `< 0` -> L1300, `>= 0` -> L1280

### 41. `[CFG]` lift_arith_if · Fortran L290

Line 290 `IF (N2) 1400,1400,20`: folded `<= 0` -> L1400, `> 0` -> L20

### 42. `[CFG]` lift_arith_if · Fortran L297

Line 297 `IF (N1) 1400,1400,1320`: folded `<= 0` -> L1400, `> 0` -> L1320

### 43. `[CFG]` lift_do_loop · Fortran L302

Lifted Fortran `DO 1410 I = 1, M, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 44. `[CFG]` lift_do_loop · Fortran L305

Lifted Fortran `DO 1420 J = 1, M, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 45. `[ORACLE]` synthesize_driver · `ateig`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/ateig.f` and matching Rust parity test.

### 46. `[ORACLE]` golden_captured

Captured oracle golden `parity/golden/ateig.txt` from pinned `vendor/nastran95/mis/ateig.f`.
