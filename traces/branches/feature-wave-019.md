# Rusty Feature Trace: `wave-019`

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T19:38:07Z`
- **Steps**: 60

## Reasoning Log

### 1. `[GIT]` branch_created

Created feature branch `etch/feature-wave-019` from `main`.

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

### 18. `[MEMORY]` unify_common_struct · `Context::sem`

Allocated unified `Context.sem` (`WordBuf::new(33)`) for `COMMON /SEM/` across 10 units.

### 19. `[MEMORY]` unify_common_struct · `Context::system`

Allocated unified `Context.system` (`WordBuf::new(178)`) for `COMMON /SYSTEM/` across 979 units.

### 20. `[MEMORY]` unify_common_struct · `Context::ud300c`

Allocated unified `Context.ud300c` (`WordBuf::new(8429)`) for `COMMON /UD300C/` across 10 units.

### 21. `[MEMORY]` unify_common_struct · `Context::ud3prt`

Allocated unified `Context.ud3prt` (`WordBuf::new(16)`) for `COMMON /UD3PRT/` across 9 units.

### 22. `[MEMORY]` unify_common_struct · `Context::upage`

Allocated unified `Context.upage` (`WordBuf::new(16)`) for `COMMON /UPAGE/` across 2 units.

### 23. `[MEMORY]` unify_common_struct · `Context::xfiat`

Allocated unified `Context.xfiat` (`WordBuf::new(1103)`) for `COMMON /XFIAT/` across 34 units.

### 24. `[MEMORY]` unify_common_struct · `Context::xfist`

Allocated unified `Context.xfist` (`WordBuf::new(114)`) for `COMMON /XFIST/` across 35 units.

### 25. `[MEMORY]` unify_common_struct · `Context::xlink`

Allocated unified `Context.xlink` (`WordBuf::new(222)`) for `COMMON /XLINK/` across 6 units.

### 26. `[MEMORY]` unify_common_struct · `Context::xxfiat`

Allocated unified `Context.xxfiat` (`WordBuf::new(24)`) for `COMMON /XXFIAT/` across 8 units.

### 27. `[MEMORY]` unify_common_struct · `Context::zzzzzz`

Allocated unified `Context.zzzzzz` (`WordBuf::new(14000000)`) for `COMMON /ZZZZZZ/` across 766 units.

### 28. `[MEMORY]` block_data_init · `Context::new`

Lowered `BLOCK DATA GPTABD` (1937 initialized words) into `Context::new()`.

### 29. `[MEMORY]` block_data_init · `Context::new`

Lowered `BLOCK DATA SEMDBD` (2309 initialized words) into `Context::new()`.

### 30. `[ANALYZE]` select_unit · `dbmmov`

Inspecting `vendor/nastran95/mds/dbmmov.f`. Selecting `DBMMOV` next because it has no unresolved callees — clean leaf boundary. It accesses COMMON blocks `/ZZZZZZ/`.

### 31. `[MEMORY]` common_binding

Bound `COMMON /ZZZZZZ/` (MEM; 14000000 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 32. `[CFG]` strategy_structured

Control flow (0 GO TOs, 0 labels) is cleanly reducible. Lifted directly to structured Rust `if`/`while`/`loop` with zero state-machine boilerplate.

### 33. `[CFG]` lift_do_loop · Fortran L4

Lifted Fortran `DO 10 I = 1, NO, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 34. `[ORACLE]` synthesize_driver · `dbmmov`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/dbmmov.f` and matching Rust parity test.

### 35. `[ORACLE]` golden_captured

Compiled and ran Fortran parity driver `parity/drivers/dbmmov.f` against the pinned gfortran oracle. Captured golden `parity/golden/dbmmov.txt` (sha256: `d319f31fbad67247`).

```text
gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -fallow-argument-mismatch -Ivendor/nastran95/mds -Ivendor/nastran95/mis -Ivendor/nastran95/bd -o /tmp/rusty_oracle_drv parity/drivers/dbmmov.f vendor/nastran95/mds/dbmmov.f && timeout 30 /tmp/rusty_oracle_drv
```

### 36. `[ANALYZE]` select_unit · `geturn`

Inspecting `vendor/nastran95/mds/geturn.f`. Selecting `GETURN` next because it has no unresolved callees — clean leaf boundary. It accesses COMMON blocks `/DBM/`, `/DSDEVC/`, `/DSIO/`, `/DSNAME/`, `/DSUNIT/`, `/FCB/`, `/XFIAT/`, `/XFIST/`, `/XXFIAT/`.

### 37. `[MEMORY]` common_binding

Bound `COMMON /DSIO/` (IEOR, IOERR, IPRVOP, IRETRN, IRWORD, IDATAD, IDSN, LCW, LWORDS, MASKH1, MASKH2, MASKE1, MASKE2, MASKE3, MASKE4, MAXDSN, NWORDS, NBUFF, IOBLK, NBFZ, NLR, MASKQ1, MASKQ2, MASKQ3, MASKQ4, IDSX, IDSP, IDSC, IDSRH, IDSRT, IDSSB, IDSSE, IDSCH, IDSCT, IDSSH, IDSST, IDSSD, IDSEB, IDSEF, IBLOCK, LASNAM, MCBMAS, MULQ1, MULQ2, MULQ3, LHALF, LENDSP, LENWPB, NWRDEL; 52 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 38. `[MEMORY]` common_binding

Bound `COMMON /DSNAME/` (MDSNAM; 1780 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 39. `[MEMORY]` common_binding

Bound `COMMON /DSDEVC/` (NUMDEV, DEV; 11 words). Layout is consistent across the corpus, so it maps directly to typed slice/struct parameters.

### 40. `[MEMORY]` common_binding

Bound `COMMON /DBM/` (IDBBAS, IDBFRE, IDBDIR, INDBAS, INDCLR, INDCBP, NBLOCK, LENALC, IOCODE, IFILEX, NAME, MAXALC, MAXBLK, MAXDSK, IDBLEN, IDBADR, IBASBF, INDDIR, NUMOPN, NUMCLS, NUMWRI, NUMREA, LENOPC; 23 words). Layout is consistent across the corpus, so it maps directly to typed slice/struct parameters.

### 41. `[MEMORY]` common_binding

Bound `COMMON /FCB/` (FCB; 17 words). Layout is consistent across the corpus, so it maps directly to typed slice/struct parameters.

### 42. `[MEMORY]` common_binding

Bound `COMMON /XFIST/` (IFSTMX, IFSTCA, IFIST; 114 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 43. `[MEMORY]` common_binding

Bound `COMMON /XFIAT/` (IFATUF, IFATMX, IFATCA, IFIAT; 1103 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 44. `[MEMORY]` common_binding

Bound `COMMON /XXFIAT/` (IXFIAT; 24 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 45. `[MEMORY]` common_binding

Bound `COMMON /DSUNIT/` (IUNIT; 220 words). Layout is consistent across the corpus, so it maps directly to typed slice/struct parameters.

### 46. `[CFG]` strategy_state_machine

Control flow (10 GO TOs, 6 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 47. `[CFG]` lift_do_loop · Fortran L34

Lifted Fortran `DO 15 IFST = 1, LIM, 2` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 48. `[ORACLE]` synthesize_driver · `geturn`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/geturn.f` and matching Rust parity test.

### 49. `[ORACLE]` golden_captured

Compiled and ran Fortran parity driver `parity/drivers/geturn.f` against the pinned gfortran oracle. Captured golden `parity/golden/geturn.txt` (sha256: `d64cb416a5d9f5f8`).

```text
gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -fallow-argument-mismatch -Ivendor/nastran95/mds -Ivendor/nastran95/mis -Ivendor/nastran95/bd -o /tmp/rusty_oracle_drv parity/drivers/geturn.f vendor/nastran95/mds/geturn.f && timeout 30 /tmp/rusty_oracle_drv
```

### 50. `[ANALYZE]` select_unit · `dssdcb`

Inspecting `vendor/nastran95/mds/dssdcb.f`. `DSSDCB` is a leaf routine with zero external calls, so it can be ported and verified in complete isolation. It accesses COMMON blocks `/DBM/`, `/DSDEVC/`, `/DSIO/`, `/DSNAME/`, `/FCB/`, `/ZZZZZZ/`.

### 51. `[MEMORY]` common_binding

Bound `COMMON /DSIO/` (IEOR, IOERR, IPRVOP, IRETRN, IRWORD, IDATAD, IDSN, LCW, LWORDS, MASKH1, MASKH2, MASKE1, MASKE2, MASKE3, MASKE4, MAXDSN, NWORDS, NBUFF, IOBLK, NBFZ, NLR, MASKQ1, MASKQ2, MASKQ3, MASKQ4, IDSX, IDSP, IDSC, IDSRH, IDSRT, IDSSB, IDSSE, IDSCH, IDSCT, IDSSH, IDSST, IDSSD, IDSEB, IDSEF, IBLOCK, LASNAM, MCBMAS, MULQ1, MULQ2, MULQ3, LHALF, LENDSP, LENWPB, NWRDEL; 52 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 52. `[MEMORY]` common_binding

Bound `COMMON /DSNAME/` (MDSNAM; 1780 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 53. `[MEMORY]` common_binding

Bound `COMMON /DSDEVC/` (NUMDEV, DEV; 11 words). Layout is consistent across the corpus, so it maps directly to typed slice/struct parameters.

### 54. `[MEMORY]` common_binding

Bound `COMMON /DBM/` (IDBBAS, IDBFRE, IDBDIR, INDBAS, INDCLR, INDCBP, NBLOCK, LENALC, IOCODE, IFILEX, NAME, MAXALC, MAXBLK, MAXDSK, IDBLEN, IDBADR, IBASBF, INDDIR, NUMOPN, NUMCLS, NUMWRI, NUMREA, LENOPC; 23 words). Layout is consistent across the corpus, so it maps directly to typed slice/struct parameters.

### 55. `[MEMORY]` common_binding

Bound `COMMON /FCB/` (FCB; 17 words). Layout is consistent across the corpus, so it maps directly to typed slice/struct parameters.

### 56. `[MEMORY]` common_binding

Bound `COMMON /ZZZZZZ/` (IBASE; 14000000 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 57. `[CFG]` strategy_structured

Control flow (0 GO TOs, 0 labels) is cleanly reducible. Lifted directly to structured Rust `if`/`while`/`loop` with zero state-machine boilerplate.

### 58. `[ORACLE]` synthesize_driver · `dssdcb`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/dssdcb.f` and matching Rust parity test.

### 59. `[ORACLE]` golden_captured

Compiled and ran Fortran parity driver `parity/drivers/dssdcb.f` against the pinned gfortran oracle. Captured golden `parity/golden/dssdcb.txt` (sha256: `b8b1b1b03758b43d`).

```text
gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -fallow-argument-mismatch -Ivendor/nastran95/mds -Ivendor/nastran95/mis -Ivendor/nastran95/bd -o /tmp/rusty_oracle_drv parity/drivers/dssdcb.f vendor/nastran95/mds/dssdcb.f && timeout 30 /tmp/rusty_oracle_drv
```

### 60. `[VERIFY]` parity_exact

Rust parity test `nastran-core` passed with 0 bytes differing against `(suite)` (0 bytes verified).
