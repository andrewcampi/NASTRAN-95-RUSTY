# Rusty Feature Trace: `wave-040`

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T21:31:39Z`
- **Steps**: 81

## Reasoning Log

### 1. `[GIT]` branch_created

Created feature branch `etch/feature-wave-040` from `main`.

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

### 8. `[MEMORY]` unify_common_struct · `Context::cinvpx`

Allocated unified `Context.cinvpx` (`WordBuf::new(120)`) for `COMMON /CINVPX/` across 13 units.

### 9. `[MEMORY]` unify_common_struct · `Context::cmbfnd`

Allocated unified `Context.cmbfnd` (`WordBuf::new(16)`) for `COMMON /CMBFND/` across 9 units.

### 10. `[MEMORY]` unify_common_struct · `Context::condad`

Allocated unified `Context.condad` (`WordBuf::new(16)`) for `COMMON /CONDAD/` across 29 units.

### 11. `[MEMORY]` unify_common_struct · `Context::condas`

Allocated unified `Context.condas` (`WordBuf::new(16)`) for `COMMON /CONDAS/` across 153 units.

### 12. `[MEMORY]` unify_common_struct · `Context::dbm`

Allocated unified `Context.dbm` (`WordBuf::new(23)`) for `COMMON /DBM/` across 86 units.

### 13. `[MEMORY]` unify_common_struct · `Context::dsbuff`

Allocated unified `Context.dsbuff` (`WordBuf::new(2048)`) for `COMMON /DSBUFF/` across 1 units.

### 14. `[MEMORY]` unify_common_struct · `Context::dsdevc`

Allocated unified `Context.dsdevc` (`WordBuf::new(16)`) for `COMMON /DSDEVC/` across 85 units.

### 15. `[MEMORY]` unify_common_struct · `Context::dsio`

Allocated unified `Context.dsio` (`WordBuf::new(52)`) for `COMMON /DSIO/` across 85 units.

### 16. `[MEMORY]` unify_common_struct · `Context::dsname`

Allocated unified `Context.dsname` (`WordBuf::new(1780)`) for `COMMON /DSNAME/` across 95 units.

### 17. `[MEMORY]` unify_common_struct · `Context::dsunit`

Allocated unified `Context.dsunit` (`WordBuf::new(220)`) for `COMMON /DSUNIT/` across 5 units.

### 18. `[MEMORY]` unify_common_struct · `Context::fcb`

Allocated unified `Context.fcb` (`WordBuf::new(17)`) for `COMMON /FCB/` across 85 units.

### 19. `[MEMORY]` unify_common_struct · `Context::feerxc`

Allocated unified `Context.feerxc` (`WordBuf::new(29)`) for `COMMON /FEERXC/` across 15 units.

### 20. `[MEMORY]` unify_common_struct · `Context::gas`

Allocated unified `Context.gas` (`WordBuf::new(16)`) for `COMMON /GAS/` across 9 units.

### 21. `[MEMORY]` unify_common_struct · `Context::ginox`

Allocated unified `Context.ginox` (`WordBuf::new(636)`) for `COMMON /GINOX/` across 17 units.

### 22. `[MEMORY]` unify_common_struct · `Context::gpta1`

Allocated unified `Context.gpta1` (`WordBuf::new(2153)`) for `COMMON /GPTA1/` across 55 units.

### 23. `[MEMORY]` unify_common_struct · `Context::logout`

Allocated unified `Context.logout` (`WordBuf::new(16)`) for `COMMON /LOGOUT/` across 15 units.

### 24. `[MEMORY]` unify_common_struct · `Context::machin`

Allocated unified `Context.machin` (`WordBuf::new(16)`) for `COMMON /MACHIN/` across 129 units.

### 25. `[MEMORY]` unify_common_struct · `Context::mboxc`

Allocated unified `Context.mboxc` (`WordBuf::new(30)`) for `COMMON /MBOXC/` across 10 units.

### 26. `[MEMORY]` unify_common_struct · `Context::ntime`

Allocated unified `Context.ntime` (`WordBuf::new(24)`) for `COMMON /NTIME/` across 16 units.

### 27. `[MEMORY]` unify_common_struct · `Context::packx`

Allocated unified `Context.packx` (`WordBuf::new(16)`) for `COMMON /PACKX/` across 218 units.

### 28. `[MEMORY]` unify_common_struct · `Context::sdcomx`

Allocated unified `Context.sdcomx` (`WordBuf::new(66)`) for `COMMON /SDCOMX/` across 6 units.

### 29. `[MEMORY]` unify_common_struct · `Context::sem`

Allocated unified `Context.sem` (`WordBuf::new(33)`) for `COMMON /SEM/` across 10 units.

### 30. `[MEMORY]` unify_common_struct · `Context::sfact`

Allocated unified `Context.sfact` (`WordBuf::new(38)`) for `COMMON /SFACT/` across 32 units.

### 31. `[MEMORY]` unify_common_struct · `Context::smcomx`

Allocated unified `Context.smcomx` (`WordBuf::new(81)`) for `COMMON /SMCOMX/` across 14 units.

### 32. `[MEMORY]` unify_common_struct · `Context::smcomy`

Allocated unified `Context.smcomy` (`WordBuf::new(16)`) for `COMMON /SMCOMY/` across 14 units.

### 33. `[MEMORY]` unify_common_struct · `Context::sturmx`

Allocated unified `Context.sturmx` (`WordBuf::new(16)`) for `COMMON /STURMX/` across 20 units.

### 34. `[MEMORY]` unify_common_struct · `Context::system`

Allocated unified `Context.system` (`WordBuf::new(178)`) for `COMMON /SYSTEM/` across 979 units.

### 35. `[MEMORY]` unify_common_struct · `Context::two`

Allocated unified `Context.two` (`WordBuf::new(33)`) for `COMMON /TWO/` across 80 units.

### 36. `[MEMORY]` unify_common_struct · `Context::ud300c`

Allocated unified `Context.ud300c` (`WordBuf::new(8429)`) for `COMMON /UD300C/` across 10 units.

### 37. `[MEMORY]` unify_common_struct · `Context::ud3prt`

Allocated unified `Context.ud3prt` (`WordBuf::new(16)`) for `COMMON /UD3PRT/` across 9 units.

### 38. `[MEMORY]` unify_common_struct · `Context::unpakx`

Allocated unified `Context.unpakx` (`WordBuf::new(16)`) for `COMMON /UNPAKX/` across 209 units.

### 39. `[MEMORY]` unify_common_struct · `Context::upage`

Allocated unified `Context.upage` (`WordBuf::new(16)`) for `COMMON /UPAGE/` across 2 units.

### 40. `[MEMORY]` unify_common_struct · `Context::xfiat`

Allocated unified `Context.xfiat` (`WordBuf::new(1103)`) for `COMMON /XFIAT/` across 34 units.

### 41. `[MEMORY]` unify_common_struct · `Context::xfist`

Allocated unified `Context.xfist` (`WordBuf::new(114)`) for `COMMON /XFIST/` across 35 units.

### 42. `[MEMORY]` unify_common_struct · `Context::xlink`

Allocated unified `Context.xlink` (`WordBuf::new(222)`) for `COMMON /XLINK/` across 6 units.

### 43. `[MEMORY]` unify_common_struct · `Context::xmssg`

Allocated unified `Context.xmssg` (`WordBuf::new(43)`) for `COMMON /XMSSG/` across 478 units.

### 44. `[MEMORY]` unify_common_struct · `Context::xxfiat`

Allocated unified `Context.xxfiat` (`WordBuf::new(24)`) for `COMMON /XXFIAT/` across 8 units.

### 45. `[MEMORY]` unify_common_struct · `Context::zblpkx`

Allocated unified `Context.zblpkx` (`WordBuf::new(16)`) for `COMMON /ZBLPKX/` across 71 units.

### 46. `[MEMORY]` unify_common_struct · `Context::zntpkx`

Allocated unified `Context.zntpkx` (`WordBuf::new(16)`) for `COMMON /ZNTPKX/` across 72 units.

### 47. `[MEMORY]` unify_common_struct · `Context::zzzzzz`

Allocated unified `Context.zzzzzz` (`WordBuf::new(14000000)`) for `COMMON /ZZZZZZ/` across 766 units.

### 48. `[MEMORY]` block_data_init · `Context::new`

Lowered `BLOCK DATA GPTABD` (1937 initialized words) into `Context::new()`.

### 49. `[MEMORY]` block_data_init · `Context::new`

Lowered `BLOCK DATA SEMDBD` (2478 initialized words) into `Context::new()`.

### 50. `[ANALYZE]` select_unit · `csumm`

Inspecting `vendor/nastran95/mis/csumm.f`. `CSUMM` is a leaf routine with zero external calls, so it can be ported and verified in complete isolation. It touches no COMMON blocks.

### 51. `[CFG]` strategy_state_machine

Control flow (18 GO TOs, 15 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 52. `[CFG]` lift_arith_if · Fortran L13

Line 13 `IF (ID1-ID2) 30,50,20`: 3-way branch to L30/L50/L20

### 53. `[ORACLE]` synthesize_driver · `csumm`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/csumm.f` and matching Rust parity test.

### 54. `[ORACLE]` golden_captured

Compiled and ran Fortran parity driver `parity/drivers/csumm.f` against the pinned gfortran oracle. Captured golden `parity/golden/csumm.txt` (sha256: `47e25ee349838e3c`).

```text
gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -fallow-argument-mismatch -Ivendor/nastran95/mis -Ivendor/nastran95/mds -Ivendor/nastran95/bd -o /tmp/rusty_oracle_drv parity/drivers/csumm.f vendor/nastran95/mis/csumm.f && timeout 30 /tmp/rusty_oracle_drv
```

### 55. `[ANALYZE]` select_unit · `cdivid`

Inspecting `vendor/nastran95/mis/cdivid.f`. Selecting `CDIVID` next because it has no unresolved callees — clean leaf boundary. It touches no COMMON blocks.

### 56. `[CFG]` strategy_structured

Control flow (0 GO TOs, 0 labels) is cleanly reducible. Lifted directly to structured Rust `if`/`while`/`loop` with zero state-machine boilerplate.

### 57. `[CFG]` lift_do_loop · Fortran L7

Lifted Fortran `DO 10 I = 1, NCOL, 2` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 58. `[ORACLE]` synthesize_driver · `cdivid`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/cdivid.f` and matching Rust parity test.

### 59. `[ORACLE]` golden_captured

Compiled and ran Fortran parity driver `parity/drivers/cdivid.f` against the pinned gfortran oracle. Captured golden `parity/golden/cdivid.txt` (sha256: `80766b921f499371`).

```text
gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -fallow-argument-mismatch -Ivendor/nastran95/mis -Ivendor/nastran95/mds -Ivendor/nastran95/bd -o /tmp/rusty_oracle_drv parity/drivers/cdivid.f vendor/nastran95/mis/cdivid.f && timeout 30 /tmp/rusty_oracle_drv
```

### 60. `[ANALYZE]` select_unit · `cfnor1`

Inspecting `vendor/nastran95/mis/cfnor1.f`. Selecting `CFNOR1` next because it has no unresolved callees — clean leaf boundary. It accesses COMMON blocks `/FEERXC/`, `/SYSTEM/`, `/XMSSG/`.

### 61. `[MEMORY]` common_binding

Bound `COMMON /XMSSG/` (UFM, UWM; 43 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 62. `[MEMORY]` common_binding

Bound `COMMON /FEERXC/` (DUMXC, QPR; 29 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 63. `[MEMORY]` common_binding

Bound `COMMON /SYSTEM/` (KSYSTM; 178 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 64. `[CFG]` strategy_state_machine

Control flow (7 GO TOs, 5 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 65. `[CFG]` lift_do_loop · Fortran L41

Lifted Fortran `DO 10 I = 1, SIZE2, 2` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 66. `[CFG]` lift_do_loop · Fortran L77

Lifted Fortran `DO 40 I = 1, SIZE2, 2` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 67. `[ORACLE]` synthesize_driver · `cfnor1`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/cfnor1.f` and matching Rust parity test.

### 68. `[ORACLE]` golden_captured

Compiled and ran Fortran parity driver `parity/drivers/cfnor1.f` against the pinned gfortran oracle. Captured golden `parity/golden/cfnor1.txt` (sha256: `4c47f1f4881f1d27`).

```text
gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -fallow-argument-mismatch -Ivendor/nastran95/mis -Ivendor/nastran95/mds -Ivendor/nastran95/bd -o /tmp/rusty_oracle_drv parity/drivers/cfnor1.f vendor/nastran95/mis/cfnor1.f && timeout 30 /tmp/rusty_oracle_drv
```

### 69. `[ANALYZE]` select_unit · `csub`

Inspecting `vendor/nastran95/mis/csub.f`. `CSUB` is a leaf routine with zero external calls, so it can be ported and verified in complete isolation. It accesses COMMON blocks `/CINVPX/`.

### 70. `[MEMORY]` common_binding

Bound `COMMON /CINVPX/` (AAA, NCOL; 120 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 71. `[CFG]` strategy_structured

Control flow (0 GO TOs, 0 labels) is cleanly reducible. Lifted directly to structured Rust `if`/`while`/`loop` with zero state-machine boilerplate.

### 72. `[CFG]` lift_do_loop · Fortran L10

Lifted Fortran `DO 10 I = 1, NCOL2, 2` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 73. `[ORACLE]` synthesize_driver · `csub`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/csub.f` and matching Rust parity test.

### 74. `[ORACLE]` golden_captured

Compiled and ran Fortran parity driver `parity/drivers/csub.f` against the pinned gfortran oracle. Captured golden `parity/golden/csub.txt` (sha256: `579a346d4b4e5e9e`).

```text
gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -fallow-argument-mismatch -Ivendor/nastran95/mis -Ivendor/nastran95/mds -Ivendor/nastran95/bd -o /tmp/rusty_oracle_drv parity/drivers/csub.f vendor/nastran95/mis/csub.f && timeout 30 /tmp/rusty_oracle_drv
```

### 75. `[ANALYZE]` select_unit · `cxtrny`

Inspecting `vendor/nastran95/mis/cxtrny.f`. `CXTRNY` is a leaf routine with zero external calls, so it can be ported and verified in complete isolation. It accesses COMMON blocks `/CINVPX/`.

### 76. `[MEMORY]` common_binding

Bound `COMMON /CINVPX/` (AAA, NCOL; 120 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 77. `[CFG]` strategy_structured

Control flow (0 GO TOs, 0 labels) is cleanly reducible. Lifted directly to structured Rust `if`/`while`/`loop` with zero state-machine boilerplate.

### 78. `[CFG]` lift_do_loop · Fortran L11

Lifted Fortran `DO 10 I = 1, NCOL2, 2` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 79. `[ORACLE]` synthesize_driver · `cxtrny`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/cxtrny.f` and matching Rust parity test.

### 80. `[ORACLE]` golden_captured

Compiled and ran Fortran parity driver `parity/drivers/cxtrny.f` against the pinned gfortran oracle. Captured golden `parity/golden/cxtrny.txt` (sha256: `2088db8996a69e98`).

```text
gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -fallow-argument-mismatch -Ivendor/nastran95/mis -Ivendor/nastran95/mds -Ivendor/nastran95/bd -o /tmp/rusty_oracle_drv parity/drivers/cxtrny.f vendor/nastran95/mis/cxtrny.f && timeout 30 /tmp/rusty_oracle_drv
```

### 81. `[VERIFY]` parity_exact

Rust parity test `nastran-core` passed with 0 bytes differing against `(suite)` (0 bytes verified).
