# Rusty Feature Trace: `wave-007`

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T13:53:34Z`
- **Steps**: 35

## Reasoning Log

### 1. `[GIT]` branch_created

Created feature branch `etch/feature-wave-007` from `main`.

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

### 14. `[ANALYZE]` select_unit · `alg8`

Inspecting `vendor/nastran95/mis/alg8.f`. `ALG8` is a leaf routine with zero external calls, so it can be ported and verified in complete isolation. It accesses COMMON blocks `/GAS/`.

### 15. `[MEMORY]` common_binding

Bound `COMMON /GAS/` (G, EJ, R, CP, GAMMA, ROJCP; 6 words). Layout is consistent across the corpus, so it maps directly to typed slice/struct parameters.

### 16. `[CFG]` strategy_structured

Control flow (0 GO TOs, 0 labels) is cleanly reducible. Lifted directly to structured Rust `if`/`while`/`loop` with zero state-machine boilerplate.

### 17. `[ORACLE]` synthesize_driver · `alg8`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/alg8.f` and matching Rust parity test.

### 18. `[ORACLE]` golden_captured

Compiled and ran Fortran parity driver `parity/drivers/alg8.f` against the pinned gfortran oracle. Captured golden `parity/golden/alg8.txt` (sha256: `3d734821d913f23f`).

```text
gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -o /tmp/rusty_oracle_drv parity/drivers/alg8.f vendor/nastran95/mis/alg8.f && /tmp/rusty_oracle_drv
```

### 19. `[ANALYZE]` select_unit · `alg10`

Inspecting `vendor/nastran95/mis/alg10.f`. `ALG10` is a leaf routine with zero external calls, so it can be ported and verified in complete isolation. It accesses COMMON blocks `/UD300C/`.

### 20. `[MEMORY]` common_binding

Bound `COMMON /UD300C/` (NSTNS, NSTRMS, NMAX, NFORCE, NBL, NCASE, NSPLIT, NREAD, NPUNCH, NPAGE, NSET1, NSET2, ISTAG, ICASE, IFAILO, IPASS, I, IVFAIL, IFFAIL, NMIX, NTRANS, NPLOT, ILOSS, LNCT, ITUB, IMID, IFAIL, ITER, LOG1, LOG2, LOG3, LOG4, LOG5, LOG6, IPRINT, NMANY, NSTPLT, NEQN, NSPEC, NWORK, NLOSS, NDATA, NTERP, NMACH, NL1, NL2, NDIMEN, IS1, IS2, IS3, NEVAL, NDIFF, NDEL, NLITER, NM, NRAD, NCURVE, NWHICH, NOUT1, NOUT2, NOUT3, NBLADE, DM, WFRAC, R, XL, X, H, S, VM, VW, TBETA, DIFF, FDHUB, FDMID, FDTIP, TERAD, DATAC, DATA1, DATA2, DATA3, DATA4, DATA5, DATA6, DATA7, DATA8, DATA9, FLOW, SPEED, SPDFAC, BBLOCK, BDIST, WBLOCK, WWBL, XSTN, RSTN, DELF, DELC, DELTA, TITLE, DRDM2, RIM1, XIM1, WORK, LOSS, TANEPS, XI, VV, DELW, LAMI, LAMIM1, LAMIP1, PHI, CR, GAMA, SPPG, CPPG, HKEEP, SKEEP, VWKEEP, DELH, DELT, VISK, SHAPE, SCLFAC, EJ, G, TOLNCE, XSCALE, PSCALE, PLOW, RLOW, XMMAX, RCONST, FM2, HMIN, C1, PI, CONTR, CONMX; 8429 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 21. `[CFG]` strategy_state_machine

Control flow (9 GO TOs, 6 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 22. `[ORACLE]` synthesize_driver · `alg10`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/alg10.f` and matching Rust parity test.

### 23. `[ORACLE]` golden_captured

Compiled and ran Fortran parity driver `parity/drivers/alg10.f` against the pinned gfortran oracle. Captured golden `parity/golden/alg10.txt` (sha256: `513f5fc496770c70`).

```text
gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -o /tmp/rusty_oracle_drv parity/drivers/alg10.f vendor/nastran95/mis/alg10.f && /tmp/rusty_oracle_drv
```

### 24. `[ANALYZE]` select_unit · `alg6`

Inspecting `vendor/nastran95/mis/alg6.f`. `ALG6` is a leaf routine with zero external calls, so it can be ported and verified in complete isolation. It accesses COMMON blocks `/GAS/`.

### 25. `[MEMORY]` common_binding

Bound `COMMON /GAS/` (G, EJ, R, CP, GAMMA, ROJCP; 6 words). Layout is consistent across the corpus, so it maps directly to typed slice/struct parameters.

### 26. `[CFG]` strategy_structured

Control flow (0 GO TOs, 0 labels) is cleanly reducible. Lifted directly to structured Rust `if`/`while`/`loop` with zero state-machine boilerplate.

### 27. `[ORACLE]` synthesize_driver · `alg6`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/alg6.f` and matching Rust parity test.

### 28. `[ORACLE]` golden_captured

Compiled and ran Fortran parity driver `parity/drivers/alg6.f` against the pinned gfortran oracle. Captured golden `parity/golden/alg6.txt` (sha256: `d2ffc027bddff1af`).

```text
gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -o /tmp/rusty_oracle_drv parity/drivers/alg6.f vendor/nastran95/mis/alg6.f && /tmp/rusty_oracle_drv
```

### 29. `[ANALYZE]` select_unit · `amatrx`

Inspecting `vendor/nastran95/mis/amatrx.f`. Selecting `AMATRX` next because it has no unresolved callees — clean leaf boundary. It touches no COMMON blocks.

### 30. `[CFG]` strategy_structured

Control flow (0 GO TOs, 0 labels) is cleanly reducible. Lifted directly to structured Rust `if`/`while`/`loop` with zero state-machine boilerplate.

### 31. `[CFG]` lift_do_loop · Fortran L95

Lifted Fortran `DO 147 I = 1, 10, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 32. `[CFG]` lift_do_loop · Fortran L96

Lifted Fortran `DO 147 J = 1, I, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 33. `[ORACLE]` synthesize_driver · `amatrx`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/amatrx.f` and matching Rust parity test.

### 34. `[ORACLE]` golden_captured

Compiled and ran Fortran parity driver `parity/drivers/amatrx.f` against the pinned gfortran oracle. Captured golden `parity/golden/amatrx.txt` (sha256: `648cbdf109a2138f`).

```text
gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -o /tmp/rusty_oracle_drv parity/drivers/amatrx.f vendor/nastran95/mis/amatrx.f && /tmp/rusty_oracle_drv
```

### 35. `[VERIFY]` parity_exact

Rust parity test `nastran-core` passed with 0 bytes differing against `(suite)` (0 bytes verified).
