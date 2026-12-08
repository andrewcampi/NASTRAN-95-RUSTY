# Rusty Feature Trace: `wave-036`

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T21:21:03Z`
- **Steps**: 70

## Reasoning Log

### 1. `[GIT]` branch_created

Created feature branch `etch/feature-wave-036` from `main`.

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

### 47. `[ANALYZE]` select_unit · `sort`

Inspecting `vendor/nastran95/mis/sort.f`. `SORT` calls `KHRFN1`, all of which are already resolved in the port graph. It accesses COMMON blocks `/MACHIN/`, `/SYSTEM/`, `/TWO/`.

### 48. `[MEMORY]` common_binding

Bound `COMMON /SYSTEM/` (IBUF, NOUT, DM37, NBPW; 178 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 49. `[MEMORY]` common_binding

Bound `COMMON /MACHIN/` (MACH, IJHLF, LQRO; 6 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 50. `[MEMORY]` common_binding

Bound `COMMON /TWO/` (TWO; 33 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 51. `[MEMORY]` equivalence_lowered

Lowered 2 local `EQUIVALENCE` group(s) (4 aliased symbols) to zero-`unsafe` `WordBuf` storage.

### 52. `[CFG]` strategy_state_machine

Control flow (33 GO TOs, 30 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 53. `[CFG]` lift_do_loop · Fortran L116

Lifted Fortran `DO 20 I = 1, NC, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 54. `[CFG]` lift_arith_if · Fortran L138

Line 138 `IF (ZI-ZN) 170,70,150`: 3-way branch to L170/L70/L150

### 55. `[CFG]` lift_arith_if · Fortran L140

Line 140 `IF (Z(KEY+1,I)-Z(KEY+1,N)) 170,170,150`: folded `<= 0` -> L170, `> 0` -> L150

### 56. `[CFG]` lift_arith_if · Fortran L141

Line 141 `IF (RI-RN) 170,170,150`: folded `<= 0` -> L170, `> 0` -> L150

### 57. `[CFG]` lift_arith_if · Fortran L150

Line 150 `IF (KHRFN1(ZERO,4,ZI,1) - KHRFN1(ZERO,4,ZN,1)) 170,110,150`: 3-way branch to L170/L110/L150

### 58. `[CFG]` lift_arith_if · Fortran L153

Line 153 `IF (KHRFN1(ZERO,4,ZI,2) - KHRFN1(ZERO,4,ZN,2)) 170,120,150`: 3-way branch to L170/L120/L150

### 59. `[CFG]` lift_arith_if · Fortran L154

Line 154 `IF (KHRFN1(ZERO,4,ZI,3) - KHRFN1(ZERO,4,ZN,3)) 170,130,150`: 3-way branch to L170/L130/L150

### 60. `[CFG]` lift_arith_if · Fortran L155

Line 155 `IF (KHRFN1(ZERO,4,ZI,4) - KHRFN1(ZERO,4,ZN,4)) 170,140,150`: 3-way branch to L170/L140/L150

### 61. `[CFG]` lift_do_loop · Fortran L161

Lifted Fortran `DO 160 L = 1, NR, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 62. `[CFG]` lift_arith_if · Fortran L168

Line 168 `IF (J-K) 40,40,30`: folded `<= 0` -> L40, `> 0` -> L30

### 63. `[CFG]` lift_do_loop · Fortran L170

Lifted Fortran `DO 190 I = 1, NC, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 64. `[CFG]` lift_do_loop · Fortran L181

Lifted Fortran `DO 210 I = 1, J, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 65. `[CFG]` lift_do_loop · Fortran L184

Lifted Fortran `DO 270 II = 2, NC, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 66. `[CFG]` lift_do_loop · Fortran L191

Lifted Fortran `DO 260 I = 1, NR, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 67. `[CFG]` lift_do_loop · Fortran L194

Lifted Fortran `DO 250 J = JJ, II, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 68. `[ORACLE]` synthesize_driver · `sort`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/sort.f` and matching Rust parity test.

### 69. `[ORACLE]` golden_captured

Compiled and ran Fortran parity driver `parity/drivers/sort.f` against the pinned gfortran oracle. Captured golden `parity/golden/sort.txt` (sha256: `f4858cb34c86c987`).

```text
gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -fallow-argument-mismatch -Ivendor/nastran95/mis -Ivendor/nastran95/mds -Ivendor/nastran95/bd -o /tmp/rusty_oracle_drv parity/drivers/sort.f vendor/nastran95/mis/sort.f vendor/nastran95/mds/khrfn1.f && timeout 30 /tmp/rusty_oracle_drv
```

### 70. `[VERIFY]` parity_exact

Rust parity test `nastran-core` passed with 0 bytes differing against `(suite)` (0 bytes verified).
