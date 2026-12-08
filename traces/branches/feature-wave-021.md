# Rusty Feature Trace: `wave-021`

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T19:42:45Z`
- **Steps**: 72

## Reasoning Log

### 1. `[GIT]` branch_created

Created feature branch `etch/feature-wave-021` from `main`.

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

### 36. `[ANALYZE]` select_unit · `invers`

Inspecting `vendor/nastran95/mis/invers.f`. Selecting `INVERS` next because it has no unresolved callees — clean leaf boundary. It accesses COMMON blocks `/MACHIN/`.

### 37. `[MEMORY]` common_binding

Bound `COMMON /MACHIN/` (MACH; 6 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 38. `[MEMORY]` equivalence_lowered

Lowered 3 local `EQUIVALENCE` group(s) (7 aliased symbols) to zero-`unsafe` `WordBuf` storage.

### 39. `[CFG]` strategy_state_machine

Control flow (13 GO TOs, 10 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 40. `[CFG]` lift_do_loop · Fortran L28

Lifted Fortran `DO 10 J = 1, N, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 41. `[CFG]` lift_do_loop · Fortran L30

Lifted Fortran `DO 130 I = 1, N, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 42. `[CFG]` lift_do_loop · Fortran L35

Lifted Fortran `DO 40 J = 1, N, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 43. `[CFG]` lift_do_loop · Fortran L37

Lifted Fortran `DO 30 K = 1, N, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 44. `[CFG]` lift_arith_if · Fortran L38

Line 38 `IF (INDEX(K,3) - 1) 20,30,190`: 3-way branch to L20/L30/L190

### 45. `[CFG]` lift_do_loop · Fortran L53

Lifted Fortran `DO 50 L = 1, N, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 46. `[CFG]` lift_do_loop · Fortran L58

Lifted Fortran `DO 60 L = 1, M, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 47. `[CFG]` lift_do_loop · Fortran L69

Lifted Fortran `DO 80 L = 1, N, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 48. `[CFG]` lift_do_loop · Fortran L72

Lifted Fortran `DO 90 L = 1, M, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 49. `[CFG]` lift_do_loop · Fortran L77

Lifted Fortran `DO 130 L1 = 1, N, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 50. `[CFG]` lift_do_loop · Fortran L82

Lifted Fortran `DO 110 L = 1, N, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 51. `[CFG]` lift_do_loop · Fortran L85

Lifted Fortran `DO 120 L = 1, M, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 52. `[CFG]` lift_do_loop · Fortran L91

Lifted Fortran `DO 150 I = 1, N, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 53. `[CFG]` lift_do_loop · Fortran L96

Lifted Fortran `DO 140 K = 1, N, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 54. `[CFG]` lift_do_loop · Fortran L102

Lifted Fortran `DO 170 K = 1, N, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 55. `[ORACLE]` synthesize_driver · `invers`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/invers.f` and matching Rust parity test.

### 56. `[ORACLE]` golden_captured

Compiled and ran Fortran parity driver `parity/drivers/invers.f` against the pinned gfortran oracle. Captured golden `parity/golden/invers.txt` (sha256: `1b2142234faa653f`).

```text
gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -fallow-argument-mismatch -Ivendor/nastran95/mis -Ivendor/nastran95/mds -Ivendor/nastran95/bd -o /tmp/rusty_oracle_drv parity/drivers/invers.f vendor/nastran95/mis/invers.f && timeout 30 /tmp/rusty_oracle_drv
```

### 57. `[ANALYZE]` select_unit · `akappa`

Inspecting `vendor/nastran95/mis/akappa.f`. `AKAPPA` is a leaf routine with zero external calls, so it can be ported and verified in complete isolation. It accesses COMMON blocks `/BLK1/`.

### 58. `[MEMORY]` common_binding

Bound `COMMON /BLK1/` (SCRK, SPS, SNS, DSTR, AI, PI, DEL, SIGMA, BETA, RES; 11 words). Layout is consistent across the corpus, so it maps directly to typed slice/struct parameters.

### 59. `[CFG]` strategy_state_machine

Control flow (1 GO TOs, 1 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 60. `[ORACLE]` synthesize_driver · `akappa`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/akappa.f` and matching Rust parity test.

### 61. `[ORACLE]` golden_captured

Compiled and ran Fortran parity driver `parity/drivers/akappa.f` against the pinned gfortran oracle. Captured golden `parity/golden/akappa.txt` (sha256: `ee1d936ac1443cb1`).

```text
gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -fallow-argument-mismatch -Ivendor/nastran95/mis -Ivendor/nastran95/mds -Ivendor/nastran95/bd -o /tmp/rusty_oracle_drv parity/drivers/akappa.f vendor/nastran95/mis/akappa.f && timeout 30 /tmp/rusty_oracle_drv
```

### 62. `[ANALYZE]` select_unit · `akp2`

Inspecting `vendor/nastran95/mis/akp2.f`. Selecting `AKP2` next because it has no unresolved callees — clean leaf boundary. It accesses COMMON blocks `/BLK1/`.

### 63. `[MEMORY]` common_binding

Bound `COMMON /BLK1/` (SCRK, SPS, SNS, DSTR, AI, PI, DEL, SIGMA, BETA, RES; 11 words). Layout is consistent across the corpus, so it maps directly to typed slice/struct parameters.

### 64. `[CFG]` strategy_structured

Control flow (0 GO TOs, 0 labels) is cleanly reducible. Lifted directly to structured Rust `if`/`while`/`loop` with zero state-machine boilerplate.

### 65. `[ORACLE]` synthesize_driver · `akp2`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/akp2.f` and matching Rust parity test.

### 66. `[ORACLE]` golden_captured

Compiled and ran Fortran parity driver `parity/drivers/akp2.f` against the pinned gfortran oracle. Captured golden `parity/golden/akp2.txt` (sha256: `06947b6edce97c71`).

```text
gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -fallow-argument-mismatch -Ivendor/nastran95/mis -Ivendor/nastran95/mds -Ivendor/nastran95/bd -o /tmp/rusty_oracle_drv parity/drivers/akp2.f vendor/nastran95/mis/akp2.f && timeout 30 /tmp/rusty_oracle_drv
```

### 67. `[ANALYZE]` select_unit · `alamda`

Inspecting `vendor/nastran95/mis/alamda.f`. Selecting `ALAMDA` next because it has no unresolved callees — clean leaf boundary. It accesses COMMON blocks `/BLK1/`.

### 68. `[MEMORY]` common_binding

Bound `COMMON /BLK1/` (SCRK, SPS, SNS, DSTR, AI, PI, DEL, SIGMA, BETA, RES; 11 words). Layout is consistent across the corpus, so it maps directly to typed slice/struct parameters.

### 69. `[CFG]` strategy_state_machine

Control flow (1 GO TOs, 1 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 70. `[ORACLE]` synthesize_driver · `alamda`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/alamda.f` and matching Rust parity test.

### 71. `[ORACLE]` golden_captured

Compiled and ran Fortran parity driver `parity/drivers/alamda.f` against the pinned gfortran oracle. Captured golden `parity/golden/alamda.txt` (sha256: `7c0a7a587f346890`).

```text
gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -fallow-argument-mismatch -Ivendor/nastran95/mis -Ivendor/nastran95/mds -Ivendor/nastran95/bd -o /tmp/rusty_oracle_drv parity/drivers/alamda.f vendor/nastran95/mis/alamda.f && timeout 30 /tmp/rusty_oracle_drv
```

### 72. `[VERIFY]` parity_exact

Rust parity test `nastran-core` passed with 0 bytes differing against `(suite)` (0 bytes verified).
