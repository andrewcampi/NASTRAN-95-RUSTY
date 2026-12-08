# Rusty Feature Trace: `wave-032`

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T20:27:20Z`
- **Steps**: 71

## Reasoning Log

### 1. `[GIT]` branch_created

Created feature branch `etch/feature-wave-032` from `main`.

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

### 25. `[MEMORY]` unify_common_struct · `Context::sfact`

Allocated unified `Context.sfact` (`WordBuf::new(38)`) for `COMMON /SFACT/` across 32 units.

### 26. `[MEMORY]` unify_common_struct · `Context::smcomx`

Allocated unified `Context.smcomx` (`WordBuf::new(81)`) for `COMMON /SMCOMX/` across 14 units.

### 27. `[MEMORY]` unify_common_struct · `Context::smcomy`

Allocated unified `Context.smcomy` (`WordBuf::new(16)`) for `COMMON /SMCOMY/` across 14 units.

### 28. `[MEMORY]` unify_common_struct · `Context::sturmx`

Allocated unified `Context.sturmx` (`WordBuf::new(16)`) for `COMMON /STURMX/` across 20 units.

### 29. `[MEMORY]` unify_common_struct · `Context::system`

Allocated unified `Context.system` (`WordBuf::new(178)`) for `COMMON /SYSTEM/` across 979 units.

### 30. `[MEMORY]` unify_common_struct · `Context::ud300c`

Allocated unified `Context.ud300c` (`WordBuf::new(8429)`) for `COMMON /UD300C/` across 10 units.

### 31. `[MEMORY]` unify_common_struct · `Context::ud3prt`

Allocated unified `Context.ud3prt` (`WordBuf::new(16)`) for `COMMON /UD3PRT/` across 9 units.

### 32. `[MEMORY]` unify_common_struct · `Context::unpakx`

Allocated unified `Context.unpakx` (`WordBuf::new(16)`) for `COMMON /UNPAKX/` across 209 units.

### 33. `[MEMORY]` unify_common_struct · `Context::upage`

Allocated unified `Context.upage` (`WordBuf::new(16)`) for `COMMON /UPAGE/` across 2 units.

### 34. `[MEMORY]` unify_common_struct · `Context::xfiat`

Allocated unified `Context.xfiat` (`WordBuf::new(1103)`) for `COMMON /XFIAT/` across 34 units.

### 35. `[MEMORY]` unify_common_struct · `Context::xfist`

Allocated unified `Context.xfist` (`WordBuf::new(114)`) for `COMMON /XFIST/` across 35 units.

### 36. `[MEMORY]` unify_common_struct · `Context::xlink`

Allocated unified `Context.xlink` (`WordBuf::new(222)`) for `COMMON /XLINK/` across 6 units.

### 37. `[MEMORY]` unify_common_struct · `Context::xmssg`

Allocated unified `Context.xmssg` (`WordBuf::new(43)`) for `COMMON /XMSSG/` across 478 units.

### 38. `[MEMORY]` unify_common_struct · `Context::xxfiat`

Allocated unified `Context.xxfiat` (`WordBuf::new(24)`) for `COMMON /XXFIAT/` across 8 units.

### 39. `[MEMORY]` unify_common_struct · `Context::zblpkx`

Allocated unified `Context.zblpkx` (`WordBuf::new(16)`) for `COMMON /ZBLPKX/` across 71 units.

### 40. `[MEMORY]` unify_common_struct · `Context::zntpkx`

Allocated unified `Context.zntpkx` (`WordBuf::new(16)`) for `COMMON /ZNTPKX/` across 72 units.

### 41. `[MEMORY]` unify_common_struct · `Context::zzzzzz`

Allocated unified `Context.zzzzzz` (`WordBuf::new(14000000)`) for `COMMON /ZZZZZZ/` across 766 units.

### 42. `[MEMORY]` block_data_init · `Context::new`

Lowered `BLOCK DATA GPTABD` (1937 initialized words) into `Context::new()`.

### 43. `[MEMORY]` block_data_init · `Context::new`

Lowered `BLOCK DATA SEMDBD` (2345 initialized words) into `Context::new()`.

### 44. `[ANALYZE]` select_unit · `angtrs`

Inspecting `vendor/nastran95/mis/angtrs.f`. Selecting `ANGTRS` next because it has no unresolved callees — clean leaf boundary. It touches no COMMON blocks.

### 45. `[CFG]` strategy_state_machine

Control flow (2 GO TOs, 2 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 46. `[CFG]` lift_do_loop · Fortran L14

Lifted Fortran `DO 10 I = 1, 9, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 47. `[CFG]` lift_do_loop · Fortran L33

Lifted Fortran `DO 20 I = 1, 9, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 48. `[ORACLE]` synthesize_driver · `angtrs`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/angtrs.f` and matching Rust parity test.

### 49. `[ORACLE]` golden_captured

Compiled and ran Fortran parity driver `parity/drivers/angtrs.f` against the pinned gfortran oracle. Captured golden `parity/golden/angtrs.txt` (sha256: `85f22c0a508e9dd1`).

```text
gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -fallow-argument-mismatch -Ivendor/nastran95/mis -Ivendor/nastran95/mds -Ivendor/nastran95/bd -o /tmp/rusty_oracle_drv parity/drivers/angtrs.f vendor/nastran95/mis/angtrs.f && timeout 30 /tmp/rusty_oracle_drv
```

### 50. `[ANALYZE]` select_unit · `krshft`

Inspecting `vendor/nastran95/mis/krshft.f`. Selecting `KRSHFT` next because it has no unresolved callees — clean leaf boundary. It accesses COMMON blocks `/MACHIN/`, `/SYSTEM/`.

### 51. `[MEMORY]` common_binding

Bound `COMMON /MACHIN/` (MAC, LQRO; 6 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 52. `[MEMORY]` common_binding

Bound `COMMON /SYSTEM/` (DUMMY, NBPC; 178 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 53. `[CFG]` strategy_state_machine

Control flow (2 GO TOs, 3 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 54. `[ORACLE]` synthesize_driver · `krshft`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/krshft.f` and matching Rust parity test.

### 55. `[ORACLE]` golden_captured

Compiled and ran Fortran parity driver `parity/drivers/krshft.f` against the pinned gfortran oracle. Captured golden `parity/golden/krshft.txt` (sha256: `a24708b019ce11a7`).

```text
gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -fallow-argument-mismatch -Ivendor/nastran95/mis -Ivendor/nastran95/mds -Ivendor/nastran95/bd -o /tmp/rusty_oracle_drv parity/drivers/krshft.f vendor/nastran95/mis/krshft.f vendor/nastran95/mds/mapfns.f && timeout 30 /tmp/rusty_oracle_drv
```

### 56. `[ANALYZE]` select_unit · `redu`

Inspecting `vendor/nastran95/mis/redu.f`. `REDU` is a leaf routine with zero external calls, so it can be ported and verified in complete isolation. It accesses COMMON blocks `/SYSTEM/`, `/XMSSG/`.

### 57. `[MEMORY]` hollerith_pack · Fortran L9 · `name`

Detected Hollerith constant `4HNAME` for `NAME`. Packed as little-endian A4 `i32` (`0x454D414E`) to match the gfortran oracle.

### 58. `[MEMORY]` hollerith_pack · Fortran L9 · `eqs`

Detected Hollerith constant `4H=` for `EQS`. Packed as little-endian A4 `i32` (`0x2020203D`) to match the gfortran oracle.

### 59. `[MEMORY]` hollerith_pack · Fortran L9 · `blank`

Detected Hollerith constant `4H` for `BLANK`. Packed as little-endian A4 `i32` (`0x20202020`) to match the gfortran oracle.

### 60. `[MEMORY]` common_binding

Bound `COMMON /XMSSG/` (UFM; 43 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 61. `[MEMORY]` common_binding

Bound `COMMON /SYSTEM/` (IBUF, IOUT; 178 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 62. `[CFG]` strategy_state_machine

Control flow (13 GO TOs, 10 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 63. `[CFG]` lift_do_loop · Fortran L13

Lifted Fortran `DO 10 I = 1, 6, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 64. `[CFG]` lift_do_loop · Fortran L17

Lifted Fortran `DO 20 I = 1, 2, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 65. `[CFG]` lift_do_loop · Fortran L20

Lifted Fortran `DO 30 I = 3, 6, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 66. `[CFG]` lift_do_loop · Fortran L37

Lifted Fortran `DO 40 I = 1, NX, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 67. `[CFG]` lift_do_loop · Fortran L47

Lifted Fortran `DO 38 J = 1, 3, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 68. `[CFG]` lift_do_loop · Fortran L59

Lifted Fortran `DO 70 I = 1, NAS, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 69. `[ORACLE]` synthesize_driver · `redu`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/redu.f` and matching Rust parity test.

### 70. `[ORACLE]` golden_captured

Compiled and ran Fortran parity driver `parity/drivers/redu.f` against the pinned gfortran oracle. Captured golden `parity/golden/redu.txt` (sha256: `94f1c1de7d04adfb`).

```text
gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -fallow-argument-mismatch -Ivendor/nastran95/mis -Ivendor/nastran95/mds -Ivendor/nastran95/bd -o /tmp/rusty_oracle_drv parity/drivers/redu.f vendor/nastran95/mis/redu.f && timeout 30 /tmp/rusty_oracle_drv
```

### 71. `[VERIFY]` parity_exact

Rust parity test `nastran-core` passed with 0 bytes differing against `(suite)` (0 bytes verified).
