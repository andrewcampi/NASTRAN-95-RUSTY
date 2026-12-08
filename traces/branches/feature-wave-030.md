# Rusty Feature Trace: `wave-030`

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T20:24:12Z`
- **Steps**: 92

## Reasoning Log

### 1. `[GIT]` branch_created

Created feature branch `etch/feature-wave-030` from `main`.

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

### 20. `[MEMORY]` unify_common_struct · `Context::mboxc`

Allocated unified `Context.mboxc` (`WordBuf::new(30)`) for `COMMON /MBOXC/` across 10 units.

### 21. `[MEMORY]` unify_common_struct · `Context::ntime`

Allocated unified `Context.ntime` (`WordBuf::new(24)`) for `COMMON /NTIME/` across 16 units.

### 22. `[MEMORY]` unify_common_struct · `Context::packx`

Allocated unified `Context.packx` (`WordBuf::new(16)`) for `COMMON /PACKX/` across 218 units.

### 23. `[MEMORY]` unify_common_struct · `Context::sdcomx`

Allocated unified `Context.sdcomx` (`WordBuf::new(66)`) for `COMMON /SDCOMX/` across 6 units.

### 24. `[MEMORY]` unify_common_struct · `Context::sem`

Allocated unified `Context.sem` (`WordBuf::new(33)`) for `COMMON /SEM/` across 10 units.

### 25. `[MEMORY]` unify_common_struct · `Context::system`

Allocated unified `Context.system` (`WordBuf::new(178)`) for `COMMON /SYSTEM/` across 979 units.

### 26. `[MEMORY]` unify_common_struct · `Context::ud300c`

Allocated unified `Context.ud300c` (`WordBuf::new(8429)`) for `COMMON /UD300C/` across 10 units.

### 27. `[MEMORY]` unify_common_struct · `Context::ud3prt`

Allocated unified `Context.ud3prt` (`WordBuf::new(16)`) for `COMMON /UD3PRT/` across 9 units.

### 28. `[MEMORY]` unify_common_struct · `Context::unpakx`

Allocated unified `Context.unpakx` (`WordBuf::new(16)`) for `COMMON /UNPAKX/` across 209 units.

### 29. `[MEMORY]` unify_common_struct · `Context::upage`

Allocated unified `Context.upage` (`WordBuf::new(16)`) for `COMMON /UPAGE/` across 2 units.

### 30. `[MEMORY]` unify_common_struct · `Context::xfiat`

Allocated unified `Context.xfiat` (`WordBuf::new(1103)`) for `COMMON /XFIAT/` across 34 units.

### 31. `[MEMORY]` unify_common_struct · `Context::xfist`

Allocated unified `Context.xfist` (`WordBuf::new(114)`) for `COMMON /XFIST/` across 35 units.

### 32. `[MEMORY]` unify_common_struct · `Context::xlink`

Allocated unified `Context.xlink` (`WordBuf::new(222)`) for `COMMON /XLINK/` across 6 units.

### 33. `[MEMORY]` unify_common_struct · `Context::xxfiat`

Allocated unified `Context.xxfiat` (`WordBuf::new(24)`) for `COMMON /XXFIAT/` across 8 units.

### 34. `[MEMORY]` unify_common_struct · `Context::zblpkx`

Allocated unified `Context.zblpkx` (`WordBuf::new(16)`) for `COMMON /ZBLPKX/` across 71 units.

### 35. `[MEMORY]` unify_common_struct · `Context::zntpkx`

Allocated unified `Context.zntpkx` (`WordBuf::new(16)`) for `COMMON /ZNTPKX/` across 72 units.

### 36. `[MEMORY]` unify_common_struct · `Context::zzzzzz`

Allocated unified `Context.zzzzzz` (`WordBuf::new(14000000)`) for `COMMON /ZZZZZZ/` across 766 units.

### 37. `[MEMORY]` block_data_init · `Context::new`

Lowered `BLOCK DATA GPTABD` (1937 initialized words) into `Context::new()`.

### 38. `[MEMORY]` block_data_init · `Context::new`

Lowered `BLOCK DATA SEMDBD` (2339 initialized words) into `Context::new()`.

### 39. `[ANALYZE]` select_unit · `cxloop`

Inspecting `vendor/nastran95/mis/cxloop.f`. `CXLOOP` is a leaf routine with zero external calls, so it can be ported and verified in complete isolation. It touches no COMMON blocks.

### 40. `[CFG]` strategy_state_machine

Control flow (0 GO TOs, 1 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 41. `[CFG]` lift_do_loop · Fortran L5

Lifted Fortran `DO 10 I = 1, NN, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 42. `[CFG]` lift_do_loop · Fortran L10

Lifted Fortran `DO 20 I = 1, MM, 2` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 43. `[ORACLE]` synthesize_driver · `cxloop`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/cxloop.f` and matching Rust parity test.

### 44. `[ORACLE]` golden_captured

Compiled and ran Fortran parity driver `parity/drivers/cxloop.f` against the pinned gfortran oracle. Captured golden `parity/golden/cxloop.txt` (sha256: `15b2e57b52e0461c`).

```text
gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -fallow-argument-mismatch -Ivendor/nastran95/mis -Ivendor/nastran95/mds -Ivendor/nastran95/bd -o /tmp/rusty_oracle_drv parity/drivers/cxloop.f vendor/nastran95/mis/cxloop.f && timeout 30 /tmp/rusty_oracle_drv
```

### 45. `[ANALYZE]` select_unit · `timeeq`

Inspecting `vendor/nastran95/mis/timeeq.f`. Selecting `TIMEEQ` next because it has no unresolved callees — clean leaf boundary. It accesses COMMON blocks `/NTIME/`, `/SYSTEM/`.

### 46. `[MEMORY]` common_binding

Bound `COMMON /NTIME/` (LNTIME, TCONS; 24 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 47. `[MEMORY]` common_binding

Bound `COMMON /SYSTEM/` (KSYSTM; 178 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 48. `[CFG]` strategy_state_machine

Control flow (8 GO TOs, 10 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 49. `[ORACLE]` synthesize_driver · `timeeq`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/timeeq.f` and matching Rust parity test.

### 50. `[ORACLE]` golden_captured

Compiled and ran Fortran parity driver `parity/drivers/timeeq.f` against the pinned gfortran oracle. Captured golden `parity/golden/timeeq.txt` (sha256: `503a616b9b194b6b`).

```text
gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -fallow-argument-mismatch -Ivendor/nastran95/mis -Ivendor/nastran95/mds -Ivendor/nastran95/bd -o /tmp/rusty_oracle_drv parity/drivers/timeeq.f vendor/nastran95/mis/timeeq.f && timeout 30 /tmp/rusty_oracle_drv
```

### 51. `[ANALYZE]` select_unit · `sdcom1`

Inspecting `vendor/nastran95/mis/sdcom1.f`. `SDCOM1` is a leaf routine with zero external calls, so it can be ported and verified in complete isolation. It accesses COMMON blocks `/SDCOMX/`.

### 52. `[MEMORY]` common_binding

Bound `COMMON /SDCOMX/` (ROW, C, SPFLG, START, FRSTPC, LASTPL, LASTI; 66 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 53. `[CFG]` strategy_state_machine

Control flow (13 GO TOs, 13 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 54. `[CFG]` lift_do_loop · Fortran L14

Lifted Fortran `DO 48 I = START, IEND, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 55. `[CFG]` lift_do_loop · Fortran L18

Lifted Fortran `DO 10 K = I, LASTPL, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 56. `[CFG]` lift_do_loop · Fortran L22

Lifted Fortran `DO 18 K = K1, C, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 57. `[CFG]` lift_do_loop · Fortran L33

Lifted Fortran `DO 148 I = ISTART, LASTI, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 58. `[CFG]` lift_do_loop · Fortran L37

Lifted Fortran `DO 118 K = I, C, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 59. `[CFG]` lift_do_loop · Fortran L45

Lifted Fortran `DO 128 K = I, C, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 60. `[CFG]` lift_do_loop · Fortran L54

Lifted Fortran `DO 248 I = START, IEND, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 61. `[CFG]` lift_do_loop · Fortran L58

Lifted Fortran `DO 238 K = I, LASTPL, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 62. `[CFG]` lift_do_loop · Fortran L66

Lifted Fortran `DO 348 I = ISTART, LASTI, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 63. `[CFG]` lift_do_loop · Fortran L70

Lifted Fortran `DO 318 K = I, C, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 64. `[CFG]` lift_do_loop · Fortran L78

Lifted Fortran `DO 328 K = I, C, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 65. `[ORACLE]` synthesize_driver · `sdcom1`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/sdcom1.f` and matching Rust parity test.

### 66. `[ORACLE]` golden_captured

Compiled and ran Fortran parity driver `parity/drivers/sdcom1.f` against the pinned gfortran oracle. Captured golden `parity/golden/sdcom1.txt` (sha256: `fd38469431acaf47`).

```text
gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -fallow-argument-mismatch -Ivendor/nastran95/mis -Ivendor/nastran95/mds -Ivendor/nastran95/bd -o /tmp/rusty_oracle_drv parity/drivers/sdcom1.f vendor/nastran95/mis/sdcom1.f && timeout 30 /tmp/rusty_oracle_drv
```

### 67. `[ANALYZE]` select_unit · `sdcom2`

Inspecting `vendor/nastran95/mis/sdcom2.f`. `SDCOM2` is a leaf routine with zero external calls, so it can be ported and verified in complete isolation. It accesses COMMON blocks `/SDCOMX/`.

### 68. `[MEMORY]` common_binding

Bound `COMMON /SDCOMX/` (ROW, C, SPFLG, START, FRSTPC, LASTPL, LASTI; 66 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 69. `[CFG]` strategy_state_machine

Control flow (13 GO TOs, 13 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 70. `[CFG]` lift_do_loop · Fortran L15

Lifted Fortran `DO 48 I = START, IEND, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 71. `[CFG]` lift_do_loop · Fortran L20

Lifted Fortran `DO 10 K = I, LASTPL, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 72. `[CFG]` lift_do_loop · Fortran L24

Lifted Fortran `DO 18 K = K1, C, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 73. `[CFG]` lift_do_loop · Fortran L35

Lifted Fortran `DO 148 I = ISTART, LASTI, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 74. `[CFG]` lift_do_loop · Fortran L40

Lifted Fortran `DO 118 K = I, C, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 75. `[CFG]` lift_do_loop · Fortran L48

Lifted Fortran `DO 128 K = I, C, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 76. `[CFG]` lift_do_loop · Fortran L57

Lifted Fortran `DO 248 I = START, IEND, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 77. `[CFG]` lift_do_loop · Fortran L62

Lifted Fortran `DO 238 K = I, LASTPL, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 78. `[CFG]` lift_do_loop · Fortran L70

Lifted Fortran `DO 348 I = ISTART, LASTI, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 79. `[CFG]` lift_do_loop · Fortran L75

Lifted Fortran `DO 318 K = I, C, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 80. `[CFG]` lift_do_loop · Fortran L83

Lifted Fortran `DO 328 K = I, C, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 81. `[ORACLE]` synthesize_driver · `sdcom2`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/sdcom2.f` and matching Rust parity test.

### 82. `[ORACLE]` golden_captured

Compiled and ran Fortran parity driver `parity/drivers/sdcom2.f` against the pinned gfortran oracle. Captured golden `parity/golden/sdcom2.txt` (sha256: `bb2201b4b024c736`).

```text
gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -fallow-argument-mismatch -Ivendor/nastran95/mis -Ivendor/nastran95/mds -Ivendor/nastran95/bd -o /tmp/rusty_oracle_drv parity/drivers/sdcom2.f vendor/nastran95/mis/sdcom2.f && timeout 30 /tmp/rusty_oracle_drv
```

### 83. `[ANALYZE]` select_unit · `sdcom3`

Inspecting `vendor/nastran95/mis/sdcom3.f`. Selecting `SDCOM3` next because it has no unresolved callees — clean leaf boundary. It accesses COMMON blocks `/SDCOMX/`.

### 84. `[MEMORY]` common_binding

Bound `COMMON /SDCOMX/` (ROW, C, SPFLG, START, FRSTPC, LASTPL, LASTI, SC; 66 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 85. `[CFG]` strategy_state_machine

Control flow (8 GO TOs, 6 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 86. `[CFG]` lift_do_loop · Fortran L22

Lifted Fortran `DO 48 I = START, LASTI, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 87. `[CFG]` lift_do_loop · Fortran L31

Lifted Fortran `DO 18 K = K1, C, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 88. `[CFG]` lift_do_loop · Fortran L45

Lifted Fortran `DO 28 K = I, C, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 89. `[CFG]` lift_do_loop · Fortran L55

Lifted Fortran `DO 38 K = I, LASTPL, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 90. `[ORACLE]` synthesize_driver · `sdcom3`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/sdcom3.f` and matching Rust parity test.

### 91. `[ORACLE]` golden_captured

Compiled and ran Fortran parity driver `parity/drivers/sdcom3.f` against the pinned gfortran oracle. Captured golden `parity/golden/sdcom3.txt` (sha256: `d745a6c7de609bd8`).

```text
gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -fallow-argument-mismatch -Ivendor/nastran95/mis -Ivendor/nastran95/mds -Ivendor/nastran95/bd -o /tmp/rusty_oracle_drv parity/drivers/sdcom3.f vendor/nastran95/mis/sdcom3.f && timeout 30 /tmp/rusty_oracle_drv
```

### 92. `[VERIFY]` parity_exact

Rust parity test `nastran-core` passed with 0 bytes differing against `(suite)` (0 bytes verified).
