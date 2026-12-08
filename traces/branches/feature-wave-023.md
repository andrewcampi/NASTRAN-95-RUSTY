# Rusty Feature Trace: `wave-023`

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T20:02:29Z`
- **Steps**: 79

## Reasoning Log

### 1. `[GIT]` branch_created

Created feature branch `etch/feature-wave-023` from `main`.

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

### 36. `[ANALYZE]` select_unit · `alg16`

Inspecting `vendor/nastran95/mis/alg16.f`. `ALG16` is a leaf routine with zero external calls, so it can be ported and verified in complete isolation. It touches no COMMON blocks.

### 37. `[MEMORY]` hollerith_pack · Fortran L7 · `symbol`

Detected Hollerith constant `1H*` for `SYMBOL`. Packed as little-endian A4 `i32` (`0x2020202A`) to match the gfortran oracle.

### 38. `[MEMORY]` hollerith_pack · Fortran L7 · `dash`

Detected Hollerith constant `1H-` for `DASH`. Packed as little-endian A4 `i32` (`0x2020202D`) to match the gfortran oracle.

### 39. `[MEMORY]` hollerith_pack · Fortran L7 · `cross`

Detected Hollerith constant `1H+` for `CROSS`. Packed as little-endian A4 `i32` (`0x2020202B`) to match the gfortran oracle.

### 40. `[MEMORY]` hollerith_pack · Fortran L7 · `blank`

Detected Hollerith constant `1H` for `BLANK`. Packed as little-endian A4 `i32` (`0x20202020`) to match the gfortran oracle.

### 41. `[MEMORY]` hollerith_pack · Fortran L7 · `xi`

Detected Hollerith constant `1HI` for `XI`. Packed as little-endian A4 `i32` (`0x20202049`) to match the gfortran oracle.

### 42. `[CFG]` strategy_state_machine

Control flow (10 GO TOs, 8 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 43. `[CFG]` lift_do_loop · Fortran L13

Lifted Fortran `DO 10 I = 1, IX, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 44. `[CFG]` lift_do_loop · Fortran L52

Lifted Fortran `DO 140 KLINE = 1, 55, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 45. `[CFG]` lift_do_loop · Fortran L54

Lifted Fortran `DO 30 L = 2, 120, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 46. `[CFG]` lift_do_loop · Fortran L64

Lifted Fortran `DO 60 L = 2, 120, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 47. `[CFG]` lift_do_loop · Fortran L68

Lifted Fortran `DO 70 L = 11, 111, 10` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 48. `[CFG]` lift_do_loop · Fortran L71

Lifted Fortran `DO 100 I = 1, IX, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 49. `[CFG]` lift_do_loop · Fortran L91

Lifted Fortran `DO 150 I = 2, 13, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 50. `[ORACLE]` synthesize_driver · `alg16`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/alg16.f` and matching Rust parity test.

### 51. `[ORACLE]` golden_captured

Compiled and ran Fortran parity driver `parity/drivers/alg16.f` against the pinned gfortran oracle. Captured golden `parity/golden/alg16.txt` (sha256: `c06bd25cd517a133`).

```text
gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -fallow-argument-mismatch -Ivendor/nastran95/mis -Ivendor/nastran95/mds -Ivendor/nastran95/bd -o /tmp/rusty_oracle_drv parity/drivers/alg16.f vendor/nastran95/mis/alg16.f && timeout 30 /tmp/rusty_oracle_drv
```

### 52. `[ANALYZE]` select_unit · `alg06`

Inspecting `vendor/nastran95/mis/alg06.f`. `ALG06` calls `ALG01`, `ALG30`, `ALG4`, `ALG5`, all of which are already resolved in the port graph. It touches no COMMON blocks.

### 53. `[MEMORY]` equivalence_lowered

Lowered 1 local `EQUIVALENCE` group(s) (2 aliased symbols) to zero-`unsafe` `WordBuf` storage.

### 54. `[CFG]` strategy_state_machine

Control flow (13 GO TOs, 10 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 55. `[CFG]` lift_do_loop · Fortran L12

Lifted Fortran `DO 50 J = 1, NSTRMS, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 56. `[CFG]` lift_do_loop · Fortran L19

Lifted Fortran `DO 60 J = 1, NSTRMS, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 57. `[CFG]` lift_do_loop · Fortran L23

Lifted Fortran `DO 70 J = 2, 150, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 58. `[CFG]` lift_do_loop · Fortran L26

Lifted Fortran `DO 80 J = 1, NSTRMS, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 59. `[CFG]` lift_do_loop · Fortran L30

Lifted Fortran `DO 90 J = 1, NSTRMS, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 60. `[CFG]` lift_do_loop · Fortran L38

Lifted Fortran `DO 100 J = 1, NSTRMS, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 61. `[CFG]` lift_do_loop · Fortran L42

Lifted Fortran `DO 110 J = 2, NTUB, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 62. `[CFG]` lift_do_loop · Fortran L44

Lifted Fortran `DO 270 J = 1, NSTRMS, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 63. `[CFG]` lift_arith_if · Fortran L46

Line 46 `IF (DR) 130,120,200`: 3-way branch to L130/L120/L200

### 64. `[CFG]` lift_do_loop · Fortran L51

Lifted Fortran `DO 140 JJ = 2, J, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 65. `[CFG]` lift_do_loop · Fortran L57

Lifted Fortran `DO 170 JJ = JJJ, J, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 66. `[CFG]` lift_do_loop · Fortran L62

Lifted Fortran `DO 190 JJ = 1, J, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 67. `[CFG]` lift_do_loop · Fortran L67

Lifted Fortran `DO 210 JJ = J, NSTRMS, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 68. `[CFG]` lift_do_loop · Fortran L72

Lifted Fortran `DO 240 JJJ = J, JJ, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 69. `[CFG]` lift_do_loop · Fortran L77

Lifted Fortran `DO 260 JJ = J, NSTRMS, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 70. `[CFG]` lift_do_loop · Fortran L82

Lifted Fortran `DO 280 LL = 1, 150, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 71. `[CFG]` lift_do_loop · Fortran L84

Lifted Fortran `DO 290 L = 2, 9, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 72. `[CFG]` lift_do_loop · Fortran L86

Lifted Fortran `DO 290 LL = 1, 150, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 73. `[CFG]` lift_do_loop · Fortran L88

Lifted Fortran `DO 330 L = 1, 9, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 74. `[CFG]` lift_do_loop · Fortran L89

Lifted Fortran `DO 320 J = L, 9, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 75. `[CFG]` lift_do_loop · Fortran L92

Lifted Fortran `DO 300 LL = 1, 150, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 76. `[CFG]` lift_do_loop · Fortran L99

Lifted Fortran `DO 340 J = 1, NSTRMS, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 77. `[ORACLE]` synthesize_driver · `alg06`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/alg06.f` and matching Rust parity test.

### 78. `[ORACLE]` golden_captured

Compiled and ran Fortran parity driver `parity/drivers/alg06.f` against the pinned gfortran oracle. Captured golden `parity/golden/alg06.txt` (sha256: `e534d74d3f6e7cd3`).

```text
gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -fallow-argument-mismatch -Ivendor/nastran95/mis -Ivendor/nastran95/mds -Ivendor/nastran95/bd -o /tmp/rusty_oracle_drv parity/drivers/alg06.f vendor/nastran95/mis/alg06.f vendor/nastran95/mis/alg5.f vendor/nastran95/mis/alg4.f vendor/nastran95/mis/alg30.f vendor/nastran95/mis/alg01.f && timeout 30 /tmp/rusty_oracle_drv
```

### 79. `[VERIFY]` parity_exact

Rust parity test `nastran-core` passed with 0 bytes differing against `(suite)` (0 bytes verified).
