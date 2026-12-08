# Rusty Unit Trace: `ALG07` (`vendor/nastran95/mis/alg07.f`)

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T14:11:21Z`
- **Steps**: 24

## Reasoning Log

### 1. `[ANALYZE]` select_unit · `alg07`

Inspecting `vendor/nastran95/mis/alg07.f`. `ALG07` calls `ALG2`, `ALG3`, `ALG4`, all of which are already resolved in the port graph. It accesses COMMON blocks `/UD300C/`.

### 2. `[MEMORY]` common_binding

Bound `COMMON /UD300C/` (NSTNS, NSTRMS, NMAX, NFORCE, NBL, NCASE, NSPLIT, NREAD, NPUNCH, NPAGE, NSET1, NSET2, ISTAG, ICASE, IFAILO, IPASS, I, IVFAIL, IFFAIL, NMIX, NTRANS, NPLOT, ILOSS, LNCT, ITUB, IMID, IFAIL, ITER, LOG1, LOG2, LOG3, LOG4, LOG5, LOG6, IPRINT, NMANY, NSTPLT, NEQN, NSPEC, NWORK, NLOSS, NDATA, NTERP, NMACH, NL1, NL2, NDIMEN, IS1, IS2, IS3, NEVAL, NDIFF, NDEL, NLITER, NM, NRAD, NCURVE, NWHICH, NOUT1, NOUT2, NOUT3, NBLADE, DM, WFRAC, R, XL, X, H, S, VM, VW, TBETA, DIFF, FDHUB, FDMID, FDTIP, TERAD, DATAC, DATA1, DATA2, DATA3, DATA4, DATA5, DATA6, DATA7, DATA8, DATA9, FLOW, SPEED, SPDFAC, BBLOCK, BDIST, WBLOCK, WWBL, XSTN, RSTN, DELF, DELC, DELTA, TITLE, DRDM2, RIM1, XIM1, WORK, LOSS, TANEPS, XI, VV, DELW, LAMI, LAMIM1, LAMIP1, PHI, CR, GAMA, SPPG, CPPG, HKEEP, SKEEP, VWKEEP, DELH, DELT, VISK, SHAPE, SCLFAC, EJ, G, TOLNCE, XSCALE, PSCALE, PLOW, RLOW, XMMAX, RCONST, FM2, HMIN, C1, PI, CONTR, CONMX; 8429 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 3. `[CFG]` strategy_state_machine

Control flow (33 GO TOs, 33 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 4. `[CFG]` lift_do_loop · Fortran L33

Lifted Fortran `DO 140 J = 1, NSTRMS, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 5. `[CFG]` lift_do_loop · Fortran L46

Lifted Fortran `DO 180 J = 1, NSTRMS, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 6. `[CFG]` lift_do_loop · Fortran L62

Lifted Fortran `DO 200 J = 1, NSTRMS, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 7. `[CFG]` lift_do_loop · Fortran L66

Lifted Fortran `DO 220 J = 1, NSTRMS, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 8. `[CFG]` lift_do_loop · Fortran L69

Lifted Fortran `DO 240 J = 1, NSTRMS, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 9. `[CFG]` lift_do_loop · Fortran L72

Lifted Fortran `DO 260 J = 1, NSTRMS, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 10. `[CFG]` lift_do_loop · Fortran L76

Lifted Fortran `DO 280 J = 1, NSTRMS, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 11. `[CFG]` lift_do_loop · Fortran L79

Lifted Fortran `DO 300 J = 1, NSTRMS, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 12. `[CFG]` lift_do_loop · Fortran L81

Lifted Fortran `DO 320 J = 1, NSTRMS, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 13. `[CFG]` lift_do_loop · Fortran L85

Lifted Fortran `DO 360 J = 1, NSTRMS, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 14. `[CFG]` lift_do_loop · Fortran L97

Lifted Fortran `DO 390 J = 1, NSTRMS, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 15. `[CFG]` lift_do_loop · Fortran L112

Lifted Fortran `DO 410 J = 1, NSTRMS, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 16. `[CFG]` lift_do_loop · Fortran L115

Lifted Fortran `DO 430 J = 1, NSTRMS, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 17. `[CFG]` lift_do_loop · Fortran L118

Lifted Fortran `DO 450 J = 1, NSTRMS, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 18. `[CFG]` lift_do_loop · Fortran L122

Lifted Fortran `DO 480 J = 1, NSTRMS, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 19. `[CFG]` lift_do_loop · Fortran L134

Lifted Fortran `DO 500 J = 1, NSTRMS, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 20. `[CFG]` lift_do_loop · Fortran L147

Lifted Fortran `DO 520 J = 1, NSTRMS, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 21. `[CFG]` lift_do_loop · Fortran L155

Lifted Fortran `DO 540 J = 1, NSTRMS, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 22. `[CFG]` lift_do_loop · Fortran L158

Lifted Fortran `DO 560 J = 1, NSTRMS, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 23. `[ORACLE]` synthesize_driver · `alg07`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/alg07.f` and matching Rust parity test.

### 24. `[ORACLE]` golden_captured

Captured oracle golden `parity/golden/alg07.txt` from pinned `vendor/nastran95/mis/alg07.f`.
