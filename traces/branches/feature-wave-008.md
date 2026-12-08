# Rusty Feature Trace: `wave-008`

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T14:11:21Z`
- **Steps**: 54

## Reasoning Log

### 1. `[GIT]` branch_created

Created feature branch `etch/feature-wave-008` from `main`.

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

### 7. `[MEMORY]` unify_common_struct · `Context::ud300c`

Allocated unified `Context.ud300c` (`WordBuf::new(8429)`) for `COMMON /UD300C/` across 10 units.

### 8. `[MEMORY]` unify_common_struct · `Context::ud3prt`

Allocated unified `Context.ud3prt` (`WordBuf::new(16)`) for `COMMON /UD3PRT/` across 9 units.

### 9. `[MEMORY]` unify_common_struct · `Context::upage`

Allocated unified `Context.upage` (`WordBuf::new(16)`) for `COMMON /UPAGE/` across 2 units.

### 10. `[MEMORY]` unify_common_struct · `Context::xfiat`

Allocated unified `Context.xfiat` (`WordBuf::new(1103)`) for `COMMON /XFIAT/` across 34 units.

### 11. `[MEMORY]` unify_common_struct · `Context::xfist`

Allocated unified `Context.xfist` (`WordBuf::new(114)`) for `COMMON /XFIST/` across 35 units.

### 12. `[MEMORY]` block_data_init · `Context::new`

Lowered `BLOCK DATA GPTABD` (1937 initialized words) into `Context::new()`.

### 13. `[MEMORY]` block_data_init · `Context::new`

Lowered `BLOCK DATA SEMDBD` (1394 initialized words) into `Context::new()`.

### 14. `[ANALYZE]` select_unit · `alg07`

Inspecting `vendor/nastran95/mis/alg07.f`. `ALG07` calls `ALG2`, `ALG3`, `ALG4`, all of which are already resolved in the port graph. It accesses COMMON blocks `/UD300C/`.

### 15. `[MEMORY]` common_binding

Bound `COMMON /UD300C/` (NSTNS, NSTRMS, NMAX, NFORCE, NBL, NCASE, NSPLIT, NREAD, NPUNCH, NPAGE, NSET1, NSET2, ISTAG, ICASE, IFAILO, IPASS, I, IVFAIL, IFFAIL, NMIX, NTRANS, NPLOT, ILOSS, LNCT, ITUB, IMID, IFAIL, ITER, LOG1, LOG2, LOG3, LOG4, LOG5, LOG6, IPRINT, NMANY, NSTPLT, NEQN, NSPEC, NWORK, NLOSS, NDATA, NTERP, NMACH, NL1, NL2, NDIMEN, IS1, IS2, IS3, NEVAL, NDIFF, NDEL, NLITER, NM, NRAD, NCURVE, NWHICH, NOUT1, NOUT2, NOUT3, NBLADE, DM, WFRAC, R, XL, X, H, S, VM, VW, TBETA, DIFF, FDHUB, FDMID, FDTIP, TERAD, DATAC, DATA1, DATA2, DATA3, DATA4, DATA5, DATA6, DATA7, DATA8, DATA9, FLOW, SPEED, SPDFAC, BBLOCK, BDIST, WBLOCK, WWBL, XSTN, RSTN, DELF, DELC, DELTA, TITLE, DRDM2, RIM1, XIM1, WORK, LOSS, TANEPS, XI, VV, DELW, LAMI, LAMIM1, LAMIP1, PHI, CR, GAMA, SPPG, CPPG, HKEEP, SKEEP, VWKEEP, DELH, DELT, VISK, SHAPE, SCLFAC, EJ, G, TOLNCE, XSCALE, PSCALE, PLOW, RLOW, XMMAX, RCONST, FM2, HMIN, C1, PI, CONTR, CONMX; 8429 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 16. `[CFG]` strategy_state_machine

Control flow (33 GO TOs, 33 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 17. `[CFG]` lift_do_loop · Fortran L33

Lifted Fortran `DO 140 J = 1, NSTRMS, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 18. `[CFG]` lift_do_loop · Fortran L46

Lifted Fortran `DO 180 J = 1, NSTRMS, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 19. `[CFG]` lift_do_loop · Fortran L62

Lifted Fortran `DO 200 J = 1, NSTRMS, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 20. `[CFG]` lift_do_loop · Fortran L66

Lifted Fortran `DO 220 J = 1, NSTRMS, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 21. `[CFG]` lift_do_loop · Fortran L69

Lifted Fortran `DO 240 J = 1, NSTRMS, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 22. `[CFG]` lift_do_loop · Fortran L72

Lifted Fortran `DO 260 J = 1, NSTRMS, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 23. `[CFG]` lift_do_loop · Fortran L76

Lifted Fortran `DO 280 J = 1, NSTRMS, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 24. `[CFG]` lift_do_loop · Fortran L79

Lifted Fortran `DO 300 J = 1, NSTRMS, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 25. `[CFG]` lift_do_loop · Fortran L81

Lifted Fortran `DO 320 J = 1, NSTRMS, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 26. `[CFG]` lift_do_loop · Fortran L85

Lifted Fortran `DO 360 J = 1, NSTRMS, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 27. `[CFG]` lift_do_loop · Fortran L97

Lifted Fortran `DO 390 J = 1, NSTRMS, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 28. `[CFG]` lift_do_loop · Fortran L112

Lifted Fortran `DO 410 J = 1, NSTRMS, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 29. `[CFG]` lift_do_loop · Fortran L115

Lifted Fortran `DO 430 J = 1, NSTRMS, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 30. `[CFG]` lift_do_loop · Fortran L118

Lifted Fortran `DO 450 J = 1, NSTRMS, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 31. `[CFG]` lift_do_loop · Fortran L122

Lifted Fortran `DO 480 J = 1, NSTRMS, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 32. `[CFG]` lift_do_loop · Fortran L134

Lifted Fortran `DO 500 J = 1, NSTRMS, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 33. `[CFG]` lift_do_loop · Fortran L147

Lifted Fortran `DO 520 J = 1, NSTRMS, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 34. `[CFG]` lift_do_loop · Fortran L155

Lifted Fortran `DO 540 J = 1, NSTRMS, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 35. `[CFG]` lift_do_loop · Fortran L158

Lifted Fortran `DO 560 J = 1, NSTRMS, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 36. `[ORACLE]` synthesize_driver · `alg07`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/alg07.f` and matching Rust parity test.

### 37. `[ORACLE]` golden_captured

Compiled and ran Fortran parity driver `parity/drivers/alg07.f` against the pinned gfortran oracle. Captured golden `parity/golden/alg07.txt` (sha256: `513f5fc496770c70`).

```text
gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -o /tmp/rusty_oracle_drv parity/drivers/alg07.f vendor/nastran95/mis/alg07.f vendor/nastran95/mis/alg4.f vendor/nastran95/mis/alg3.f vendor/nastran95/mis/alg2.f && /tmp/rusty_oracle_drv
```

### 38. `[ANALYZE]` select_unit · `alg12`

Inspecting `vendor/nastran95/mis/alg12.f`. `ALG12` calls `ALG4`, all of which are already resolved in the port graph. It accesses COMMON blocks `/UD300C/`.

### 39. `[MEMORY]` common_binding

Bound `COMMON /UD300C/` (NSTNS, NSTRMS, NMAX, NFORCE, NBL, NCASE, NSPLIT, NREAD, NPUNCH, NPAGE, NSET1, NSET2, ISTAG, ICASE, IFAILO, IPASS, I, IVFAIL, IFFAIL, NMIX, NTRANS, NPLOT, ILOSS, LNCT, ITUB, IMID, IFAIL, ITER, LOG1, LOG2, LOG3, LOG4, LOG5, LOG6, IPRINT, NMANY, NSTPLT, NEQN, NSPEC, NWORK, NLOSS, NDATA, NTERP, NMACH, NL1, NL2, NDIMEN, IS1, IS2, IS3, NEVAL, NDIFF, NDEL, NLITER, NM, NRAD, NCURVE, NWHICH, NOUT1, NOUT2, NOUT3, NBLADE, DM, WFRAC, R, XL, X, H, S, VM, VW, TBETA, DIFF, FDHUB, FDMID, FDTIP, TERAD, DATAC, DATA1, DATA2, DATA3, DATA4, DATA5, DATA6, DATA7, DATA8, DATA9, FLOW, SPEED, SPDFAC, BBLOCK, BDIST, WBLOCK, WWBL, XSTN, RSTN, DELF, DELC, DELTA, TITLE, DRDM2, RIM1, XIM1, WORK, LOSS, TANEPS, XI, VV, DELW, LAMI, LAMIM1, LAMIP1, PHI, CR, GAMA, SPPG, CPPG, HKEEP, SKEEP, VWKEEP, DELH, DELT, VISK, SHAPE, SCLFAC, EJ, G, TOLNCE, XSCALE, PSCALE, PLOW, RLOW, XMMAX, RCONST, FM2, HMIN, C1, PI, CONTR, CONMX; 8429 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 40. `[CFG]` strategy_state_machine

Control flow (4 GO TOs, 4 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 41. `[CFG]` lift_do_loop · Fortran L29

Lifted Fortran `DO 100 J = 2, NSTRMS, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 42. `[CFG]` lift_do_loop · Fortran L46

Lifted Fortran `DO 120 I = 1, NSTNS, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 43. `[CFG]` lift_do_loop · Fortran L61

Lifted Fortran `DO 150 J = 1, NSTRMS, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 44. `[CFG]` lift_do_loop · Fortran L62

Lifted Fortran `DO 140 I = 1, NSTNS, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 45. `[CFG]` lift_do_loop · Fortran L70

Lifted Fortran `DO 170 I = 1, NSTNS, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 46. `[CFG]` lift_do_loop · Fortran L71

Lifted Fortran `DO 160 J = 1, NSTRMS, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 47. `[ORACLE]` synthesize_driver · `alg12`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/alg12.f` and matching Rust parity test.

### 48. `[ORACLE]` golden_captured

Compiled and ran Fortran parity driver `parity/drivers/alg12.f` against the pinned gfortran oracle. Captured golden `parity/golden/alg12.txt` (sha256: `98a1e037e66b9c46`).

```text
gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -o /tmp/rusty_oracle_drv parity/drivers/alg12.f vendor/nastran95/mis/alg12.f vendor/nastran95/mis/alg4.f && /tmp/rusty_oracle_drv
```

### 49. `[ANALYZE]` select_unit · `intert`

Inspecting `vendor/nastran95/mis/intert.f`. `INTERT` is a leaf routine with zero external calls, so it can be ported and verified in complete isolation. It touches no COMMON blocks.

### 50. `[CFG]` strategy_structured

Control flow (0 GO TOs, 0 labels) is cleanly reducible. Lifted directly to structured Rust `if`/`while`/`loop` with zero state-machine boilerplate.

### 51. `[CFG]` lift_do_loop · Fortran L12

Lifted Fortran `DO 100 I = 1, NM, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 52. `[ORACLE]` synthesize_driver · `intert`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/intert.f` and matching Rust parity test.

### 53. `[ORACLE]` golden_captured

Compiled and ran Fortran parity driver `parity/drivers/intert.f` against the pinned gfortran oracle. Captured golden `parity/golden/intert.txt` (sha256: `6c7a6cc5bf0a6612`).

```text
gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -o /tmp/rusty_oracle_drv parity/drivers/intert.f vendor/nastran95/mis/intert.f && /tmp/rusty_oracle_drv
```

### 54. `[VERIFY]` parity_exact

Rust parity test `nastran-core` passed with 0 bytes differing against `(suite)` (0 bytes verified).
