# Rusty Feature Trace: `wave-038`

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T21:26:07Z`
- **Steps**: 77

## Reasoning Log

### 1. `[GIT]` branch_created

Created feature branch `etch/feature-wave-038` from `main`.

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

### 32. `[MEMORY]` unify_common_struct · `Context::two`

Allocated unified `Context.two` (`WordBuf::new(33)`) for `COMMON /TWO/` across 80 units.

### 33. `[MEMORY]` unify_common_struct · `Context::ud300c`

Allocated unified `Context.ud300c` (`WordBuf::new(8429)`) for `COMMON /UD300C/` across 10 units.

### 34. `[MEMORY]` unify_common_struct · `Context::ud3prt`

Allocated unified `Context.ud3prt` (`WordBuf::new(16)`) for `COMMON /UD3PRT/` across 9 units.

### 35. `[MEMORY]` unify_common_struct · `Context::unpakx`

Allocated unified `Context.unpakx` (`WordBuf::new(16)`) for `COMMON /UNPAKX/` across 209 units.

### 36. `[MEMORY]` unify_common_struct · `Context::upage`

Allocated unified `Context.upage` (`WordBuf::new(16)`) for `COMMON /UPAGE/` across 2 units.

### 37. `[MEMORY]` unify_common_struct · `Context::xfiat`

Allocated unified `Context.xfiat` (`WordBuf::new(1103)`) for `COMMON /XFIAT/` across 34 units.

### 38. `[MEMORY]` unify_common_struct · `Context::xfist`

Allocated unified `Context.xfist` (`WordBuf::new(114)`) for `COMMON /XFIST/` across 35 units.

### 39. `[MEMORY]` unify_common_struct · `Context::xlink`

Allocated unified `Context.xlink` (`WordBuf::new(222)`) for `COMMON /XLINK/` across 6 units.

### 40. `[MEMORY]` unify_common_struct · `Context::xmssg`

Allocated unified `Context.xmssg` (`WordBuf::new(43)`) for `COMMON /XMSSG/` across 478 units.

### 41. `[MEMORY]` unify_common_struct · `Context::xxfiat`

Allocated unified `Context.xxfiat` (`WordBuf::new(24)`) for `COMMON /XXFIAT/` across 8 units.

### 42. `[MEMORY]` unify_common_struct · `Context::zblpkx`

Allocated unified `Context.zblpkx` (`WordBuf::new(16)`) for `COMMON /ZBLPKX/` across 71 units.

### 43. `[MEMORY]` unify_common_struct · `Context::zntpkx`

Allocated unified `Context.zntpkx` (`WordBuf::new(16)`) for `COMMON /ZNTPKX/` across 72 units.

### 44. `[MEMORY]` unify_common_struct · `Context::zzzzzz`

Allocated unified `Context.zzzzzz` (`WordBuf::new(14000000)`) for `COMMON /ZZZZZZ/` across 766 units.

### 45. `[MEMORY]` block_data_init · `Context::new`

Lowered `BLOCK DATA GPTABD` (1937 initialized words) into `Context::new()`.

### 46. `[MEMORY]` block_data_init · `Context::new`

Lowered `BLOCK DATA SEMDBD` (2478 initialized words) into `Context::new()`.

### 47. `[ANALYZE]` select_unit · `mpyl`

Inspecting `vendor/nastran95/mis/mpyl.f`. Selecting `MPYL` next because it has no unresolved callees — clean leaf boundary. It touches no COMMON blocks.

### 48. `[CFG]` strategy_state_machine

Control flow (1 GO TOs, 4 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 49. `[CFG]` lift_do_loop · Fortran L12

Lifted Fortran `DO 10 N = 1, NCOLB, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 50. `[CFG]` lift_do_loop · Fortran L13

Lifted Fortran `DO 10 L = 1, NROWA, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 51. `[CFG]` lift_do_loop · Fortran L15

Lifted Fortran `DO 10 M = 1, NCOLA, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 52. `[CFG]` lift_do_loop · Fortran L47

Lifted Fortran `DO 20 N = 1, NCOLB, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 53. `[CFG]` lift_do_loop · Fortran L48

Lifted Fortran `DO 20 L = 1, NROWA, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 54. `[CFG]` lift_do_loop · Fortran L50

Lifted Fortran `DO 20 M = 1, NCOLA, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 55. `[ORACLE]` synthesize_driver · `mpyl`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/mpyl.f` and matching Rust parity test.

### 56. `[ORACLE]` golden_captured

Compiled and ran Fortran parity driver `parity/drivers/mpyl.f` against the pinned gfortran oracle. Captured golden `parity/golden/mpyl.txt` (sha256: `3faae7fa50752185`).

```text
gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -fallow-argument-mismatch -Ivendor/nastran95/mis -Ivendor/nastran95/mds -Ivendor/nastran95/bd -o /tmp/rusty_oracle_drv parity/drivers/mpyl.f vendor/nastran95/mis/mpyl.f && timeout 30 /tmp/rusty_oracle_drv
```

### 57. `[ANALYZE]` select_unit · `ifte2`

Inspecting `vendor/nastran95/mis/ifte2.f`. `IFTE2` is a leaf routine with zero external calls, so it can be ported and verified in complete isolation. It touches no COMMON blocks.

### 58. `[CFG]` strategy_state_machine

Control flow (4 GO TOs, 4 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 59. `[CFG]` lift_do_loop · Fortran L21

Lifted Fortran `DO 110 I = 1, 50, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 60. `[ORACLE]` synthesize_driver · `ifte2`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/ifte2.f` and matching Rust parity test.

### 61. `[ORACLE]` golden_captured

Compiled and ran Fortran parity driver `parity/drivers/ifte2.f` against the pinned gfortran oracle. Captured golden `parity/golden/ifte2.txt` (sha256: `d0017bce75bb900f`).

```text
gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -fallow-argument-mismatch -Ivendor/nastran95/mis -Ivendor/nastran95/mds -Ivendor/nastran95/bd -o /tmp/rusty_oracle_drv parity/drivers/ifte2.f vendor/nastran95/mis/ifte2.f && timeout 30 /tmp/rusty_oracle_drv
```

### 62. `[ANALYZE]` select_unit · `maskn`

Inspecting `vendor/nastran95/mis/maskn.f`. `MASKN` calls `ERRTRC`, all of which are already resolved in the port graph. It touches no COMMON blocks.

### 63. `[CFG]` strategy_structured

Control flow (0 GO TOs, 0 labels) is cleanly reducible. Lifted directly to structured Rust `if`/`while`/`loop` with zero state-machine boilerplate.

### 64. `[ORACLE]` synthesize_driver · `maskn`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/maskn.f` and matching Rust parity test.

### 65. `[ORACLE]` golden_captured

Compiled and ran Fortran parity driver `parity/drivers/maskn.f` against the pinned gfortran oracle. Captured golden `parity/golden/maskn.txt` (sha256: `d09dd66d1e01b852`).

```text
gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -fallow-argument-mismatch -Ivendor/nastran95/mis -Ivendor/nastran95/mds -Ivendor/nastran95/bd -o /tmp/rusty_oracle_drv parity/drivers/maskn.f vendor/nastran95/mis/maskn.f vendor/nastran95/mds/mapfns.f vendor/nastran95/mds/errtrc.f && timeout 30 /tmp/rusty_oracle_drv
```

### 66. `[ANALYZE]` select_unit · `bishel`

Inspecting `vendor/nastran95/mis/bishel.f`. `BISHEL` calls `BISLOC`, all of which are already resolved in the port graph. It touches no COMMON blocks.

### 67. `[CFG]` strategy_state_machine

Control flow (4 GO TOs, 6 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 68. `[CFG]` lift_arith_if · Fortran L24

Line 24 `IF (LIST(1) - ARRAY(M)) 10,20,60`: 3-way branch to L10/L20/L60

### 69. `[CFG]` lift_do_loop · Fortran L34

Lifted Fortran `DO 40 I = 1, J, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 70. `[CFG]` lift_do_loop · Fortran L46

Lifted Fortran `DO 80 I = 1, NTERM, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 71. `[ORACLE]` synthesize_driver · `bishel`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/bishel.f` and matching Rust parity test.

### 72. `[ORACLE]` golden_captured

Compiled and ran Fortran parity driver `parity/drivers/bishel.f` against the pinned gfortran oracle. Captured golden `parity/golden/bishel.txt` (sha256: `48c6b98d0c955530`).

```text
gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -fallow-argument-mismatch -Ivendor/nastran95/mis -Ivendor/nastran95/mds -Ivendor/nastran95/bd -o /tmp/rusty_oracle_drv parity/drivers/bishel.f vendor/nastran95/mis/bishel.f vendor/nastran95/mis/bisloc.f && timeout 30 /tmp/rusty_oracle_drv
```

### 73. `[ANALYZE]` select_unit · `dvmag`

Inspecting `vendor/nastran95/mis/dvmag.f`. `DVMAG` calls `DADOTB`, all of which are already resolved in the port graph. It touches no COMMON blocks.

### 74. `[CFG]` strategy_structured

Control flow (0 GO TOs, 0 labels) is cleanly reducible. Lifted directly to structured Rust `if`/`while`/`loop` with zero state-machine boilerplate.

### 75. `[ORACLE]` synthesize_driver · `dvmag`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/dvmag.f` and matching Rust parity test.

### 76. `[ORACLE]` golden_captured

Compiled and ran Fortran parity driver `parity/drivers/dvmag.f` against the pinned gfortran oracle. Captured golden `parity/golden/dvmag.txt` (sha256: `1fefa99779127503`).

```text
gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -fallow-argument-mismatch -Ivendor/nastran95/mis -Ivendor/nastran95/mds -Ivendor/nastran95/bd -o /tmp/rusty_oracle_drv parity/drivers/dvmag.f vendor/nastran95/mis/dvmag.f vendor/nastran95/mis/dadotb.f && timeout 30 /tmp/rusty_oracle_drv
```

### 77. `[VERIFY]` parity_exact

Rust parity test `nastran-core` passed with 0 bytes differing against `(suite)` (0 bytes verified).
