# Rusty Feature Trace: `wave-034`

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T20:32:15Z`
- **Steps**: 77

## Reasoning Log

### 1. `[GIT]` branch_created

Created feature branch `etch/feature-wave-034` from `main`.

### 2. `[MEMORY]` unify_common_struct · `Context::bandb`

Allocated unified `Context.bandb` (`WordBuf::new(16)`) for `COMMON /BANDB/` across 16 units.

### 3. `[MEMORY]` unify_common_struct · `Context::bandd`

Allocated unified `Context.bandd` (`WordBuf::new(16)`) for `COMMON /BANDD/` across 10 units.

### 4. `[MEMORY]` unify_common_struct · `Context::bandg`

Allocated unified `Context.bandg` (`WordBuf::new(16)`) for `COMMON /BANDG/` across 8 units.

### 5. `[MEMORY]` unify_common_struct · `Context::bands`

Allocated unified `Context.bands` (`WordBuf::new(16)`) for `COMMON /BANDS/` across 26 units.

### 6. `[MEMORY]` unify_common_struct · `Context::blank`

Allocated unified `Context.blank` (`WordBuf::new(116)`) for `COMMON /BLANK/` across 440 units.

### 7. `[MEMORY]` unify_common_struct · `Context::blk1`

Allocated unified `Context.blk1` (`WordBuf::new(16)`) for `COMMON /BLK1/` across 13 units.

### 8. `[MEMORY]` unify_common_struct · `Context::condad`

Allocated unified `Context.condad` (`WordBuf::new(16)`) for `COMMON /CONDAD/` across 29 units.

### 9. `[MEMORY]` unify_common_struct · `Context::condas`

Allocated unified `Context.condas` (`WordBuf::new(16)`) for `COMMON /CONDAS/` across 153 units.

### 10. `[MEMORY]` unify_common_struct · `Context::dbm`

Allocated unified `Context.dbm` (`WordBuf::new(23)`) for `COMMON /DBM/` across 86 units.

### 11. `[MEMORY]` unify_common_struct · `Context::dsbuff`

Allocated unified `Context.dsbuff` (`WordBuf::new(2048)`) for `COMMON /DSBUFF/` across 1 units.

### 12. `[MEMORY]` unify_common_struct · `Context::dsdevc`

Allocated unified `Context.dsdevc` (`WordBuf::new(16)`) for `COMMON /DSDEVC/` across 85 units.

### 13. `[MEMORY]` unify_common_struct · `Context::dsio`

Allocated unified `Context.dsio` (`WordBuf::new(52)`) for `COMMON /DSIO/` across 85 units.

### 14. `[MEMORY]` unify_common_struct · `Context::dsname`

Allocated unified `Context.dsname` (`WordBuf::new(1780)`) for `COMMON /DSNAME/` across 95 units.

### 15. `[MEMORY]` unify_common_struct · `Context::dsunit`

Allocated unified `Context.dsunit` (`WordBuf::new(220)`) for `COMMON /DSUNIT/` across 5 units.

### 16. `[MEMORY]` unify_common_struct · `Context::fcb`

Allocated unified `Context.fcb` (`WordBuf::new(17)`) for `COMMON /FCB/` across 85 units.

### 17. `[MEMORY]` unify_common_struct · `Context::gas`

Allocated unified `Context.gas` (`WordBuf::new(16)`) for `COMMON /GAS/` across 9 units.

### 18. `[MEMORY]` unify_common_struct · `Context::ginox`

Allocated unified `Context.ginox` (`WordBuf::new(636)`) for `COMMON /GINOX/` across 17 units.

### 19. `[MEMORY]` unify_common_struct · `Context::gpta1`

Allocated unified `Context.gpta1` (`WordBuf::new(2153)`) for `COMMON /GPTA1/` across 55 units.

### 20. `[MEMORY]` unify_common_struct · `Context::logout`

Allocated unified `Context.logout` (`WordBuf::new(16)`) for `COMMON /LOGOUT/` across 15 units.

### 21. `[MEMORY]` unify_common_struct · `Context::machin`

Allocated unified `Context.machin` (`WordBuf::new(16)`) for `COMMON /MACHIN/` across 129 units.

### 22. `[MEMORY]` unify_common_struct · `Context::mboxc`

Allocated unified `Context.mboxc` (`WordBuf::new(30)`) for `COMMON /MBOXC/` across 10 units.

### 23. `[MEMORY]` unify_common_struct · `Context::ntime`

Allocated unified `Context.ntime` (`WordBuf::new(24)`) for `COMMON /NTIME/` across 16 units.

### 24. `[MEMORY]` unify_common_struct · `Context::packx`

Allocated unified `Context.packx` (`WordBuf::new(16)`) for `COMMON /PACKX/` across 218 units.

### 25. `[MEMORY]` unify_common_struct · `Context::sdcomx`

Allocated unified `Context.sdcomx` (`WordBuf::new(66)`) for `COMMON /SDCOMX/` across 6 units.

### 26. `[MEMORY]` unify_common_struct · `Context::sem`

Allocated unified `Context.sem` (`WordBuf::new(33)`) for `COMMON /SEM/` across 10 units.

### 27. `[MEMORY]` unify_common_struct · `Context::sfact`

Allocated unified `Context.sfact` (`WordBuf::new(38)`) for `COMMON /SFACT/` across 32 units.

### 28. `[MEMORY]` unify_common_struct · `Context::smcomx`

Allocated unified `Context.smcomx` (`WordBuf::new(81)`) for `COMMON /SMCOMX/` across 14 units.

### 29. `[MEMORY]` unify_common_struct · `Context::smcomy`

Allocated unified `Context.smcomy` (`WordBuf::new(16)`) for `COMMON /SMCOMY/` across 14 units.

### 30. `[MEMORY]` unify_common_struct · `Context::sturmx`

Allocated unified `Context.sturmx` (`WordBuf::new(16)`) for `COMMON /STURMX/` across 20 units.

### 31. `[MEMORY]` unify_common_struct · `Context::system`

Allocated unified `Context.system` (`WordBuf::new(178)`) for `COMMON /SYSTEM/` across 979 units.

### 32. `[MEMORY]` unify_common_struct · `Context::ud300c`

Allocated unified `Context.ud300c` (`WordBuf::new(8429)`) for `COMMON /UD300C/` across 10 units.

### 33. `[MEMORY]` unify_common_struct · `Context::ud3prt`

Allocated unified `Context.ud3prt` (`WordBuf::new(16)`) for `COMMON /UD3PRT/` across 9 units.

### 34. `[MEMORY]` unify_common_struct · `Context::unpakx`

Allocated unified `Context.unpakx` (`WordBuf::new(16)`) for `COMMON /UNPAKX/` across 209 units.

### 35. `[MEMORY]` unify_common_struct · `Context::upage`

Allocated unified `Context.upage` (`WordBuf::new(16)`) for `COMMON /UPAGE/` across 2 units.

### 36. `[MEMORY]` unify_common_struct · `Context::xfiat`

Allocated unified `Context.xfiat` (`WordBuf::new(1103)`) for `COMMON /XFIAT/` across 34 units.

### 37. `[MEMORY]` unify_common_struct · `Context::xfist`

Allocated unified `Context.xfist` (`WordBuf::new(114)`) for `COMMON /XFIST/` across 35 units.

### 38. `[MEMORY]` unify_common_struct · `Context::xlink`

Allocated unified `Context.xlink` (`WordBuf::new(222)`) for `COMMON /XLINK/` across 6 units.

### 39. `[MEMORY]` unify_common_struct · `Context::xmssg`

Allocated unified `Context.xmssg` (`WordBuf::new(43)`) for `COMMON /XMSSG/` across 478 units.

### 40. `[MEMORY]` unify_common_struct · `Context::xxfiat`

Allocated unified `Context.xxfiat` (`WordBuf::new(24)`) for `COMMON /XXFIAT/` across 8 units.

### 41. `[MEMORY]` unify_common_struct · `Context::zblpkx`

Allocated unified `Context.zblpkx` (`WordBuf::new(16)`) for `COMMON /ZBLPKX/` across 71 units.

### 42. `[MEMORY]` unify_common_struct · `Context::zntpkx`

Allocated unified `Context.zntpkx` (`WordBuf::new(16)`) for `COMMON /ZNTPKX/` across 72 units.

### 43. `[MEMORY]` unify_common_struct · `Context::zzzzzz`

Allocated unified `Context.zzzzzz` (`WordBuf::new(14000000)`) for `COMMON /ZZZZZZ/` across 766 units.

### 44. `[MEMORY]` block_data_init · `Context::new`

Lowered `BLOCK DATA GPTABD` (1937 initialized words) into `Context::new()`.

### 45. `[MEMORY]` block_data_init · `Context::new`

Lowered `BLOCK DATA SEMDBD` (2445 initialized words) into `Context::new()`.

### 46. `[ANALYZE]` select_unit · `scat`

Inspecting `vendor/nastran95/mis/scat.f`. `SCAT` is a leaf routine with zero external calls, so it can be ported and verified in complete isolation. It accesses COMMON blocks `/BANDB/`, `/BANDS/`, `/SYSTEM/`.

### 47. `[MEMORY]` common_binding

Bound `COMMON /BANDB/` (DUM3B, NGRID; 9 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 48. `[MEMORY]` common_binding

Bound `COMMON /BANDS/` (NN, DUM3, MAXGRD, MAXDEG, KMOD; 11 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 49. `[MEMORY]` common_binding

Bound `COMMON /SYSTEM/` (ISYS, NOUT; 178 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 50. `[CFG]` strategy_state_machine

Control flow (5 GO TOs, 5 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 51. `[CFG]` lift_do_loop · Fortran L18

Lifted Fortran `DO 50 I = 1, NCON, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 52. `[ORACLE]` synthesize_driver · `scat`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/scat.f` and matching Rust parity test.

### 53. `[ORACLE]` golden_captured

Compiled and ran Fortran parity driver `parity/drivers/scat.f` against the pinned gfortran oracle. Captured golden `parity/golden/scat.txt` (sha256: `957ef94dbbd4d613`).

```text
gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -fallow-argument-mismatch -Ivendor/nastran95/mis -Ivendor/nastran95/mds -Ivendor/nastran95/bd -o /tmp/rusty_oracle_drv parity/drivers/scat.f vendor/nastran95/mis/scat.f && timeout 30 /tmp/rusty_oracle_drv
```

### 54. `[ANALYZE]` select_unit · `dist`

Inspecting `vendor/nastran95/mis/dist.f`. Selecting `DIST` next because it has no unresolved callees — clean leaf boundary. It accesses COMMON blocks `/BANDS/`, `/SYSTEM/`.

### 55. `[MEMORY]` common_binding

Bound `COMMON /SYSTEM/` (ISYS, NOUT; 178 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 56. `[MEMORY]` common_binding

Bound `COMMON /BANDS/` (NN, MM; 11 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 57. `[CFG]` strategy_state_machine

Control flow (2 GO TOs, 2 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 58. `[CFG]` lift_do_loop · Fortran L16

Lifted Fortran `DO 10 I = 1, MM1, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 59. `[CFG]` lift_do_loop · Fortran L18

Lifted Fortran `DO 20 I = 1, NN, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 60. `[CFG]` lift_do_loop · Fortran L26

Lifted Fortran `DO 30 I = 1, MM1, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 61. `[CFG]` lift_do_loop · Fortran L35

Lifted Fortran `DO 40 I = 2, MM1, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 62. `[CFG]` lift_do_loop · Fortran L38

Lifted Fortran `DO 50 I = 1, MM1, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 63. `[ORACLE]` synthesize_driver · `dist`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/dist.f` and matching Rust parity test.

### 64. `[ORACLE]` golden_captured

Compiled and ran Fortran parity driver `parity/drivers/dist.f` against the pinned gfortran oracle. Captured golden `parity/golden/dist.txt` (sha256: `ed043700470a9195`).

```text
gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -fallow-argument-mismatch -Ivendor/nastran95/mis -Ivendor/nastran95/mds -Ivendor/nastran95/bd -o /tmp/rusty_oracle_drv parity/drivers/dist.f vendor/nastran95/mis/dist.f && timeout 30 /tmp/rusty_oracle_drv
```

### 65. `[ANALYZE]` select_unit · `stack`

Inspecting `vendor/nastran95/mis/stack.f`. Selecting `STACK` next because it has no unresolved callees — clean leaf boundary. It accesses COMMON blocks `/BANDD/`, `/BANDS/`.

### 66. `[MEMORY]` common_binding

Bound `COMMON /BANDS/` (NN; 11 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 67. `[MEMORY]` common_binding

Bound `COMMON /BANDD/` (DUM, KT; 9 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 68. `[CFG]` strategy_state_machine

Control flow (6 GO TOs, 5 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 69. `[CFG]` lift_do_loop · Fortran L17

Lifted Fortran `DO 10 I = 1, NN, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 70. `[CFG]` lift_do_loop · Fortran L28

Lifted Fortran `DO 30 I = 1, KT1, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 71. `[CFG]` lift_do_loop · Fortran L31

Lifted Fortran `DO 20 J = 1, K, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 72. `[CFG]` lift_do_loop · Fortran L45

Lifted Fortran `DO 70 L = 1, KT, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 73. `[CFG]` lift_do_loop · Fortran L49

Lifted Fortran `DO 50 J = I, NN1, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 74. `[CFG]` lift_do_loop · Fortran L56

Lifted Fortran `DO 90 I = 1, NN, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 75. `[ORACLE]` synthesize_driver · `stack`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/stack.f` and matching Rust parity test.

### 76. `[ORACLE]` golden_captured

Compiled and ran Fortran parity driver `parity/drivers/stack.f` against the pinned gfortran oracle. Captured golden `parity/golden/stack.txt` (sha256: `6472df4ad6ce31d0`).

```text
gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -fallow-argument-mismatch -Ivendor/nastran95/mis -Ivendor/nastran95/mds -Ivendor/nastran95/bd -o /tmp/rusty_oracle_drv parity/drivers/stack.f vendor/nastran95/mis/stack.f && timeout 30 /tmp/rusty_oracle_drv
```

### 77. `[VERIFY]` parity_exact

Rust parity test `nastran-core` passed with 0 bytes differing against `(suite)` (0 bytes verified).
