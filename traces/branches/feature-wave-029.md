# Rusty Feature Trace: `wave-029`

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T20:21:34Z`
- **Steps**: 60

## Reasoning Log

### 1. `[GIT]` branch_created

Created feature branch `etch/feature-wave-029` from `main`.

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

### 21. `[MEMORY]` unify_common_struct · `Context::packx`

Allocated unified `Context.packx` (`WordBuf::new(16)`) for `COMMON /PACKX/` across 218 units.

### 22. `[MEMORY]` unify_common_struct · `Context::sem`

Allocated unified `Context.sem` (`WordBuf::new(33)`) for `COMMON /SEM/` across 10 units.

### 23. `[MEMORY]` unify_common_struct · `Context::system`

Allocated unified `Context.system` (`WordBuf::new(178)`) for `COMMON /SYSTEM/` across 979 units.

### 24. `[MEMORY]` unify_common_struct · `Context::ud300c`

Allocated unified `Context.ud300c` (`WordBuf::new(8429)`) for `COMMON /UD300C/` across 10 units.

### 25. `[MEMORY]` unify_common_struct · `Context::ud3prt`

Allocated unified `Context.ud3prt` (`WordBuf::new(16)`) for `COMMON /UD3PRT/` across 9 units.

### 26. `[MEMORY]` unify_common_struct · `Context::unpakx`

Allocated unified `Context.unpakx` (`WordBuf::new(16)`) for `COMMON /UNPAKX/` across 209 units.

### 27. `[MEMORY]` unify_common_struct · `Context::upage`

Allocated unified `Context.upage` (`WordBuf::new(16)`) for `COMMON /UPAGE/` across 2 units.

### 28. `[MEMORY]` unify_common_struct · `Context::xfiat`

Allocated unified `Context.xfiat` (`WordBuf::new(1103)`) for `COMMON /XFIAT/` across 34 units.

### 29. `[MEMORY]` unify_common_struct · `Context::xfist`

Allocated unified `Context.xfist` (`WordBuf::new(114)`) for `COMMON /XFIST/` across 35 units.

### 30. `[MEMORY]` unify_common_struct · `Context::xlink`

Allocated unified `Context.xlink` (`WordBuf::new(222)`) for `COMMON /XLINK/` across 6 units.

### 31. `[MEMORY]` unify_common_struct · `Context::xxfiat`

Allocated unified `Context.xxfiat` (`WordBuf::new(24)`) for `COMMON /XXFIAT/` across 8 units.

### 32. `[MEMORY]` unify_common_struct · `Context::zblpkx`

Allocated unified `Context.zblpkx` (`WordBuf::new(16)`) for `COMMON /ZBLPKX/` across 71 units.

### 33. `[MEMORY]` unify_common_struct · `Context::zntpkx`

Allocated unified `Context.zntpkx` (`WordBuf::new(16)`) for `COMMON /ZNTPKX/` across 72 units.

### 34. `[MEMORY]` unify_common_struct · `Context::zzzzzz`

Allocated unified `Context.zzzzzz` (`WordBuf::new(14000000)`) for `COMMON /ZZZZZZ/` across 766 units.

### 35. `[MEMORY]` block_data_init · `Context::new`

Lowered `BLOCK DATA GPTABD` (1937 initialized words) into `Context::new()`.

### 36. `[MEMORY]` block_data_init · `Context::new`

Lowered `BLOCK DATA SEMDBD` (2315 initialized words) into `Context::new()`.

### 37. `[ANALYZE]` select_unit · `mbplot`

Inspecting `vendor/nastran95/mis/mbplot.f`. Selecting `MBPLOT` next because it has no unresolved callees — clean leaf boundary. It accesses COMMON blocks `/MBOXC/`, `/SYSTEM/`.

### 38. `[MEMORY]` hollerith_pack · Fortran L12 · `blank`

Detected Hollerith constant `1H` for `BLANK`. Packed as little-endian A4 `i32` (`0x20202020`) to match the gfortran oracle.

### 39. `[MEMORY]` hollerith_pack · Fortran L12 · `dia`

Detected Hollerith constant `1H.` for `DIA`. Packed as little-endian A4 `i32` (`0x2020202E`) to match the gfortran oracle.

### 40. `[MEMORY]` hollerith_pack · Fortran L12 · `wg`

Detected Hollerith constant `1HS` for `WG`. Packed as little-endian A4 `i32` (`0x20202053`) to match the gfortran oracle.

### 41. `[MEMORY]` hollerith_pack · Fortran L12 · `fp`

Detected Hollerith constant `1H1` for `FP`. Packed as little-endian A4 `i32` (`0x20202031`) to match the gfortran oracle.

### 42. `[MEMORY]` hollerith_pack · Fortran L12 · `tp`

Detected Hollerith constant `1H2` for `TP`. Packed as little-endian A4 `i32` (`0x20202032`) to match the gfortran oracle.

### 43. `[MEMORY]` hollerith_pack · Fortran L12 · `wk`

Detected Hollerith constant `1H,` for `WK`. Packed as little-endian A4 `i32` (`0x2020202C`) to match the gfortran oracle.

### 44. `[MEMORY]` common_binding

Bound `COMMON /SYSTEM/` (SYS, N6; 178 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 45. `[MEMORY]` common_binding

Bound `COMMON /MBOXC/` (NJJ, CRANK1, CRANK2, CNTRL1, CNTRL2, NBOX, NPTS0, NPTS1, NPTS2, ASYM, GC, CR, MACH, BETA, EK, EKBAR, EKM, BOXL, BOXW, BOXA, NCB, NSB, NSBD, NTOTE, KC, KC1, KC2, KCT, KC1T, KC2T; 30 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 46. `[CFG]` strategy_state_machine

Control flow (19 GO TOs, 12 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 47. `[CFG]` lift_do_loop · Fortran L21

Lifted Fortran `DO 3100 I = 1, NCBMX, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 48. `[CFG]` lift_do_loop · Fortran L22

Lifted Fortran `DO 1900 J = 1, NSBM, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 49. `[ORACLE]` synthesize_driver · `mbplot`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/mbplot.f` and matching Rust parity test.

### 50. `[ORACLE]` golden_captured

Compiled and ran Fortran parity driver `parity/drivers/mbplot.f` against the pinned gfortran oracle. Captured golden `parity/golden/mbplot.txt` (sha256: `0d629eba1c7f6412`).

```text
gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -fallow-argument-mismatch -Ivendor/nastran95/mis -Ivendor/nastran95/mds -Ivendor/nastran95/bd -o /tmp/rusty_oracle_drv parity/drivers/mbplot.f vendor/nastran95/mis/mbplot.f && timeout 30 /tmp/rusty_oracle_drv
```

### 51. `[ANALYZE]` select_unit · `stpbg`

Inspecting `vendor/nastran95/mis/stpbg.f`. Selecting `STPBG` next because it has no unresolved callees — clean leaf boundary. It touches no COMMON blocks.

### 52. `[CFG]` strategy_state_machine

Control flow (1 GO TOs, 1 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 53. `[CFG]` lift_do_loop · Fortran L4

Lifted Fortran `DO 100 N = 1, NS, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 54. `[CFG]` lift_do_loop · Fortran L5

Lifted Fortran `DO 10 I = 1, 4, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 55. `[CFG]` lift_do_loop · Fortran L6

Lifted Fortran `DO 10 J = 1, 4, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 56. `[CFG]` lift_do_loop · Fortran L8

Lifted Fortran `DO 15 I = 1, 4, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 57. `[CFG]` lift_do_loop · Fortran L9

Lifted Fortran `DO 15 J = 1, 3, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 58. `[ORACLE]` synthesize_driver · `stpbg`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/stpbg.f` and matching Rust parity test.

### 59. `[ORACLE]` golden_captured

Compiled and ran Fortran parity driver `parity/drivers/stpbg.f` against the pinned gfortran oracle. Captured golden `parity/golden/stpbg.txt` (sha256: `8b523820f94854a8`).

```text
gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -fallow-argument-mismatch -Ivendor/nastran95/mis -Ivendor/nastran95/mds -Ivendor/nastran95/bd -o /tmp/rusty_oracle_drv parity/drivers/stpbg.f vendor/nastran95/mis/stpbg.f && timeout 30 /tmp/rusty_oracle_drv
```

### 60. `[VERIFY]` parity_exact

Rust parity test `nastran-core` passed with 0 bytes differing against `(suite)` (0 bytes verified).
