# Rusty Feature Trace: `wave-024`

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T20:04:51Z`
- **Steps**: 83

## Reasoning Log

### 1. `[GIT]` branch_created

Created feature branch `etch/feature-wave-024` from `main`.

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

### 36. `[ANALYZE]` select_unit · `algpb`

Inspecting `vendor/nastran95/mis/algpb.f`. `ALGPB` calls `NUMTYP`, all of which are already resolved in the port graph. It touches no COMMON blocks.

### 37. `[CFG]` strategy_structured

Control flow (0 GO TOs, 0 labels) is cleanly reducible. Lifted directly to structured Rust `if`/`while`/`loop` with zero state-machine boilerplate.

### 38. `[ORACLE]` synthesize_driver · `algpb`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/algpb.f` and matching Rust parity test.

### 39. `[ORACLE]` golden_captured

Compiled and ran Fortran parity driver `parity/drivers/algpb.f` against the pinned gfortran oracle. Captured golden `parity/golden/algpb.txt` (sha256: `d7e7c45406268ddf`).

```text
gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -fallow-argument-mismatch -Ivendor/nastran95/mis -Ivendor/nastran95/mds -Ivendor/nastran95/bd -o /tmp/rusty_oracle_drv parity/drivers/algpb.f vendor/nastran95/mis/algpb.f vendor/nastran95/mds/numtyp.f && timeout 30 /tmp/rusty_oracle_drv
```

### 40. `[ANALYZE]` select_unit · `allmat`

Inspecting `vendor/nastran95/mis/allmat.f`. Selecting `ALLMAT` next because it has no unresolved callees — clean leaf boundary. It touches no COMMON blocks.

### 41. `[CFG]` strategy_state_machine

Control flow (35 GO TOs, 30 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 42. `[CFG]` lift_do_loop · Fortran L47

Lifted Fortran `DO 15 R = 1, NM2, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 43. `[CFG]` lift_do_loop · Fortran L52

Lifted Fortran `DO 5 I = RP1, N, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 44. `[CFG]` lift_do_loop · Fortran L61

Lifted Fortran `DO 6 I = R, N, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 45. `[CFG]` lift_do_loop · Fortran L65

Lifted Fortran `DO 7 I = 1, N, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 46. `[CFG]` lift_do_loop · Fortran L69

Lifted Fortran `DO 9 I = RP2, N, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 47. `[CFG]` lift_do_loop · Fortran L72

Lifted Fortran `DO 11 I = 1, RP1, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 48. `[CFG]` lift_do_loop · Fortran L74

Lifted Fortran `DO 10 J = RP2, N, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 49. `[CFG]` lift_do_loop · Fortran L77

Lifted Fortran `DO 13 I = RP2, N, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 50. `[CFG]` lift_do_loop · Fortran L79

Lifted Fortran `DO 12 J = RP2, N, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 51. `[CFG]` lift_do_loop · Fortran L82

Lifted Fortran `DO 14 I = RP2, N, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 52. `[CFG]` lift_do_loop · Fortran L83

Lifted Fortran `DO 14 J = RP2, N, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 53. `[CFG]` lift_do_loop · Fortran L90

Lifted Fortran `DO 16 I = 1, N, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 54. `[CFG]` lift_do_loop · Fortran L92

Lifted Fortran `DO 18 I = 2, N, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 55. `[CFG]` lift_do_loop · Fortran L95

Lifted Fortran `DO 17 J = IM1, N, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 56. `[CFG]` lift_do_loop · Fortran L100

Lifted Fortran `DO 19 I = 1, N, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 57. `[CFG]` lift_do_loop · Fortran L101

Lifted Fortran `DO 19 J = 1, N, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 58. `[CFG]` lift_do_loop · Fortran L143

Lifted Fortran `DO 31 I = 1, N, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 59. `[CFG]` lift_do_loop · Fortran L154

Lifted Fortran `DO 36 R = 1, NM1, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 60. `[CFG]` lift_do_loop · Fortran L162

Lifted Fortran `DO 33 I = INDEX, N, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 61. `[CFG]` lift_do_loop · Fortran L168

Lifted Fortran `DO 34 I = 1, R, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 62. `[CFG]` lift_do_loop · Fortran L173

Lifted Fortran `DO 35 I = RP1, INDEX, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 63. `[CFG]` lift_do_loop · Fortran L192

Lifted Fortran `DO 56 L = 1, NCAL, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 64. `[CFG]` lift_do_loop · Fortran L193

Lifted Fortran `DO 40 I = 1, N, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 65. `[CFG]` lift_do_loop · Fortran L194

Lifted Fortran `DO 39 J = 1, N, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 66. `[CFG]` lift_do_loop · Fortran L197

Lifted Fortran `DO 44 I = 1, NM1, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 67. `[CFG]` lift_do_loop · Fortran L203

Lifted Fortran `DO 41 J = I, N, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 68. `[CFG]` lift_do_loop · Fortran L209

Lifted Fortran `DO 43 J = IP1, N, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 69. `[CFG]` lift_do_loop · Fortran L212

Lifted Fortran `DO 45 I = 1, N, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 70. `[CFG]` lift_do_loop · Fortran L217

Lifted Fortran `DO 48 I = 1, NM1, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 71. `[CFG]` lift_do_loop · Fortran L219

Lifted Fortran `DO 47 J = K, NM1, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 72. `[CFG]` lift_do_loop · Fortran L224

Lifted Fortran `DO 49 I = 1, N, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 73. `[CFG]` lift_do_loop · Fortran L227

Lifted Fortran `DO 50 I = 1, N, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 74. `[CFG]` lift_do_loop · Fortran L230

Lifted Fortran `DO 51 I = 1, NM1, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 75. `[CFG]` lift_do_loop · Fortran L240

Lifted Fortran `DO 54 I = 1, NM2, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 76. `[CFG]` lift_do_loop · Fortran L243

Lifted Fortran `DO 53 J = NI1, N, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 77. `[CFG]` lift_do_loop · Fortran L249

Lifted Fortran `DO 56 I = 1, N, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 78. `[CFG]` lift_do_loop · Fortran L251

Lifted Fortran `DO 61 J = 1, NCAL, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 79. `[CFG]` lift_do_loop · Fortran L253

Lifted Fortran `DO 58 I = 1, N, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 80. `[CFG]` lift_do_loop · Fortran L260

Lifted Fortran `DO 60 I = 1, N, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 81. `[ORACLE]` synthesize_driver · `allmat`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/allmat.f` and matching Rust parity test.

### 82. `[ORACLE]` golden_captured

Compiled and ran Fortran parity driver `parity/drivers/allmat.f` against the pinned gfortran oracle. Captured golden `parity/golden/allmat.txt` (sha256: `6adab30aec643508`).

```text
gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -fallow-argument-mismatch -Ivendor/nastran95/mis -Ivendor/nastran95/mds -Ivendor/nastran95/bd -o /tmp/rusty_oracle_drv parity/drivers/allmat.f vendor/nastran95/mis/allmat.f && timeout 30 /tmp/rusty_oracle_drv
```

### 83. `[VERIFY]` parity_exact

Rust parity test `nastran-core` passed with 0 bytes differing against `(suite)` (0 bytes verified).
