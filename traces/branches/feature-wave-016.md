# Rusty Feature Trace: `wave-016`

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T19:29:52Z`
- **Steps**: 69

## Reasoning Log

### 1. `[GIT]` branch_created

Created feature branch `etch/feature-wave-016` from `main`.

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

### 8. `[MEMORY]` unify_common_struct · `Context::dsdevc`

Allocated unified `Context.dsdevc` (`WordBuf::new(16)`) for `COMMON /DSDEVC/` across 85 units.

### 9. `[MEMORY]` unify_common_struct · `Context::dsio`

Allocated unified `Context.dsio` (`WordBuf::new(52)`) for `COMMON /DSIO/` across 85 units.

### 10. `[MEMORY]` unify_common_struct · `Context::dsname`

Allocated unified `Context.dsname` (`WordBuf::new(1780)`) for `COMMON /DSNAME/` across 95 units.

### 11. `[MEMORY]` unify_common_struct · `Context::fcb`

Allocated unified `Context.fcb` (`WordBuf::new(17)`) for `COMMON /FCB/` across 85 units.

### 12. `[MEMORY]` unify_common_struct · `Context::gas`

Allocated unified `Context.gas` (`WordBuf::new(16)`) for `COMMON /GAS/` across 9 units.

### 13. `[MEMORY]` unify_common_struct · `Context::gpta1`

Allocated unified `Context.gpta1` (`WordBuf::new(2153)`) for `COMMON /GPTA1/` across 55 units.

### 14. `[MEMORY]` unify_common_struct · `Context::sem`

Allocated unified `Context.sem` (`WordBuf::new(33)`) for `COMMON /SEM/` across 10 units.

### 15. `[MEMORY]` unify_common_struct · `Context::system`

Allocated unified `Context.system` (`WordBuf::new(178)`) for `COMMON /SYSTEM/` across 979 units.

### 16. `[MEMORY]` unify_common_struct · `Context::ud300c`

Allocated unified `Context.ud300c` (`WordBuf::new(8429)`) for `COMMON /UD300C/` across 10 units.

### 17. `[MEMORY]` unify_common_struct · `Context::ud3prt`

Allocated unified `Context.ud3prt` (`WordBuf::new(16)`) for `COMMON /UD3PRT/` across 9 units.

### 18. `[MEMORY]` unify_common_struct · `Context::upage`

Allocated unified `Context.upage` (`WordBuf::new(16)`) for `COMMON /UPAGE/` across 2 units.

### 19. `[MEMORY]` unify_common_struct · `Context::xfiat`

Allocated unified `Context.xfiat` (`WordBuf::new(1103)`) for `COMMON /XFIAT/` across 34 units.

### 20. `[MEMORY]` unify_common_struct · `Context::xfist`

Allocated unified `Context.xfist` (`WordBuf::new(114)`) for `COMMON /XFIST/` across 35 units.

### 21. `[MEMORY]` unify_common_struct · `Context::xlink`

Allocated unified `Context.xlink` (`WordBuf::new(222)`) for `COMMON /XLINK/` across 6 units.

### 22. `[MEMORY]` unify_common_struct · `Context::zzzzzz`

Allocated unified `Context.zzzzzz` (`WordBuf::new(14000000)`) for `COMMON /ZZZZZZ/` across 766 units.

### 23. `[MEMORY]` block_data_init · `Context::new`

Lowered `BLOCK DATA GPTABD` (1937 initialized words) into `Context::new()`.

### 24. `[MEMORY]` block_data_init · `Context::new`

Lowered `BLOCK DATA SEMDBD` (1649 initialized words) into `Context::new()`.

### 25. `[ANALYZE]` select_unit · `a42a8`

Inspecting `vendor/nastran95/mis/a42a8.f`. Selecting `A42A8` next because it has no unresolved callees — clean leaf boundary. It accesses COMMON blocks `/SYSTEM/`.

### 26. `[MEMORY]` common_binding

Bound `COMMON /SYSTEM/` (DUMMY, NCPW; 178 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 27. `[CFG]` strategy_state_machine

Control flow (0 GO TOs, 7 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 28. `[ORACLE]` synthesize_driver · `a42a8`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/a42a8.f` and matching Rust parity test.

### 29. `[ORACLE]` golden_captured

Compiled and ran Fortran parity driver `parity/drivers/a42a8.f` against the pinned gfortran oracle. Captured golden `parity/golden/a42a8.txt` (sha256: `d7cd68e90d3962af`).

```text
gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -fallow-argument-mismatch -Ivendor/nastran95/mis -Ivendor/nastran95/mds -Ivendor/nastran95/bd -o /tmp/rusty_oracle_drv parity/drivers/a42a8.f vendor/nastran95/mis/a42a8.f && timeout 30 /tmp/rusty_oracle_drv
```

### 30. `[ANALYZE]` select_unit · `k2b`

Inspecting `vendor/nastran95/mds/k2b.f`. `K2B` is a leaf routine with zero external calls, so it can be ported and verified in complete isolation. It touches no COMMON blocks.

### 31. `[MEMORY]` equivalence_lowered

Lowered 1 local `EQUIVALENCE` group(s) (3 aliased symbols) to zero-`unsafe` `WordBuf` storage.

### 32. `[CFG]` strategy_state_machine

Control flow (2 GO TOs, 3 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 33. `[ORACLE]` synthesize_driver · `k2b`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/k2b.f` and matching Rust parity test.

### 34. `[ORACLE]` golden_captured

Compiled and ran Fortran parity driver `parity/drivers/k2b.f` against the pinned gfortran oracle. Captured golden `parity/golden/k2b.txt` (sha256: `aa55272f516ede55`).

```text
gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -fallow-argument-mismatch -Ivendor/nastran95/mds -Ivendor/nastran95/mis -Ivendor/nastran95/bd -o /tmp/rusty_oracle_drv parity/drivers/k2b.f vendor/nastran95/mds/k2b.f && timeout 30 /tmp/rusty_oracle_drv
```

### 35. `[ANALYZE]` select_unit · `khrbcd`

Inspecting `vendor/nastran95/mds/khrbcd.f`. Selecting `KHRBCD` next because it has no unresolved callees — clean leaf boundary. It touches no COMMON blocks.

### 36. `[MEMORY]` equivalence_lowered

Lowered 1 local `EQUIVALENCE` group(s) (5 aliased symbols) to zero-`unsafe` `WordBuf` storage.

### 37. `[CFG]` strategy_state_machine

Control flow (0 GO TOs, 5 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 38. `[CFG]` lift_do_loop · Fortran L33

Lifted Fortran `DO 10 I = 1, 20, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 39. `[CFG]` lift_do_loop · Fortran L43

Lifted Fortran `DO 20 I = 1, 25, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 40. `[CFG]` lift_do_loop · Fortran L72

Lifted Fortran `DO 30 I = 1, 20, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 41. `[CFG]` lift_do_loop · Fortran L82

Lifted Fortran `DO 40 I = 1, 18, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 42. `[ORACLE]` synthesize_driver · `khrbcd`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/khrbcd.f` and matching Rust parity test.

### 43. `[ORACLE]` golden_captured

Compiled and ran Fortran parity driver `parity/drivers/khrbcd.f` against the pinned gfortran oracle. Captured golden `parity/golden/khrbcd.txt` (sha256: `7cfb803f33740d16`).

```text
gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -fallow-argument-mismatch -Ivendor/nastran95/mds -Ivendor/nastran95/mis -Ivendor/nastran95/bd -o /tmp/rusty_oracle_drv parity/drivers/khrbcd.f vendor/nastran95/mds/khrbcd.f && timeout 30 /tmp/rusty_oracle_drv
```

### 44. `[ANALYZE]` select_unit · `numtyp`

Inspecting `vendor/nastran95/mds/numtyp.f`. `NUMTYP` is a leaf routine with zero external calls, so it can be ported and verified in complete isolation. It touches no COMMON blocks.

### 45. `[MEMORY]` equivalence_lowered

Lowered 1 local `EQUIVALENCE` group(s) (2 aliased symbols) to zero-`unsafe` `WordBuf` storage.

### 46. `[CFG]` strategy_state_machine

Control flow (11 GO TOs, 5 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 47. `[CFG]` lift_do_loop · Fortran L25

Lifted Fortran `DO 100 I = 1, 4, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 48. `[ORACLE]` synthesize_driver · `numtyp`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/numtyp.f` and matching Rust parity test.

### 49. `[ORACLE]` golden_captured

Compiled and ran Fortran parity driver `parity/drivers/numtyp.f` against the pinned gfortran oracle. Captured golden `parity/golden/numtyp.txt` (sha256: `0e7278e219b1f378`).

```text
gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -fallow-argument-mismatch -Ivendor/nastran95/mds -Ivendor/nastran95/mis -Ivendor/nastran95/bd -o /tmp/rusty_oracle_drv parity/drivers/numtyp.f vendor/nastran95/mds/numtyp.f && timeout 30 /tmp/rusty_oracle_drv
```

### 50. `[ANALYZE]` select_unit · `sswtch`

Inspecting `vendor/nastran95/mis/sswtch.f`. Selecting `SSWTCH` next because it has no unresolved callees — clean leaf boundary. It accesses COMMON blocks `/SEM/`, `/SYSTEM/`, `/XLINK/`.

### 51. `[MEMORY]` hollerith_pack · Fortran L32 · `renter`

Detected Hollerith constant `4HREEN` for `RENTER`. Packed as little-endian A4 `i32` (`0x4E454552`) to match the gfortran oracle.

### 52. `[MEMORY]` common_binding

Bound `COMMON /SYSTEM/` (XSYS, SWITCH; 178 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 53. `[MEMORY]` common_binding

Bound `COMMON /XLINK/` (LXLINK, MAXLNK; 222 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 54. `[MEMORY]` common_binding

Bound `COMMON /SEM/` (DUMMY, NS; 33 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 55. `[CFG]` strategy_state_machine

Control flow (5 GO TOs, 4 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 56. `[CFG]` lift_do_loop · Fortran L59

Lifted Fortran `DO 20 I = 1, MAXLNK, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 57. `[ORACLE]` synthesize_driver · `sswtch`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/sswtch.f` and matching Rust parity test.

### 58. `[ORACLE]` golden_captured

Compiled and ran Fortran parity driver `parity/drivers/sswtch.f` against the pinned gfortran oracle. Captured golden `parity/golden/sswtch.txt` (sha256: `8220d8fafec9157d`).

```text
gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -fallow-argument-mismatch -Ivendor/nastran95/mis -Ivendor/nastran95/mds -Ivendor/nastran95/bd -o /tmp/rusty_oracle_drv parity/drivers/sswtch.f vendor/nastran95/mis/sswtch.f vendor/nastran95/mds/mapfns.f && timeout 30 /tmp/rusty_oracle_drv
```

### 59. `[ANALYZE]` select_unit · `dbmalb`

Inspecting `vendor/nastran95/mds/dbmalb.f`. Selecting `DBMALB` next because it has no unresolved callees — clean leaf boundary. It accesses COMMON blocks `/DBM/`, `/DSDEVC/`, `/DSIO/`, `/DSNAME/`, `/FCB/`, `/ZZZZZZ/`.

### 60. `[MEMORY]` common_binding

Bound `COMMON /DSIO/` (IEOR, IOERR, IPRVOP, IRETRN, IRWORD, IDATAD, IDSN, LCW, LWORDS, MASKH1, MASKH2, MASKE1, MASKE2, MASKE3, MASKE4, MAXDSN, NWORDS, NBUFF, IOBLK, NBFZ, NLR, MASKQ1, MASKQ2, MASKQ3, MASKQ4, IDSX, IDSP, IDSC, IDSRH, IDSRT, IDSSB, IDSSE, IDSCH, IDSCT, IDSSH, IDSST, IDSSD, IDSEB, IDSEF, IBLOCK, LASNAM, MCBMAS, MULQ1, MULQ2, MULQ3, LHALF, LENDSP, LENWPB, NWRDEL; 52 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 61. `[MEMORY]` common_binding

Bound `COMMON /DSNAME/` (MDSNAM; 1780 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 62. `[MEMORY]` common_binding

Bound `COMMON /DSDEVC/` (NUMDEV, DEV; 11 words). Layout is consistent across the corpus, so it maps directly to typed slice/struct parameters.

### 63. `[MEMORY]` common_binding

Bound `COMMON /DBM/` (IDBBAS, IDBFRE, IDBDIR, INDBAS, INDCLR, INDCBP, NBLOCK, LENALC, IOCODE, IFILEX, NAME, MAXALC, MAXBLK, MAXDSK, IDBLEN, IDBADR, IBASBF, INDDIR, NUMOPN, NUMCLS, NUMWRI, NUMREA, LENOPC; 23 words). Layout is consistent across the corpus, so it maps directly to typed slice/struct parameters.

### 64. `[MEMORY]` common_binding

Bound `COMMON /FCB/` (FCB; 17 words). Layout is consistent across the corpus, so it maps directly to typed slice/struct parameters.

### 65. `[MEMORY]` common_binding

Bound `COMMON /ZZZZZZ/` (MEM; 14000000 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 66. `[CFG]` strategy_state_machine

Control flow (20 GO TOs, 12 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 67. `[ORACLE]` synthesize_driver · `dbmalb`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/dbmalb.f` and matching Rust parity test.

### 68. `[ORACLE]` golden_captured

Compiled and ran Fortran parity driver `parity/drivers/dbmalb.f` against the pinned gfortran oracle. Captured golden `parity/golden/dbmalb.txt` (sha256: `d3ce3b102661cd26`).

```text
gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -fallow-argument-mismatch -Ivendor/nastran95/mds -Ivendor/nastran95/mis -Ivendor/nastran95/bd -o /tmp/rusty_oracle_drv parity/drivers/dbmalb.f vendor/nastran95/mds/dbmalb.f && timeout 30 /tmp/rusty_oracle_drv
```

### 69. `[VERIFY]` parity_exact

Rust parity test `nastran-core` passed with 0 bytes differing against `(suite)` (0 bytes verified).
