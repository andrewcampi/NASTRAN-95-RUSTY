# Rusty Unit Trace: `SMCRTR` (`vendor/nastran95/mis/smcrtr.f`)

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T20:24:44Z`
- **Steps**: 26

## Reasoning Log

### 1. `[ANALYZE]` select_unit · `smcrtr`

Inspecting `vendor/nastran95/mis/smcrtr.f`. Selecting `SMCRTR` next because it has no unresolved callees — clean leaf boundary. It accesses COMMON blocks `/SFACT/`, `/SMCOMX/`, `/SMCOMY/`, `/STURMX/`, `/SYSTEM/`, `/ZZZZZZ/`.

### 2. `[MEMORY]` common_binding

Bound `COMMON /SMCOMX/` (NCOL, IERROR, IVWRDS, MAXNAC, NSPILL, MAXINLOP, IDBASE, IDBMAX, IBUF1, IBUF2, OPNSCR, IOLOOP, IILOOP, LASCOL, KROW, KROWS, KROWN, KRIDX, KRIDXN, JRIDXN, JROW, JROWS, JROWN, JRIDX, JVIDX, IROW1, IROWN, KFRCOL, KLSCOL, KLSROW, IOL, IIL, KTYPE, ISKIP, INDEXV, INDEXVD, JCOL, KAROWS, MXRECL, NVTERM, KCOL, MAXNCOL, MEMFRE, MEMCOL1, MEMLCK, MEMLAS, MEMCOLN, ISPILL, KPREC, NBANDW, MAXNAR, MBLK, MOBLK; 81 words). Layout is consistent across the corpus, so it maps directly to typed slice/struct parameters.

### 3. `[MEMORY]` common_binding

Bound `COMMON /SMCOMY/` (DAJJR, DAJJI, AJJR, AJJI; 6 words). Layout is consistent across the corpus, so it maps directly to typed slice/struct parameters.

### 4. `[MEMORY]` common_binding

Bound `COMMON /SYSTEM/` (ISYSBF, NOUT, DUM1, NBPW, DUM2, ISPREC; 178 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 5. `[MEMORY]` common_binding

Bound `COMMON /SFACT/` (MCB, LLL, DBC, ISCR1, ISCR2, LCORE, DDR, DDC, POWER, SCR3, MINDD, CHLSKY; 38 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 6. `[MEMORY]` common_binding

Bound `COMMON /STURMX/` (STURM, SHFTPT, KEEP, PTSHFT, NR; 6 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 7. `[MEMORY]` common_binding

Bound `COMMON /ZZZZZZ/` (XNS; 14000000 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 8. `[CFG]` strategy_state_machine

Control flow (21 GO TOs, 21 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 9. `[CFG]` lift_do_loop · Fortran L45

Lifted Fortran `DO 1015 K = 1, NUM, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 10. `[CFG]` lift_do_loop · Fortran L56

Lifted Fortran `DO 1025 K = 1, NUM, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 11. `[CFG]` lift_do_loop · Fortran L67

Lifted Fortran `DO 1035 K = 1, NUM, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 12. `[CFG]` lift_do_loop · Fortran L78

Lifted Fortran `DO 1045 K = 1, NUM, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 13. `[CFG]` lift_do_loop · Fortran L90

Lifted Fortran `DO 2015 K = 1, NUM, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 14. `[CFG]` lift_do_loop · Fortran L102

Lifted Fortran `DO 2025 K = 1, NUM, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 15. `[CFG]` lift_do_loop · Fortran L114

Lifted Fortran `DO 2035 K = 1, NUM, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 16. `[CFG]` lift_do_loop · Fortran L126

Lifted Fortran `DO 2045 K = 1, NUM, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 17. `[CFG]` lift_do_loop · Fortran L139

Lifted Fortran `DO 3015 K = 1, NUM, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 18. `[CFG]` lift_do_loop · Fortran L151

Lifted Fortran `DO 3025 K = 1, NUM, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 19. `[CFG]` lift_do_loop · Fortran L163

Lifted Fortran `DO 3035 K = 1, NUM, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 20. `[CFG]` lift_do_loop · Fortran L174

Lifted Fortran `DO 3045 K = 1, NUM, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 21. `[CFG]` lift_do_loop · Fortran L186

Lifted Fortran `DO 4015 K = 1, NUM, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 22. `[CFG]` lift_do_loop · Fortran L199

Lifted Fortran `DO 4025 K = 1, NUM, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 23. `[CFG]` lift_do_loop · Fortran L212

Lifted Fortran `DO 4035 K = 1, NUM, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 24. `[CFG]` lift_do_loop · Fortran L224

Lifted Fortran `DO 4045 K = 1, NUM, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 25. `[ORACLE]` synthesize_driver · `smcrtr`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/smcrtr.f` and matching Rust parity test.

### 26. `[ORACLE]` golden_captured

Captured oracle golden `parity/golden/smcrtr.txt` from pinned `vendor/nastran95/mis/smcrtr.f`.
