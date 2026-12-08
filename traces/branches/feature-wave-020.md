# Rusty Feature Trace: `wave-020`

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T19:40:25Z`
- **Steps**: 77

## Reasoning Log

### 1. `[GIT]` branch_created

Created feature branch `etch/feature-wave-020` from `main`.

### 2. `[MEMORY]` unify_common_struct · `Context::bandb`

Allocated unified `Context.bandb` (`WordBuf::new(16)`) for `COMMON /BANDB/` across 16 units.

### 3. `[MEMORY]` unify_common_struct · `Context::bandg`

Allocated unified `Context.bandg` (`WordBuf::new(16)`) for `COMMON /BANDG/` across 8 units.

### 4. `[MEMORY]` unify_common_struct · `Context::bands`

Allocated unified `Context.bands` (`WordBuf::new(16)`) for `COMMON /BANDS/` across 26 units.

### 5. `[MEMORY]` unify_common_struct · `Context::condad`

Allocated unified `Context.condad` (`WordBuf::new(16)`) for `COMMON /CONDAD/` across 29 units.

### 6. `[MEMORY]` unify_common_struct · `Context::condas`

Allocated unified `Context.condas` (`WordBuf::new(16)`) for `COMMON /CONDAS/` across 153 units.

### 7. `[MEMORY]` unify_common_struct · `Context::dbm`

Allocated unified `Context.dbm` (`WordBuf::new(23)`) for `COMMON /DBM/` across 86 units.

### 8. `[MEMORY]` unify_common_struct · `Context::dsbuff`

Allocated unified `Context.dsbuff` (`WordBuf::new(2048)`) for `COMMON /DSBUFF/` across 1 units.

### 9. `[MEMORY]` unify_common_struct · `Context::dsdevc`

Allocated unified `Context.dsdevc` (`WordBuf::new(16)`) for `COMMON /DSDEVC/` across 85 units.

### 10. `[MEMORY]` unify_common_struct · `Context::dsio`

Allocated unified `Context.dsio` (`WordBuf::new(52)`) for `COMMON /DSIO/` across 85 units.

### 11. `[MEMORY]` unify_common_struct · `Context::dsname`

Allocated unified `Context.dsname` (`WordBuf::new(1780)`) for `COMMON /DSNAME/` across 95 units.

### 12. `[MEMORY]` unify_common_struct · `Context::dsunit`

Allocated unified `Context.dsunit` (`WordBuf::new(220)`) for `COMMON /DSUNIT/` across 5 units.

### 13. `[MEMORY]` unify_common_struct · `Context::fcb`

Allocated unified `Context.fcb` (`WordBuf::new(17)`) for `COMMON /FCB/` across 85 units.

### 14. `[MEMORY]` unify_common_struct · `Context::gas`

Allocated unified `Context.gas` (`WordBuf::new(16)`) for `COMMON /GAS/` across 9 units.

### 15. `[MEMORY]` unify_common_struct · `Context::ginox`

Allocated unified `Context.ginox` (`WordBuf::new(636)`) for `COMMON /GINOX/` across 17 units.

### 16. `[MEMORY]` unify_common_struct · `Context::gpta1`

Allocated unified `Context.gpta1` (`WordBuf::new(2153)`) for `COMMON /GPTA1/` across 55 units.

### 17. `[MEMORY]` unify_common_struct · `Context::logout`

Allocated unified `Context.logout` (`WordBuf::new(16)`) for `COMMON /LOGOUT/` across 15 units.

### 18. `[MEMORY]` unify_common_struct · `Context::packx`

Allocated unified `Context.packx` (`WordBuf::new(16)`) for `COMMON /PACKX/` across 218 units.

### 19. `[MEMORY]` unify_common_struct · `Context::sem`

Allocated unified `Context.sem` (`WordBuf::new(33)`) for `COMMON /SEM/` across 10 units.

### 20. `[MEMORY]` unify_common_struct · `Context::system`

Allocated unified `Context.system` (`WordBuf::new(178)`) for `COMMON /SYSTEM/` across 979 units.

### 21. `[MEMORY]` unify_common_struct · `Context::ud300c`

Allocated unified `Context.ud300c` (`WordBuf::new(8429)`) for `COMMON /UD300C/` across 10 units.

### 22. `[MEMORY]` unify_common_struct · `Context::ud3prt`

Allocated unified `Context.ud3prt` (`WordBuf::new(16)`) for `COMMON /UD3PRT/` across 9 units.

### 23. `[MEMORY]` unify_common_struct · `Context::unpakx`

Allocated unified `Context.unpakx` (`WordBuf::new(16)`) for `COMMON /UNPAKX/` across 209 units.

### 24. `[MEMORY]` unify_common_struct · `Context::upage`

Allocated unified `Context.upage` (`WordBuf::new(16)`) for `COMMON /UPAGE/` across 2 units.

### 25. `[MEMORY]` unify_common_struct · `Context::xfiat`

Allocated unified `Context.xfiat` (`WordBuf::new(1103)`) for `COMMON /XFIAT/` across 34 units.

### 26. `[MEMORY]` unify_common_struct · `Context::xfist`

Allocated unified `Context.xfist` (`WordBuf::new(114)`) for `COMMON /XFIST/` across 35 units.

### 27. `[MEMORY]` unify_common_struct · `Context::xlink`

Allocated unified `Context.xlink` (`WordBuf::new(222)`) for `COMMON /XLINK/` across 6 units.

### 28. `[MEMORY]` unify_common_struct · `Context::xxfiat`

Allocated unified `Context.xxfiat` (`WordBuf::new(24)`) for `COMMON /XXFIAT/` across 8 units.

### 29. `[MEMORY]` unify_common_struct · `Context::zblpkx`

Allocated unified `Context.zblpkx` (`WordBuf::new(16)`) for `COMMON /ZBLPKX/` across 71 units.

### 30. `[MEMORY]` unify_common_struct · `Context::zntpkx`

Allocated unified `Context.zntpkx` (`WordBuf::new(16)`) for `COMMON /ZNTPKX/` across 72 units.

### 31. `[MEMORY]` unify_common_struct · `Context::zzzzzz`

Allocated unified `Context.zzzzzz` (`WordBuf::new(14000000)`) for `COMMON /ZZZZZZ/` across 766 units.

### 32. `[MEMORY]` block_data_init · `Context::new`

Lowered `BLOCK DATA GPTABD` (1937 initialized words) into `Context::new()`.

### 33. `[MEMORY]` block_data_init · `Context::new`

Lowered `BLOCK DATA SEMDBD` (2309 initialized words) into `Context::new()`.

### 34. `[ANALYZE]` select_unit · `dsxfsz`

Inspecting `vendor/nastran95/mds/dsxfsz.f`. Selecting `DSXFSZ` next because it has no unresolved callees — clean leaf boundary. It accesses COMMON blocks `/DBM/`, `/DSDEVC/`, `/DSIO/`, `/DSNAME/`, `/FCB/`, `/GINOX/`, `/XFIAT/`, `/XFIST/`, `/ZZZZZZ/`.

### 35. `[MEMORY]` common_binding

Bound `COMMON /DSIO/` (IEOR, IOERR, IPRVOP, IRETRN, IRWORD, IDATAD, IDSN, LCW, LWORDS, MASKH1, MASKH2, MASKE1, MASKE2, MASKE3, MASKE4, MAXDSN, NWORDS, NBUFF, IOBLK, NBFZ, NLR, MASKQ1, MASKQ2, MASKQ3, MASKQ4, IDSX, IDSP, IDSC, IDSRH, IDSRT, IDSSB, IDSSE, IDSCH, IDSCT, IDSSH, IDSST, IDSSD, IDSEB, IDSEF, IBLOCK, LASNAM, MCBMAS, MULQ1, MULQ2, MULQ3, LHALF, LENDSP, LENWPB, NWRDEL; 52 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 36. `[MEMORY]` common_binding

Bound `COMMON /DSNAME/` (MDSNAM; 1780 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 37. `[MEMORY]` common_binding

Bound `COMMON /DSDEVC/` (NUMDEV, DEV; 11 words). Layout is consistent across the corpus, so it maps directly to typed slice/struct parameters.

### 38. `[MEMORY]` common_binding

Bound `COMMON /DBM/` (IDBBAS, IDBFRE, IDBDIR, INDBAS, INDCLR, INDCBP, NBLOCK, LENALC, IOCODE, IFILEX, NAME, MAXALC, MAXBLK, MAXDSK, IDBLEN, IDBADR, IBASBF, INDDIR, NUMOPN, NUMCLS, NUMWRI, NUMREA, LENOPC; 23 words). Layout is consistent across the corpus, so it maps directly to typed slice/struct parameters.

### 39. `[MEMORY]` common_binding

Bound `COMMON /FCB/` (FCB; 17 words). Layout is consistent across the corpus, so it maps directly to typed slice/struct parameters.

### 40. `[MEMORY]` common_binding

Bound `COMMON /GINOX/` (LGINOX, IDSLIM, MDSFCB, LENSOF; 636 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 41. `[MEMORY]` common_binding

Bound `COMMON /XFIST/` (LFIST, NFIST, IFIST; 114 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 42. `[MEMORY]` common_binding

Bound `COMMON /XFIAT/` (IFIAT; 1103 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 43. `[MEMORY]` common_binding

Bound `COMMON /ZZZZZZ/` (MEM; 14000000 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 44. `[CFG]` strategy_state_machine

Control flow (9 GO TOs, 6 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 45. `[CFG]` lift_do_loop · Fortran L51

Lifted Fortran `DO 50 I = 1, LIM, 2` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 46. `[CFG]` lift_do_loop · Fortran L63

Lifted Fortran `DO 100 I = 1, 80, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 47. `[ORACLE]` synthesize_driver · `dsxfsz`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/dsxfsz.f` and matching Rust parity test.

### 48. `[ORACLE]` golden_captured

Compiled and ran Fortran parity driver `parity/drivers/dsxfsz.f` against the pinned gfortran oracle. Captured golden `parity/golden/dsxfsz.txt` (sha256: `aabd9163ec47dc6f`).

```text
gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -fallow-argument-mismatch -Ivendor/nastran95/mds -Ivendor/nastran95/mis -Ivendor/nastran95/bd -o /tmp/rusty_oracle_drv parity/drivers/dsxfsz.f vendor/nastran95/mds/dsxfsz.f && timeout 30 /tmp/rusty_oracle_drv
```

### 49. `[ANALYZE]` select_unit · `dbmlbk`

Inspecting `vendor/nastran95/mds/dbmlbk.f`. Selecting `DBMLBK` next because it has no unresolved callees — clean leaf boundary. It accesses COMMON blocks `/DBM/`, `/DSDEVC/`, `/DSIO/`, `/DSNAME/`, `/FCB/`, `/ZZZZZZ/`.

### 50. `[MEMORY]` common_binding

Bound `COMMON /DSIO/` (IEOR, IOERR, IPRVOP, IRETRN, IRWORD, IDATAD, IDSN, LCW, LWORDS, MASKH1, MASKH2, MASKE1, MASKE2, MASKE3, MASKE4, MAXDSN, NWORDS, NBUFF, IOBLK, NBFZ, NLR, MASKQ1, MASKQ2, MASKQ3, MASKQ4, IDSX, IDSP, IDSC, IDSRH, IDSRT, IDSSB, IDSSE, IDSCH, IDSCT, IDSSH, IDSST, IDSSD, IDSEB, IDSEF, IBLOCK, LASNAM, MCBMAS, MULQ1, MULQ2, MULQ3, LHALF, LENDSP, LENWPB, NWRDEL; 52 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 51. `[MEMORY]` common_binding

Bound `COMMON /DSNAME/` (MDSNAM; 1780 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 52. `[MEMORY]` common_binding

Bound `COMMON /DSDEVC/` (NUMDEV, DEV; 11 words). Layout is consistent across the corpus, so it maps directly to typed slice/struct parameters.

### 53. `[MEMORY]` common_binding

Bound `COMMON /DBM/` (IDBBAS, IDBFRE, IDBDIR, INDBAS, INDCLR, INDCBP, NBLOCK, LENALC, IOCODE, IFILEX, NAME, MAXALC, MAXBLK, MAXDSK, IDBLEN, IDBADR, IBASBF, INDDIR, NUMOPN, NUMCLS, NUMWRI, NUMREA, LENOPC; 23 words). Layout is consistent across the corpus, so it maps directly to typed slice/struct parameters.

### 54. `[MEMORY]` common_binding

Bound `COMMON /FCB/` (FCB; 17 words). Layout is consistent across the corpus, so it maps directly to typed slice/struct parameters.

### 55. `[MEMORY]` common_binding

Bound `COMMON /ZZZZZZ/` (MEM; 14000000 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 56. `[CFG]` strategy_state_machine

Control flow (3 GO TOs, 2 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 57. `[ORACLE]` synthesize_driver · `dbmlbk`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/dbmlbk.f` and matching Rust parity test.

### 58. `[ORACLE]` golden_captured

Compiled and ran Fortran parity driver `parity/drivers/dbmlbk.f` against the pinned gfortran oracle. Captured golden `parity/golden/dbmlbk.txt` (sha256: `437d079703c5338b`).

```text
gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -fallow-argument-mismatch -Ivendor/nastran95/mds -Ivendor/nastran95/mis -Ivendor/nastran95/bd -o /tmp/rusty_oracle_drv parity/drivers/dbmlbk.f vendor/nastran95/mds/dbmlbk.f && timeout 30 /tmp/rusty_oracle_drv
```

### 59. `[ANALYZE]` select_unit · `dsmsg1`

Inspecting `vendor/nastran95/mds/dsmsg1.f`. `DSMSG1` is a leaf routine with zero external calls, so it can be ported and verified in complete isolation. It accesses COMMON blocks `/PACKX/`, `/SYSTEM/`, `/UNPAKX/`, `/ZBLPKX/`, `/ZNTPKX/`.

### 60. `[MEMORY]` common_binding

Bound `COMMON /ZBLPKX/` (A1, IROW1; 5 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 61. `[MEMORY]` common_binding

Bound `COMMON /ZNTPKX/` (A2, IROW2, IEOL2, IEOR2; 7 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 62. `[MEMORY]` common_binding

Bound `COMMON /PACKX/` (ITIN3, ITOUT3, IROW3, NROW3, INCR3; 5 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 63. `[MEMORY]` common_binding

Bound `COMMON /UNPAKX/` (ITOUT4, IROW4, NROW4, INCR4; 4 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 64. `[MEMORY]` common_binding

Bound `COMMON /SYSTEM/` (NONE, IWR; 178 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 65. `[CFG]` strategy_structured

Control flow (0 GO TOs, 0 labels) is cleanly reducible. Lifted directly to structured Rust `if`/`while`/`loop` with zero state-machine boilerplate.

### 66. `[ORACLE]` synthesize_driver · `dsmsg1`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/dsmsg1.f` and matching Rust parity test.

### 67. `[ORACLE]` golden_captured

Compiled and ran Fortran parity driver `parity/drivers/dsmsg1.f` against the pinned gfortran oracle. Captured golden `parity/golden/dsmsg1.txt` (sha256: `9c68b18ebf585f53`).

```text
gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -fallow-argument-mismatch -Ivendor/nastran95/mds -Ivendor/nastran95/mis -Ivendor/nastran95/bd -o /tmp/rusty_oracle_drv parity/drivers/dsmsg1.f vendor/nastran95/mds/dsmsg1.f && timeout 30 /tmp/rusty_oracle_drv
```

### 68. `[ANALYZE]` select_unit · `dsupkc`

Inspecting `vendor/nastran95/mds/dsupkc.f`. `DSUPKC` is a leaf routine with zero external calls, so it can be ported and verified in complete isolation. It accesses COMMON blocks `/SYSTEM/`.

### 69. `[MEMORY]` common_binding

Bound `COMMON /SYSTEM/` (ISYSBF, IWR; 178 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 70. `[MEMORY]` equivalence_lowered

Lowered 2 local `EQUIVALENCE` group(s) (8 aliased symbols) to zero-`unsafe` `WordBuf` storage.

### 71. `[CFG]` strategy_state_machine

Control flow (25 GO TOs, 25 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 72. `[CFG]` lift_do_loop · Fortran L13

Lifted Fortran `DO 10 K = 1, IWRD1, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 73. `[CFG]` lift_do_loop · Fortran L26

Lifted Fortran `DO 50 K = 1, IWRD1, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 74. `[CFG]` lift_do_loop · Fortran L75

Lifted Fortran `DO 7200 K = 1, IWRD2, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 75. `[ORACLE]` synthesize_driver · `dsupkc`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/dsupkc.f` and matching Rust parity test.

### 76. `[ORACLE]` golden_captured

Compiled and ran Fortran parity driver `parity/drivers/dsupkc.f` against the pinned gfortran oracle. Captured golden `parity/golden/dsupkc.txt` (sha256: `a99968d51e435d28`).

```text
gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -fallow-argument-mismatch -Ivendor/nastran95/mds -Ivendor/nastran95/mis -Ivendor/nastran95/bd -o /tmp/rusty_oracle_drv parity/drivers/dsupkc.f vendor/nastran95/mds/dsupkc.f && timeout 30 /tmp/rusty_oracle_drv
```

### 77. `[VERIFY]` parity_exact

Rust parity test `nastran-core` passed with 0 bytes differing against `(suite)` (0 bytes verified).
