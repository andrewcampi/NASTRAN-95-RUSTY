# Rusty Feature Trace: `wave-004`

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T13:44:30Z`
- **Steps**: 78

## Reasoning Log

### 1. `[GIT]` branch_created

Created feature branch `etch/feature-wave-004` from `main`.

### 2. `[MEMORY]` unify_common_struct · `Context::condad`

Allocated unified `Context.condad` (`WordBuf::new(16)`) for `COMMON /CONDAD/` across 29 units.

### 3. `[MEMORY]` unify_common_struct · `Context::condas`

Allocated unified `Context.condas` (`WordBuf::new(16)`) for `COMMON /CONDAS/` across 153 units.

### 4. `[MEMORY]` unify_common_struct · `Context::gas`

Allocated unified `Context.gas` (`WordBuf::new(16)`) for `COMMON /GAS/` across 9 units.

### 5. `[MEMORY]` unify_common_struct · `Context::gpta1`

Allocated unified `Context.gpta1` (`WordBuf::new(2153)`) for `COMMON /GPTA1/` across 55 units.

### 6. `[MEMORY]` unify_common_struct · `Context::system`

Allocated unified `Context.system` (`WordBuf::new(178)`) for `COMMON /SYSTEM/` across 965 units.

### 7. `[MEMORY]` unify_common_struct · `Context::ud3prt`

Allocated unified `Context.ud3prt` (`WordBuf::new(16)`) for `COMMON /UD3PRT/` across 9 units.

### 8. `[MEMORY]` unify_common_struct · `Context::upage`

Allocated unified `Context.upage` (`WordBuf::new(16)`) for `COMMON /UPAGE/` across 2 units.

### 9. `[MEMORY]` unify_common_struct · `Context::xfiat`

Allocated unified `Context.xfiat` (`WordBuf::new(1103)`) for `COMMON /XFIAT/` across 34 units.

### 10. `[MEMORY]` unify_common_struct · `Context::xfist`

Allocated unified `Context.xfist` (`WordBuf::new(114)`) for `COMMON /XFIST/` across 35 units.

### 11. `[MEMORY]` block_data_init · `Context::new`

Lowered `BLOCK DATA GPTABD` (1937 initialized words) into `Context::new()`.

### 12. `[MEMORY]` block_data_init · `Context::new`

Lowered `BLOCK DATA SEMDBD` (1394 initialized words) into `Context::new()`.

### 13. `[ANALYZE]` select_unit · `bint`

Inspecting `vendor/nastran95/mis/bint.f`. Selecting `BINT` next because it has no unresolved callees — clean leaf boundary. It touches no COMMON blocks.

### 14. `[CFG]` strategy_state_machine

Control flow (4 GO TOs, 4 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 15. `[CFG]` lift_do_loop · Fortran L11

Lifted Fortran `DO 100 IT = 1, IW1, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 16. `[CFG]` lift_do_loop · Fortran L23

Lifted Fortran `DO 10 K = 2, IT, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 17. `[ORACLE]` synthesize_driver · `bint`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/bint.f` and matching Rust parity test.

### 18. `[ORACLE]` golden_captured

Compiled and ran Fortran parity driver `parity/drivers/bint.f` against the pinned gfortran oracle. Captured golden `parity/golden/bint.txt` (sha256: `3c98c7b2ff283a4f`).

```text
gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -o /tmp/rusty_oracle_drv parity/drivers/bint.f vendor/nastran95/mis/bint.f && /tmp/rusty_oracle_drv
```

### 19. `[ANALYZE]` select_unit · `f6211`

Inspecting `vendor/nastran95/mis/f6211.f`. Selecting `F6211` next because it has no unresolved callees — clean leaf boundary. It touches no COMMON blocks.

### 20. `[CFG]` strategy_state_machine

Control flow (4 GO TOs, 6 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 21. `[CFG]` lift_arith_if · Fortran L4

Line 4 `IF ((B * XX) ** 2 - A ** 2) 100,1,200`: 3-way branch to L100/L1/L200

### 22. `[ORACLE]` synthesize_driver · `f6211`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/f6211.f` and matching Rust parity test.

### 23. `[ORACLE]` golden_captured

Compiled and ran Fortran parity driver `parity/drivers/f6211.f` against the pinned gfortran oracle. Captured golden `parity/golden/f6211.txt` (sha256: `dd695913cd8ff507`).

```text
gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -o /tmp/rusty_oracle_drv parity/drivers/f6211.f vendor/nastran95/mis/f6211.f && /tmp/rusty_oracle_drv
```

### 24. `[ANALYZE]` select_unit · `f89`

Inspecting `vendor/nastran95/mis/f89.f`. `F89` is a leaf routine with zero external calls, so it can be ported and verified in complete isolation. It touches no COMMON blocks.

### 25. `[CFG]` strategy_state_machine

Control flow (10 GO TOs, 10 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 26. `[CFG]` lift_do_loop · Fortran L49

Lifted Fortran `DO 1010 LFAC = 2, NFAC, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 27. `[ORACLE]` synthesize_driver · `f89`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/f89.f` and matching Rust parity test.

### 28. `[ORACLE]` golden_captured

Compiled and ran Fortran parity driver `parity/drivers/f89.f` against the pinned gfortran oracle. Captured golden `parity/golden/f89.txt` (sha256: `149f28115679ef15`).

```text
gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -o /tmp/rusty_oracle_drv parity/drivers/f89.f vendor/nastran95/mis/f89.f && /tmp/rusty_oracle_drv
```

### 29. `[ANALYZE]` select_unit · `ff100`

Inspecting `vendor/nastran95/mis/ff100.f`. Selecting `FF100` next because it has no unresolved callees — clean leaf boundary. It touches no COMMON blocks.

### 30. `[CFG]` strategy_state_machine

Control flow (9 GO TOs, 9 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 31. `[CFG]` lift_do_loop · Fortran L49

Lifted Fortran `DO 1010 LFAC = 2, NFAC, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 32. `[ORACLE]` synthesize_driver · `ff100`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/ff100.f` and matching Rust parity test.

### 33. `[ORACLE]` golden_captured

Compiled and ran Fortran parity driver `parity/drivers/ff100.f` against the pinned gfortran oracle. Captured golden `parity/golden/ff100.txt` (sha256: `22d92b5d2f44d192`).

```text
gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -o /tmp/rusty_oracle_drv parity/drivers/ff100.f vendor/nastran95/mis/ff100.f && /tmp/rusty_oracle_drv
```

### 34. `[ANALYZE]` select_unit · `alg14`

Inspecting `vendor/nastran95/mis/alg14.f`. `ALG14` is a leaf routine with zero external calls, so it can be ported and verified in complete isolation. It touches no COMMON blocks.

### 35. `[CFG]` strategy_state_machine

Control flow (17 GO TOs, 20 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 36. `[CFG]` lift_arith_if · Fortran L12

Line 12 `IF (NDATA-2) 240,10,70`: 3-way branch to L240/L10/L70

### 37. `[CFG]` lift_arith_if · Fortran L13

Line 13 `IF (NWOT-1) 20,40,20`: 3-way branch to L20/L40/L20

### 38. `[CFG]` lift_do_loop · Fortran L14

Lifted Fortran `DO 30 I = 1, NXY, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 39. `[CFG]` lift_arith_if · Fortran L17

Line 17 `IF (NWOT) 240,240,50`: folded `<= 0` -> L240, `> 0` -> L50

### 40. `[CFG]` lift_do_loop · Fortran L18

Lifted Fortran `DO 60 I = 1, NXY, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 41. `[CFG]` lift_do_loop · Fortran L28

Lifted Fortran `DO 80 I = 2, N, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 42. `[CFG]` lift_do_loop · Fortran L38

Lifted Fortran `DO 90 II = 2, NDATA, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 43. `[CFG]` lift_arith_if · Fortran L43

Line 43 `IF (XIN(I)-XDATA(1)) 190,190,110`: folded `<= 0` -> L190, `> 0` -> L110

### 44. `[CFG]` lift_arith_if · Fortran L44

Line 44 `IF (XIN(I)-XDATA(J+1)) 140,140,120`: folded `<= 0` -> L140, `> 0` -> L120

### 45. `[CFG]` lift_arith_if · Fortran L45

Line 45 `IF (J+1-NDATA) 130,140,140`: folded `< 0` -> L130, `>= 0` -> L140

### 46. `[CFG]` lift_arith_if · Fortran L48

Line 48 `IF (XIN(I)-XDATA(NDATA)) 150,220,220`: folded `< 0` -> L150, `>= 0` -> L220

### 47. `[CFG]` lift_arith_if · Fortran L50

Line 50 `IF (NWOT-1) 160,170,160`: 3-way branch to L160/L170/L160

### 48. `[CFG]` lift_arith_if · Fortran L54

Line 54 `IF (NWOT) 170,180,170`: 3-way branch to L170/L180/L170

### 49. `[CFG]` lift_arith_if · Fortran L58

Line 58 `IF (I-NXY) 100,100,240`: folded `<= 0` -> L100, `> 0` -> L240

### 50. `[CFG]` lift_arith_if · Fortran L61

Line 61 `IF (NWOT-1) 200,210,200`: 3-way branch to L200/L210/L200

### 51. `[CFG]` lift_arith_if · Fortran L63

Line 63 `IF (NWOT) 210,180,210`: 3-way branch to L210/L180/L210

### 52. `[CFG]` lift_arith_if · Fortran L68

Line 68 `IF (NWOT-1) 230,210,230`: 3-way branch to L230/L210/L230

### 53. `[CFG]` lift_arith_if · Fortran L70

Line 70 `IF (NWOT) 210,180,210`: 3-way branch to L210/L180/L210

### 54. `[ORACLE]` synthesize_driver · `alg14`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/alg14.f` and matching Rust parity test.

### 55. `[ORACLE]` golden_captured

Compiled and ran Fortran parity driver `parity/drivers/alg14.f` against the pinned gfortran oracle. Captured golden `parity/golden/alg14.txt` (sha256: `3539b1dd4920e12a`).

```text
gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -o /tmp/rusty_oracle_drv parity/drivers/alg14.f vendor/nastran95/mis/alg14.f && /tmp/rusty_oracle_drv
```

### 56. `[ANALYZE]` select_unit · `alg15`

Inspecting `vendor/nastran95/mis/alg15.f`. Selecting `ALG15` next because it has no unresolved callees — clean leaf boundary. It touches no COMMON blocks.

### 57. `[CFG]` strategy_state_machine

Control flow (27 GO TOs, 34 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 58. `[CFG]` lift_arith_if · Fortran L8

Line 8 `IF (NDATA-1) 10,10,30`: folded `<= 0` -> L10, `> 0` -> L30

### 59. `[CFG]` lift_do_loop · Fortran L9

Lifted Fortran `DO 20 I = 1, NXY, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 60. `[CFG]` lift_arith_if · Fortran L12

Line 12 `IF (NDATA-2) 50,50,40`: folded `<= 0` -> L50, `> 0` -> L40

### 61. `[CFG]` lift_arith_if · Fortran L13

Line 13 `IF (NTYPE) 180,180,50`: folded `<= 0` -> L180, `> 0` -> L50

### 62. `[CFG]` lift_arith_if · Fortran L16

Line 16 `IF (XIN(I)-XDATA(2)) 130,130,70`: folded `<= 0` -> L130, `> 0` -> L70

### 63. `[CFG]` lift_arith_if · Fortran L17

Line 17 `IF (XIN(I)-XDATA(NDATA-1)) 80,140,140`: folded `< 0` -> L80, `>= 0` -> L140

### 64. `[CFG]` lift_arith_if · Fortran L18

Line 18 `IF (XIN(I)-XDATA(J)) 100,120,90`: 3-way branch to L100/L120/L90

### 65. `[CFG]` lift_arith_if · Fortran L19

Line 19 `IF (XIN(I)-XDATA(J+1)) 120,120,100`: folded `<= 0` -> L120, `> 0` -> L100

### 66. `[CFG]` lift_arith_if · Fortran L21

Line 21 `IF (J-NDATA) 80,110,110`: folded `< 0` -> L80, `>= 0` -> L110

### 67. `[CFG]` lift_arith_if · Fortran L32

Line 32 `IF (I-NXY) 160,170,170`: folded `< 0` -> L160, `>= 0` -> L170

### 68. `[CFG]` lift_do_loop · Fortran L40

Lifted Fortran `DO 190 I = 2, N, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 69. `[CFG]` lift_do_loop · Fortran L47

Lifted Fortran `DO 200 II = 2, N, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 70. `[CFG]` lift_arith_if · Fortran L53

Line 53 `IF (XIN(I)-XDATA(1)) 230,260,220`: 3-way branch to L230/L260/L220

### 71. `[CFG]` lift_arith_if · Fortran L54

Line 54 `IF (XIN(I)-XDATA(NDATA)) 280,270,240`: 3-way branch to L280/L270/L240

### 72. `[CFG]` lift_arith_if · Fortran L68

Line 68 `IF (XIN(I)-XDATA(J)) 300,320,290`: 3-way branch to L300/L320/L290

### 73. `[CFG]` lift_arith_if · Fortran L69

Line 69 `IF (XIN(I)-XDATA(J+1)) 340,330,300`: 3-way branch to L340/L330/L300

### 74. `[CFG]` lift_arith_if · Fortran L71

Line 71 `IF (J-NDATA) 280,310,310`: folded `< 0` -> L280, `>= 0` -> L310

### 75. `[CFG]` lift_arith_if · Fortran L82

Line 82 `IF (I-NXY) 360,370,370`: folded `< 0` -> L360, `>= 0` -> L370

### 76. `[ORACLE]` synthesize_driver · `alg15`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/alg15.f` and matching Rust parity test.

### 77. `[ORACLE]` golden_captured

Compiled and ran Fortran parity driver `parity/drivers/alg15.f` against the pinned gfortran oracle. Captured golden `parity/golden/alg15.txt` (sha256: `8fe76d6a359068c8`).

```text
gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -o /tmp/rusty_oracle_drv parity/drivers/alg15.f vendor/nastran95/mis/alg15.f && /tmp/rusty_oracle_drv
```

### 78. `[VERIFY]` parity_exact

Rust parity test `nastran-core` passed with 0 bytes differing against `(suite)` (0 bytes verified).
