# Rusty Unit Trace: `SMCHLP` (`vendor/nastran95/mis/smchlp.f`)

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T20:24:46Z`
- **Steps**: 9

## Reasoning Log

### 1. `[ANALYZE]` select_unit · `smchlp`

Inspecting `vendor/nastran95/mis/smchlp.f`. Selecting `SMCHLP` next because it has no unresolved callees — clean leaf boundary. It accesses COMMON blocks `/SFACT/`, `/SMCOMX/`, `/SMCOMY/`, `/STURMX/`, `/SYSTEM/`.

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

### 7. `[CFG]` strategy_structured

Control flow (0 GO TOs, 0 labels) is cleanly reducible. Lifted directly to structured Rust `if`/`while`/`loop` with zero state-machine boilerplate.

### 8. `[ORACLE]` synthesize_driver · `smchlp`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/smchlp.f` and matching Rust parity test.

### 9. `[ORACLE]` golden_captured

Captured oracle golden `parity/golden/smchlp.txt` from pinned `vendor/nastran95/mis/smchlp.f`.
