# Rusty Unit Trace: `ALG12` (`vendor/nastran95/mis/alg12.f`)

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T14:11:22Z`
- **Steps**: 11

## Reasoning Log

### 1. `[ANALYZE]` select_unit · `alg12`

Inspecting `vendor/nastran95/mis/alg12.f`. `ALG12` calls `ALG4`, all of which are already resolved in the port graph. It accesses COMMON blocks `/UD300C/`.

### 2. `[MEMORY]` common_binding

Bound `COMMON /UD300C/` (NSTNS, NSTRMS, NMAX, NFORCE, NBL, NCASE, NSPLIT, NREAD, NPUNCH, NPAGE, NSET1, NSET2, ISTAG, ICASE, IFAILO, IPASS, I, IVFAIL, IFFAIL, NMIX, NTRANS, NPLOT, ILOSS, LNCT, ITUB, IMID, IFAIL, ITER, LOG1, LOG2, LOG3, LOG4, LOG5, LOG6, IPRINT, NMANY, NSTPLT, NEQN, NSPEC, NWORK, NLOSS, NDATA, NTERP, NMACH, NL1, NL2, NDIMEN, IS1, IS2, IS3, NEVAL, NDIFF, NDEL, NLITER, NM, NRAD, NCURVE, NWHICH, NOUT1, NOUT2, NOUT3, NBLADE, DM, WFRAC, R, XL, X, H, S, VM, VW, TBETA, DIFF, FDHUB, FDMID, FDTIP, TERAD, DATAC, DATA1, DATA2, DATA3, DATA4, DATA5, DATA6, DATA7, DATA8, DATA9, FLOW, SPEED, SPDFAC, BBLOCK, BDIST, WBLOCK, WWBL, XSTN, RSTN, DELF, DELC, DELTA, TITLE, DRDM2, RIM1, XIM1, WORK, LOSS, TANEPS, XI, VV, DELW, LAMI, LAMIM1, LAMIP1, PHI, CR, GAMA, SPPG, CPPG, HKEEP, SKEEP, VWKEEP, DELH, DELT, VISK, SHAPE, SCLFAC, EJ, G, TOLNCE, XSCALE, PSCALE, PLOW, RLOW, XMMAX, RCONST, FM2, HMIN, C1, PI, CONTR, CONMX; 8429 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 3. `[CFG]` strategy_state_machine

Control flow (4 GO TOs, 4 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 4. `[CFG]` lift_do_loop · Fortran L29

Lifted Fortran `DO 100 J = 2, NSTRMS, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 5. `[CFG]` lift_do_loop · Fortran L46

Lifted Fortran `DO 120 I = 1, NSTNS, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 6. `[CFG]` lift_do_loop · Fortran L61

Lifted Fortran `DO 150 J = 1, NSTRMS, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 7. `[CFG]` lift_do_loop · Fortran L62

Lifted Fortran `DO 140 I = 1, NSTNS, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 8. `[CFG]` lift_do_loop · Fortran L70

Lifted Fortran `DO 170 I = 1, NSTNS, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 9. `[CFG]` lift_do_loop · Fortran L71

Lifted Fortran `DO 160 J = 1, NSTRMS, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 10. `[ORACLE]` synthesize_driver · `alg12`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/alg12.f` and matching Rust parity test.

### 11. `[ORACLE]` golden_captured

Captured oracle golden `parity/golden/alg12.txt` from pinned `vendor/nastran95/mis/alg12.f`.
