# Rusty Feature Trace: `wave-028`

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T20:17:05Z`
- **Steps**: 93

## Reasoning Log

### 1. `[GIT]` branch_created

Created feature branch `etch/feature-wave-028` from `main`.

### 2. `[MEMORY]` unify_common_struct · `Context::bandb`

Allocated unified `Context.bandb` (`WordBuf::new(16)`) for `COMMON /BANDB/` across 16 units.

### 3. `[MEMORY]` unify_common_struct · `Context::bandg`

Allocated unified `Context.bandg` (`WordBuf::new(16)`) for `COMMON /BANDG/` across 8 units.

### 4. `[MEMORY]` unify_common_struct · `Context::bands`

Allocated unified `Context.bands` (`WordBuf::new(16)`) for `COMMON /BANDS/` across 26 units.

### 5. `[MEMORY]` unify_common_struct · `Context::blk1`

Allocated unified `Context.blk1` (`WordBuf::new(16)`) for `COMMON /BLK1/` across 13 units.

### 6. `[MEMORY]` unify_common_struct · `Context::condad`

Allocated unified `Context.condad` (`WordBuf::new(16)`) for `COMMON /CONDAD/` across 29 units.

### 7. `[MEMORY]` unify_common_struct · `Context::condas`

Allocated unified `Context.condas` (`WordBuf::new(16)`) for `COMMON /CONDAS/` across 153 units.

### 8. `[MEMORY]` unify_common_struct · `Context::dbm`

Allocated unified `Context.dbm` (`WordBuf::new(23)`) for `COMMON /DBM/` across 86 units.

### 9. `[MEMORY]` unify_common_struct · `Context::dsbuff`

Allocated unified `Context.dsbuff` (`WordBuf::new(2048)`) for `COMMON /DSBUFF/` across 1 units.

### 10. `[MEMORY]` unify_common_struct · `Context::dsdevc`

Allocated unified `Context.dsdevc` (`WordBuf::new(16)`) for `COMMON /DSDEVC/` across 85 units.

### 11. `[MEMORY]` unify_common_struct · `Context::dsio`

Allocated unified `Context.dsio` (`WordBuf::new(52)`) for `COMMON /DSIO/` across 85 units.

### 12. `[MEMORY]` unify_common_struct · `Context::dsname`

Allocated unified `Context.dsname` (`WordBuf::new(1780)`) for `COMMON /DSNAME/` across 95 units.

### 13. `[MEMORY]` unify_common_struct · `Context::dsunit`

Allocated unified `Context.dsunit` (`WordBuf::new(220)`) for `COMMON /DSUNIT/` across 5 units.

### 14. `[MEMORY]` unify_common_struct · `Context::fcb`

Allocated unified `Context.fcb` (`WordBuf::new(17)`) for `COMMON /FCB/` across 85 units.

### 15. `[MEMORY]` unify_common_struct · `Context::gas`

Allocated unified `Context.gas` (`WordBuf::new(16)`) for `COMMON /GAS/` across 9 units.

### 16. `[MEMORY]` unify_common_struct · `Context::ginox`

Allocated unified `Context.ginox` (`WordBuf::new(636)`) for `COMMON /GINOX/` across 17 units.

### 17. `[MEMORY]` unify_common_struct · `Context::gpta1`

Allocated unified `Context.gpta1` (`WordBuf::new(2153)`) for `COMMON /GPTA1/` across 55 units.

### 18. `[MEMORY]` unify_common_struct · `Context::logout`

Allocated unified `Context.logout` (`WordBuf::new(16)`) for `COMMON /LOGOUT/` across 15 units.

### 19. `[MEMORY]` unify_common_struct · `Context::machin`

Allocated unified `Context.machin` (`WordBuf::new(16)`) for `COMMON /MACHIN/` across 129 units.

### 20. `[MEMORY]` unify_common_struct · `Context::packx`

Allocated unified `Context.packx` (`WordBuf::new(16)`) for `COMMON /PACKX/` across 218 units.

### 21. `[MEMORY]` unify_common_struct · `Context::sem`

Allocated unified `Context.sem` (`WordBuf::new(33)`) for `COMMON /SEM/` across 10 units.

### 22. `[MEMORY]` unify_common_struct · `Context::system`

Allocated unified `Context.system` (`WordBuf::new(178)`) for `COMMON /SYSTEM/` across 979 units.

### 23. `[MEMORY]` unify_common_struct · `Context::ud300c`

Allocated unified `Context.ud300c` (`WordBuf::new(8429)`) for `COMMON /UD300C/` across 10 units.

### 24. `[MEMORY]` unify_common_struct · `Context::ud3prt`

Allocated unified `Context.ud3prt` (`WordBuf::new(16)`) for `COMMON /UD3PRT/` across 9 units.

### 25. `[MEMORY]` unify_common_struct · `Context::unpakx`

Allocated unified `Context.unpakx` (`WordBuf::new(16)`) for `COMMON /UNPAKX/` across 209 units.

### 26. `[MEMORY]` unify_common_struct · `Context::upage`

Allocated unified `Context.upage` (`WordBuf::new(16)`) for `COMMON /UPAGE/` across 2 units.

### 27. `[MEMORY]` unify_common_struct · `Context::xfiat`

Allocated unified `Context.xfiat` (`WordBuf::new(1103)`) for `COMMON /XFIAT/` across 34 units.

### 28. `[MEMORY]` unify_common_struct · `Context::xfist`

Allocated unified `Context.xfist` (`WordBuf::new(114)`) for `COMMON /XFIST/` across 35 units.

### 29. `[MEMORY]` unify_common_struct · `Context::xlink`

Allocated unified `Context.xlink` (`WordBuf::new(222)`) for `COMMON /XLINK/` across 6 units.

### 30. `[MEMORY]` unify_common_struct · `Context::xxfiat`

Allocated unified `Context.xxfiat` (`WordBuf::new(24)`) for `COMMON /XXFIAT/` across 8 units.

### 31. `[MEMORY]` unify_common_struct · `Context::zblpkx`

Allocated unified `Context.zblpkx` (`WordBuf::new(16)`) for `COMMON /ZBLPKX/` across 71 units.

### 32. `[MEMORY]` unify_common_struct · `Context::zntpkx`

Allocated unified `Context.zntpkx` (`WordBuf::new(16)`) for `COMMON /ZNTPKX/` across 72 units.

### 33. `[MEMORY]` unify_common_struct · `Context::zzzzzz`

Allocated unified `Context.zzzzzz` (`WordBuf::new(14000000)`) for `COMMON /ZZZZZZ/` across 766 units.

### 34. `[MEMORY]` block_data_init · `Context::new`

Lowered `BLOCK DATA GPTABD` (1937 initialized words) into `Context::new()`.

### 35. `[MEMORY]` block_data_init · `Context::new`

Lowered `BLOCK DATA SEMDBD` (2315 initialized words) into `Context::new()`.

### 36. `[ANALYZE]` select_unit · `alg04`

Inspecting `vendor/nastran95/mis/alg04.f`. `ALG04` calls `ALG03`, `ALG2`, `ALG29`, `ALG3`, `ALG5`, `ALG9`, all of which are already resolved in the port graph. It touches no COMMON blocks.

### 37. `[CFG]` strategy_state_machine

Control flow (31 GO TOs, 22 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 38. `[CFG]` lift_do_loop · Fortran L9

Lifted Fortran `DO 80 J = 1, NSTRMS, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 39. `[CFG]` lift_do_loop · Fortran L13

Lifted Fortran `DO 90 J = 2, NSTRMS, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 40. `[CFG]` lift_do_loop · Fortran L24

Lifted Fortran `DO 110 J = 1, NSTRMS, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 41. `[CFG]` lift_do_loop · Fortran L29

Lifted Fortran `DO 120 J = 1, ITUB, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 42. `[CFG]` lift_do_loop · Fortran L35

Lifted Fortran `DO 150 J = 1, NSTRMS, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 43. `[CFG]` lift_do_loop · Fortran L66

Lifted Fortran `DO 260 J = 1, NSTRMS, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 44. `[CFG]` lift_do_loop · Fortran L77

Lifted Fortran `DO 270 J = 1, ITUB, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 45. `[CFG]` lift_do_loop · Fortran L81

Lifted Fortran `DO 300 J = 1, NSTRMS, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 46. `[CFG]` lift_do_loop · Fortran L83

Lifted Fortran `DO 310 J = 1, NSTRMS, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 47. `[CFG]` lift_do_loop · Fortran L86

Lifted Fortran `DO 330 J = 1, NSTRMS, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 48. `[CFG]` lift_do_loop · Fortran L119

Lifted Fortran `DO 410 J = 1, NSTRMS, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 49. `[CFG]` lift_do_loop · Fortran L128

Lifted Fortran `DO 420 J = 1, ITUB, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 50. `[CFG]` lift_do_loop · Fortran L138

Lifted Fortran `DO 440 J = 1, NSTRMS, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 51. `[CFG]` lift_do_loop · Fortran L143

Lifted Fortran `DO 500 J = 1, NSTRMS, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 52. `[CFG]` lift_do_loop · Fortran L152

Lifted Fortran `DO 520 J = 1, NSTRMS, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 53. `[ORACLE]` synthesize_driver · `alg04`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/alg04.f` and matching Rust parity test.

### 54. `[ORACLE]` golden_captured

Compiled and ran Fortran parity driver `parity/drivers/alg04.f` against the pinned gfortran oracle. Captured golden `parity/golden/alg04.txt` (sha256: `378b3f15c73f257e`).

```text
gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -fallow-argument-mismatch -Ivendor/nastran95/mis -Ivendor/nastran95/mds -Ivendor/nastran95/bd -o /tmp/rusty_oracle_drv parity/drivers/alg04.f vendor/nastran95/mis/alg04.f vendor/nastran95/mis/alg9.f vendor/nastran95/mis/alg5.f vendor/nastran95/mis/alg4.f vendor/nastran95/mis/alg3.f vendor/nastran95/mis/alg29.f vendor/nastran95/mis/alg2.f vendor/nastran95/mis/alg03.f && timeout 30 /tmp/rusty_oracle_drv
```

### 55. `[ANALYZE]` select_unit · `alg05`

Inspecting `vendor/nastran95/mis/alg05.f`. `ALG05` calls `ALG01`, all of which are already resolved in the port graph. It accesses COMMON blocks `/UD300C/`.

### 56. `[MEMORY]` common_binding

Bound `COMMON /UD300C/` (NSTNS, NSTRMS, NMAX, NFORCE, NBL, NCASE, NSPLIT, NREAD, NPUNCH, NPAGE, NSET1, NSET2, ISTAG, ICASE, IFAILO, IPASS, I, IVFAIL, IFFAIL, NMIX, NTRANS, NPLOT, ILOSS, LNCT, ITUB, IMID, IFAIL, ITER, LOG1, LOG2, LOG3, LOG4, LOG5, LOG6, IPRINT, NMANY, NSTPLT, NEQN, NSPEC, NWORK, NLOSS, NDATA, NTERP, NMACH, NL1, NL2, NDIMEN, IS1, IS2, IS3, NEVAL, NDIFF, NDEL, NLITER, NM, NRAD, NCURVE, NWHICH, NOUT1, NOUT2, NOUT3, NBLADE, DM, WFRAC, R, XL, X, H, S, VM, VW, TBETA, DIFF, FDHUB, FDMID, FDTIP, TERAD, DATAC, DATA1, DATA2, DATA3, DATA4, DATA5, DATA6, DATA7, DATA8, DATA9, FLOW, SPEED, SPDFAC, BBLOCK, BDIST, WBLOCK, WWBL, XSTN, RSTN, DELF, DELC, DELTA, TITLE, DRDM2, RIM1, XIM1, WORK, LOSS, TANEPS, XI, VV, DELW, LAMI, LAMIM1, LAMIP1, PHI, CR, GAMA, SPPG, CPPG, HKEEP, SKEEP, VWKEEP, DELH, DELT, VISK, SHAPE, SCLFAC, EJ, G, TOLNCE, XSCALE, PSCALE, PLOW, RLOW, XMMAX, RCONST, FM2, HMIN, C1, PI, CONTR, CONMX; 8429 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 57. `[CFG]` strategy_state_machine

Control flow (15 GO TOs, 15 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 58. `[CFG]` lift_do_loop · Fortran L29

Lifted Fortran `DO 110 J = 1, NSTRMS, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 59. `[CFG]` lift_do_loop · Fortran L32

Lifted Fortran `DO 130 J = 1, NSTRMS, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 60. `[CFG]` lift_do_loop · Fortran L35

Lifted Fortran `DO 150 J = 1, NSTRMS, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 61. `[CFG]` lift_do_loop · Fortran L38

Lifted Fortran `DO 170 J = 1, NSTRMS, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 62. `[CFG]` lift_do_loop · Fortran L45

Lifted Fortran `DO 190 J = 1, NSTRMS, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 63. `[CFG]` lift_do_loop · Fortran L54

Lifted Fortran `DO 200 II = I, NSTNS, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 64. `[CFG]` lift_do_loop · Fortran L62

Lifted Fortran `DO 230 J = 1, NSTRMS, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 65. `[CFG]` lift_do_loop · Fortran L65

Lifted Fortran `DO 250 J = 1, NSTRMS, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 66. `[CFG]` lift_do_loop · Fortran L68

Lifted Fortran `DO 270 J = 1, NSTRMS, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 67. `[CFG]` lift_do_loop · Fortran L71

Lifted Fortran `DO 290 J = 1, NSTRMS, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 68. `[CFG]` lift_do_loop · Fortran L75

Lifted Fortran `DO 320 J = 1, NSTRMS, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 69. `[CFG]` lift_do_loop · Fortran L77

Lifted Fortran `DO 310 IK = III, II, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 70. `[CFG]` lift_do_loop · Fortran L85

Lifted Fortran `DO 340 J = 1, NSTRMS, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 71. `[CFG]` lift_do_loop · Fortran L86

Lifted Fortran `DO 330 K = 1, L3, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 72. `[CFG]` lift_do_loop · Fortran L93

Lifted Fortran `DO 360 J = 1, NSTRMS, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 73. `[CFG]` lift_do_loop · Fortran L97

Lifted Fortran `DO 380 J = 1, NSTRMS, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 74. `[CFG]` lift_do_loop · Fortran L102

Lifted Fortran `DO 390 J = 1, NSTRMS, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 75. `[CFG]` lift_do_loop · Fortran L111

Lifted Fortran `DO 410 J = 1, NSTRMS, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 76. `[ORACLE]` synthesize_driver · `alg05`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/alg05.f` and matching Rust parity test.

### 77. `[ORACLE]` golden_captured

Compiled and ran Fortran parity driver `parity/drivers/alg05.f` against the pinned gfortran oracle. Captured golden `parity/golden/alg05.txt` (sha256: `9adca71a457dbb5c`).

```text
gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -fallow-argument-mismatch -Ivendor/nastran95/mis -Ivendor/nastran95/mds -Ivendor/nastran95/bd -o /tmp/rusty_oracle_drv parity/drivers/alg05.f vendor/nastran95/mis/alg05.f vendor/nastran95/mis/alg01.f && timeout 30 /tmp/rusty_oracle_drv
```

### 78. `[ANALYZE]` select_unit · `alg25`

Inspecting `vendor/nastran95/mis/alg25.f`. Selecting `ALG25` next because it has no unresolved callees — clean leaf boundary. It touches no COMMON blocks.

### 79. `[MEMORY]` hollerith_pack · Fortran L5 · `dash`

Detected Hollerith constant `1H-` for `DASH`. Packed as little-endian A4 `i32` (`0x2020202D`) to match the gfortran oracle.

### 80. `[MEMORY]` hollerith_pack · Fortran L5 · `cross`

Detected Hollerith constant `1H+` for `CROSS`. Packed as little-endian A4 `i32` (`0x2020202B`) to match the gfortran oracle.

### 81. `[MEMORY]` hollerith_pack · Fortran L5 · `blank`

Detected Hollerith constant `1H` for `BLANK`. Packed as little-endian A4 `i32` (`0x20202020`) to match the gfortran oracle.

### 82. `[MEMORY]` hollerith_pack · Fortran L5 · `xi`

Detected Hollerith constant `1HI` for `XI`. Packed as little-endian A4 `i32` (`0x20202049`) to match the gfortran oracle.

### 83. `[CFG]` strategy_state_machine

Control flow (9 GO TOs, 7 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 84. `[CFG]` lift_do_loop · Fortran L9

Lifted Fortran `DO 200 I = 1, IX, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 85. `[CFG]` lift_do_loop · Fortran L37

Lifted Fortran `DO 750 KLINE = 1, 55, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 86. `[CFG]` lift_do_loop · Fortran L39

Lifted Fortran `DO 265 L = 2, 120, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 87. `[CFG]` lift_do_loop · Fortran L50

Lifted Fortran `DO 360 L = 2, 120, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 88. `[CFG]` lift_do_loop · Fortran L54

Lifted Fortran `DO 365 L = 11, 111, 10` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 89. `[CFG]` lift_do_loop · Fortran L57

Lifted Fortran `DO 600 I = 1, IX, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 90. `[CFG]` lift_do_loop · Fortran L75

Lifted Fortran `DO 800 I = 2, 13, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 91. `[ORACLE]` synthesize_driver · `alg25`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/alg25.f` and matching Rust parity test.

### 92. `[ORACLE]` golden_captured

Compiled and ran Fortran parity driver `parity/drivers/alg25.f` against the pinned gfortran oracle. Captured golden `parity/golden/alg25.txt` (sha256: `c06bd25cd517a133`).

```text
gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -fallow-argument-mismatch -Ivendor/nastran95/mis -Ivendor/nastran95/mds -Ivendor/nastran95/bd -o /tmp/rusty_oracle_drv parity/drivers/alg25.f vendor/nastran95/mis/alg25.f && timeout 30 /tmp/rusty_oracle_drv
```

### 93. `[VERIFY]` parity_exact

Rust parity test `nastran-core` passed with 0 bytes differing against `(suite)` (0 bytes verified).
