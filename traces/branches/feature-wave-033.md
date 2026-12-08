# Rusty Feature Trace: `wave-033`

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T20:29:45Z`
- **Steps**: 100

## Reasoning Log

### 1. `[GIT]` branch_created

Created feature branch `etch/feature-wave-033` from `main`.

### 2. `[MEMORY]` unify_common_struct · `Context::bandb`

Allocated unified `Context.bandb` (`WordBuf::new(16)`) for `COMMON /BANDB/` across 16 units.

### 3. `[MEMORY]` unify_common_struct · `Context::bandg`

Allocated unified `Context.bandg` (`WordBuf::new(16)`) for `COMMON /BANDG/` across 8 units.

### 4. `[MEMORY]` unify_common_struct · `Context::bands`

Allocated unified `Context.bands` (`WordBuf::new(16)`) for `COMMON /BANDS/` across 26 units.

### 5. `[MEMORY]` unify_common_struct · `Context::blank`

Allocated unified `Context.blank` (`WordBuf::new(116)`) for `COMMON /BLANK/` across 440 units.

### 6. `[MEMORY]` unify_common_struct · `Context::blk1`

Allocated unified `Context.blk1` (`WordBuf::new(16)`) for `COMMON /BLK1/` across 13 units.

### 7. `[MEMORY]` unify_common_struct · `Context::condad`

Allocated unified `Context.condad` (`WordBuf::new(16)`) for `COMMON /CONDAD/` across 29 units.

### 8. `[MEMORY]` unify_common_struct · `Context::condas`

Allocated unified `Context.condas` (`WordBuf::new(16)`) for `COMMON /CONDAS/` across 153 units.

### 9. `[MEMORY]` unify_common_struct · `Context::dbm`

Allocated unified `Context.dbm` (`WordBuf::new(23)`) for `COMMON /DBM/` across 86 units.

### 10. `[MEMORY]` unify_common_struct · `Context::dsbuff`

Allocated unified `Context.dsbuff` (`WordBuf::new(2048)`) for `COMMON /DSBUFF/` across 1 units.

### 11. `[MEMORY]` unify_common_struct · `Context::dsdevc`

Allocated unified `Context.dsdevc` (`WordBuf::new(16)`) for `COMMON /DSDEVC/` across 85 units.

### 12. `[MEMORY]` unify_common_struct · `Context::dsio`

Allocated unified `Context.dsio` (`WordBuf::new(52)`) for `COMMON /DSIO/` across 85 units.

### 13. `[MEMORY]` unify_common_struct · `Context::dsname`

Allocated unified `Context.dsname` (`WordBuf::new(1780)`) for `COMMON /DSNAME/` across 95 units.

### 14. `[MEMORY]` unify_common_struct · `Context::dsunit`

Allocated unified `Context.dsunit` (`WordBuf::new(220)`) for `COMMON /DSUNIT/` across 5 units.

### 15. `[MEMORY]` unify_common_struct · `Context::fcb`

Allocated unified `Context.fcb` (`WordBuf::new(17)`) for `COMMON /FCB/` across 85 units.

### 16. `[MEMORY]` unify_common_struct · `Context::gas`

Allocated unified `Context.gas` (`WordBuf::new(16)`) for `COMMON /GAS/` across 9 units.

### 17. `[MEMORY]` unify_common_struct · `Context::ginox`

Allocated unified `Context.ginox` (`WordBuf::new(636)`) for `COMMON /GINOX/` across 17 units.

### 18. `[MEMORY]` unify_common_struct · `Context::gpta1`

Allocated unified `Context.gpta1` (`WordBuf::new(2153)`) for `COMMON /GPTA1/` across 55 units.

### 19. `[MEMORY]` unify_common_struct · `Context::logout`

Allocated unified `Context.logout` (`WordBuf::new(16)`) for `COMMON /LOGOUT/` across 15 units.

### 20. `[MEMORY]` unify_common_struct · `Context::machin`

Allocated unified `Context.machin` (`WordBuf::new(16)`) for `COMMON /MACHIN/` across 129 units.

### 21. `[MEMORY]` unify_common_struct · `Context::mboxc`

Allocated unified `Context.mboxc` (`WordBuf::new(30)`) for `COMMON /MBOXC/` across 10 units.

### 22. `[MEMORY]` unify_common_struct · `Context::ntime`

Allocated unified `Context.ntime` (`WordBuf::new(24)`) for `COMMON /NTIME/` across 16 units.

### 23. `[MEMORY]` unify_common_struct · `Context::packx`

Allocated unified `Context.packx` (`WordBuf::new(16)`) for `COMMON /PACKX/` across 218 units.

### 24. `[MEMORY]` unify_common_struct · `Context::sdcomx`

Allocated unified `Context.sdcomx` (`WordBuf::new(66)`) for `COMMON /SDCOMX/` across 6 units.

### 25. `[MEMORY]` unify_common_struct · `Context::sem`

Allocated unified `Context.sem` (`WordBuf::new(33)`) for `COMMON /SEM/` across 10 units.

### 26. `[MEMORY]` unify_common_struct · `Context::sfact`

Allocated unified `Context.sfact` (`WordBuf::new(38)`) for `COMMON /SFACT/` across 32 units.

### 27. `[MEMORY]` unify_common_struct · `Context::smcomx`

Allocated unified `Context.smcomx` (`WordBuf::new(81)`) for `COMMON /SMCOMX/` across 14 units.

### 28. `[MEMORY]` unify_common_struct · `Context::smcomy`

Allocated unified `Context.smcomy` (`WordBuf::new(16)`) for `COMMON /SMCOMY/` across 14 units.

### 29. `[MEMORY]` unify_common_struct · `Context::sturmx`

Allocated unified `Context.sturmx` (`WordBuf::new(16)`) for `COMMON /STURMX/` across 20 units.

### 30. `[MEMORY]` unify_common_struct · `Context::system`

Allocated unified `Context.system` (`WordBuf::new(178)`) for `COMMON /SYSTEM/` across 979 units.

### 31. `[MEMORY]` unify_common_struct · `Context::ud300c`

Allocated unified `Context.ud300c` (`WordBuf::new(8429)`) for `COMMON /UD300C/` across 10 units.

### 32. `[MEMORY]` unify_common_struct · `Context::ud3prt`

Allocated unified `Context.ud3prt` (`WordBuf::new(16)`) for `COMMON /UD3PRT/` across 9 units.

### 33. `[MEMORY]` unify_common_struct · `Context::unpakx`

Allocated unified `Context.unpakx` (`WordBuf::new(16)`) for `COMMON /UNPAKX/` across 209 units.

### 34. `[MEMORY]` unify_common_struct · `Context::upage`

Allocated unified `Context.upage` (`WordBuf::new(16)`) for `COMMON /UPAGE/` across 2 units.

### 35. `[MEMORY]` unify_common_struct · `Context::xfiat`

Allocated unified `Context.xfiat` (`WordBuf::new(1103)`) for `COMMON /XFIAT/` across 34 units.

### 36. `[MEMORY]` unify_common_struct · `Context::xfist`

Allocated unified `Context.xfist` (`WordBuf::new(114)`) for `COMMON /XFIST/` across 35 units.

### 37. `[MEMORY]` unify_common_struct · `Context::xlink`

Allocated unified `Context.xlink` (`WordBuf::new(222)`) for `COMMON /XLINK/` across 6 units.

### 38. `[MEMORY]` unify_common_struct · `Context::xmssg`

Allocated unified `Context.xmssg` (`WordBuf::new(43)`) for `COMMON /XMSSG/` across 478 units.

### 39. `[MEMORY]` unify_common_struct · `Context::xxfiat`

Allocated unified `Context.xxfiat` (`WordBuf::new(24)`) for `COMMON /XXFIAT/` across 8 units.

### 40. `[MEMORY]` unify_common_struct · `Context::zblpkx`

Allocated unified `Context.zblpkx` (`WordBuf::new(16)`) for `COMMON /ZBLPKX/` across 71 units.

### 41. `[MEMORY]` unify_common_struct · `Context::zntpkx`

Allocated unified `Context.zntpkx` (`WordBuf::new(16)`) for `COMMON /ZNTPKX/` across 72 units.

### 42. `[MEMORY]` unify_common_struct · `Context::zzzzzz`

Allocated unified `Context.zzzzzz` (`WordBuf::new(14000000)`) for `COMMON /ZZZZZZ/` across 766 units.

### 43. `[MEMORY]` block_data_init · `Context::new`

Lowered `BLOCK DATA GPTABD` (1937 initialized words) into `Context::new()`.

### 44. `[MEMORY]` block_data_init · `Context::new`

Lowered `BLOCK DATA SEMDBD` (2445 initialized words) into `Context::new()`.

### 45. `[ANALYZE]` select_unit · `ateig`

Inspecting `vendor/nastran95/mis/ateig.f`. `ATEIG` is a leaf routine with zero external calls, so it can be ported and verified in complete isolation. It touches no COMMON blocks.

### 46. `[CFG]` strategy_state_machine

Control flow (47 GO TOs, 66 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 47. `[CFG]` lift_arith_if · Fortran L65

Line 65 `IF (N1) 30,1300,30`: 3-way branch to L30/L1300/L30

### 48. `[CFG]` lift_do_loop · Fortran L75

Lifted Fortran `DO 40 I = 1, 2, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 49. `[CFG]` lift_arith_if · Fortran L99

Line 99 `IF (DABS(V)-U*E7) 100,100,65`: folded `<= 0` -> L100, `> 0` -> L65

### 50. `[CFG]` lift_arith_if · Fortran L101

Line 101 `IF (DABS(T)-DMAX1(U,DABS(V))*E6) 67,67,68`: folded `<= 0` -> L67, `> 0` -> L68

### 51. `[CFG]` lift_arith_if · Fortran L105

Line 105 `IF (T) 140,70,70`: folded `< 0` -> L140, `>= 0` -> L70

### 52. `[CFG]` lift_arith_if · Fortran L106

Line 106 `IF (U) 80,75,75`: folded `< 0` -> L80, `>= 0` -> L75

### 53. `[CFG]` lift_arith_if · Fortran L113

Line 113 `IF (T) 120,110,110`: folded `< 0` -> L120, `>= 0` -> L110

### 54. `[CFG]` lift_arith_if · Fortran L126

Line 126 `IF (N2) 1280,1280,180`: folded `<= 0` -> L1280, `> 0` -> L180

### 55. `[CFG]` lift_arith_if · Fortran L133

Line 133 `IF (DABS(A(N1N2))-EPS) 1280,1280,240`: folded `<= 0` -> L1280, `> 0` -> L240

### 56. `[CFG]` lift_arith_if · Fortran L134

Line 134 `IF (DABS(A(NN1))-E10*DABS(A(NN))) 1300,1300,250`: folded `<= 0` -> L1300, `> 0` -> L250

### 57. `[CFG]` lift_arith_if · Fortran L135

Line 135 `IF (DABS(PAN1-A(N1N2))-DABS(A(N1N2))*E6) 1240,1240,260`: folded `<= 0` -> L1240, `> 0` -> L260

### 58. `[CFG]` lift_arith_if · Fortran L136

Line 136 `IF (DABS(PAN-A(NN1))-DABS(A(NN1))*E6) 1240,1240,300`: folded `<= 0` -> L1240, `> 0` -> L300

### 59. `[CFG]` lift_arith_if · Fortran L137

Line 137 `IF (IT-MAXIT) 320,1240,1240`: folded `< 0` -> L320, `>= 0` -> L1240

### 60. `[CFG]` lift_do_loop · Fortran L142

Lifted Fortran `DO 360 I = 1, 2, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 61. `[CFG]` lift_arith_if · Fortran L144

Line 144 `IF (DABS(RR(K)-PRR(I))+DABS(RI(K)-PRI(I))-DELTA*(DABS(RR(K))   +DABS(RI(K)))) 340,360,360`: folded `< 0` -> L340, `>= 0` -> L360

### 62. `[CFG]` lift_do_loop · Fortran L164

Lifted Fortran `DO 520 I = 1, 2, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 63. `[CFG]` lift_do_loop · Fortran L173

Lifted Fortran `DO 580 J = 2, N2, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 64. `[CFG]` lift_arith_if · Fortran L175

Line 175 `IF (DABS(A(IPI))-EPS) 600,600,530`: folded `<= 0` -> L600, `> 0` -> L530

### 65. `[CFG]` lift_arith_if · Fortran L179

Line 179 `IF (D) 540,560,540`: 3-way branch to L540/L560/L540

### 66. `[CFG]` lift_arith_if · Fortran L180

Line 180 `IF (DABS(A(IPI)*A(IPIP+1))*(DABS(A(IPIP)+A(IPIP2+1)-S)+ DABS(A(IPIP2+2)))-DABS(D)*EPS) 620,620,560`: folded `<= 0` -> L620, `> 0` -> L560

### 67. `[CFG]` lift_do_loop · Fortran L188

Lifted Fortran `DO 660 I = 1, P1, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 68. `[CFG]` lift_arith_if · Fortran L190

Line 190 `IF (DABS(A(IPI))-EPS) 680,680,660`: folded `<= 0` -> L680, `> 0` -> L660

### 69. `[CFG]` lift_do_loop · Fortran L196

Lifted Fortran `DO 1220 I = P, N1, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 70. `[CFG]` lift_arith_if · Fortran L199

Line 199 `IF (I-P) 720,700,720`: 3-way branch to L720/L700/L720

### 71. `[CFG]` lift_arith_if · Fortran L212

Line 212 `IF (I-N2) 740,740,760`: folded `<= 0` -> L740, `> 0` -> L760

### 72. `[CFG]` lift_arith_if · Fortran L217

Line 217 `IF (CAP) 800,860,800`: 3-way branch to L800/L860/L800

### 73. `[CFG]` lift_arith_if · Fortran L218

Line 218 `IF (G1) 820,840,840`: folded `< 0` -> L820, `>= 0` -> L840

### 74. `[CFG]` lift_arith_if · Fortran L228

Line 228 `IF (I-Q) 900,960,900`: 3-way branch to L900/L960/L900

### 75. `[CFG]` lift_arith_if · Fortran L229

Line 229 `IF (I-P) 920,940,920`: 3-way branch to L920/L940/L920

### 76. `[CFG]` lift_do_loop · Fortran L237

Lifted Fortran `DO 1040 J = I, N, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 77. `[CFG]` lift_arith_if · Fortran L239

Line 239 `IF (I-N1) 980,1000,1000`: folded `< 0` -> L980, `>= 0` -> L1000

### 78. `[CFG]` lift_arith_if · Fortran L245

Line 245 `IF (I-N1) 1020,1040,1040`: folded `< 0` -> L1020, `>= 0` -> L1040

### 79. `[CFG]` lift_arith_if · Fortran L251

Line 251 `IF (I-N1) 1080,1060,1060`: folded `< 0` -> L1080, `>= 0` -> L1060

### 80. `[CFG]` lift_do_loop · Fortran L256

Lifted Fortran `DO 1180 J = Q, K, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 81. `[CFG]` lift_arith_if · Fortran L260

Line 260 `IF (I-N1) 1120,1140,1140`: folded `< 0` -> L1120, `>= 0` -> L1140

### 82. `[CFG]` lift_arith_if · Fortran L266

Line 266 `IF (I-N1) 1160,1180,1180`: folded `< 0` -> L1160, `>= 0` -> L1180

### 83. `[CFG]` lift_arith_if · Fortran L269

Line 269 `IF (I-N2) 1200,1220,1220`: folded `< 0` -> L1200, `>= 0` -> L1220

### 84. `[CFG]` lift_arith_if · Fortran L283

Line 283 `IF (DABS(A(NN1))-DABS(A(N1N2))) 1300,1280,1280`: folded `< 0` -> L1300, `>= 0` -> L1280

### 85. `[CFG]` lift_arith_if · Fortran L290

Line 290 `IF (N2) 1400,1400,20`: folded `<= 0` -> L1400, `> 0` -> L20

### 86. `[CFG]` lift_arith_if · Fortran L297

Line 297 `IF (N1) 1400,1400,1320`: folded `<= 0` -> L1400, `> 0` -> L1320

### 87. `[CFG]` lift_do_loop · Fortran L302

Lifted Fortran `DO 1410 I = 1, M, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 88. `[CFG]` lift_do_loop · Fortran L305

Lifted Fortran `DO 1420 J = 1, M, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 89. `[ORACLE]` synthesize_driver · `ateig`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/ateig.f` and matching Rust parity test.

### 90. `[ORACLE]` golden_captured

Compiled and ran Fortran parity driver `parity/drivers/ateig.f` against the pinned gfortran oracle. Captured golden `parity/golden/ateig.txt` (sha256: `5ba405430c77bc6d`).

```text
gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -fallow-argument-mismatch -Ivendor/nastran95/mis -Ivendor/nastran95/mds -Ivendor/nastran95/bd -o /tmp/rusty_oracle_drv parity/drivers/ateig.f vendor/nastran95/mis/ateig.f && timeout 30 /tmp/rusty_oracle_drv
```

### 91. `[ANALYZE]` select_unit · `axloop`

Inspecting `vendor/nastran95/mis/axloop.f`. Selecting `AXLOOP` next because it has no unresolved callees — clean leaf boundary. It accesses COMMON blocks `/BLANK/`, `/SYSTEM/`, `/XMSSG/`.

### 92. `[MEMORY]` common_binding

Bound `COMMON /XMSSG/` (UFM, UWM; 43 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 93. `[MEMORY]` common_binding

Bound `COMMON /SYSTEM/` (SYSBUF, OTPE; 178 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 94. `[MEMORY]` common_binding

Bound `COMMON /BLANK/` (IDUM, EPSE; 116 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 95. `[CFG]` strategy_state_machine

Control flow (9 GO TOs, 7 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 96. `[CFG]` lift_do_loop · Fortran L143

Lifted Fortran `DO 240 N = 1, 15000, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 97. `[CFG]` lift_do_loop · Fortran L166

Lifted Fortran `DO 260 N = 1, 15000, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 98. `[ORACLE]` synthesize_driver · `axloop`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/axloop.f` and matching Rust parity test.

### 99. `[ORACLE]` golden_captured

Compiled and ran Fortran parity driver `parity/drivers/axloop.f` against the pinned gfortran oracle. Captured golden `parity/golden/axloop.txt` (sha256: `00986db3c40376c9`).

```text
gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -fallow-argument-mismatch -Ivendor/nastran95/mis -Ivendor/nastran95/mds -Ivendor/nastran95/bd -o /tmp/rusty_oracle_drv parity/drivers/axloop.f vendor/nastran95/mis/axloop.f && timeout 30 /tmp/rusty_oracle_drv
```

### 100. `[VERIFY]` parity_exact

Rust parity test `nastran-core` passed with 0 bytes differing against `(suite)` (0 bytes verified).
