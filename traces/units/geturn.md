# Rusty Unit Trace: `GETURN` (`vendor/nastran95/mds/geturn.f`)

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T19:38:08Z`
- **Steps**: 14

## Reasoning Log

### 1. `[ANALYZE]` select_unit · `geturn`

Inspecting `vendor/nastran95/mds/geturn.f`. Selecting `GETURN` next because it has no unresolved callees — clean leaf boundary. It accesses COMMON blocks `/DBM/`, `/DSDEVC/`, `/DSIO/`, `/DSNAME/`, `/DSUNIT/`, `/FCB/`, `/XFIAT/`, `/XFIST/`, `/XXFIAT/`.

### 2. `[MEMORY]` common_binding

Bound `COMMON /DSIO/` (IEOR, IOERR, IPRVOP, IRETRN, IRWORD, IDATAD, IDSN, LCW, LWORDS, MASKH1, MASKH2, MASKE1, MASKE2, MASKE3, MASKE4, MAXDSN, NWORDS, NBUFF, IOBLK, NBFZ, NLR, MASKQ1, MASKQ2, MASKQ3, MASKQ4, IDSX, IDSP, IDSC, IDSRH, IDSRT, IDSSB, IDSSE, IDSCH, IDSCT, IDSSH, IDSST, IDSSD, IDSEB, IDSEF, IBLOCK, LASNAM, MCBMAS, MULQ1, MULQ2, MULQ3, LHALF, LENDSP, LENWPB, NWRDEL; 52 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 3. `[MEMORY]` common_binding

Bound `COMMON /DSNAME/` (MDSNAM; 1780 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 4. `[MEMORY]` common_binding

Bound `COMMON /DSDEVC/` (NUMDEV, DEV; 11 words). Layout is consistent across the corpus, so it maps directly to typed slice/struct parameters.

### 5. `[MEMORY]` common_binding

Bound `COMMON /DBM/` (IDBBAS, IDBFRE, IDBDIR, INDBAS, INDCLR, INDCBP, NBLOCK, LENALC, IOCODE, IFILEX, NAME, MAXALC, MAXBLK, MAXDSK, IDBLEN, IDBADR, IBASBF, INDDIR, NUMOPN, NUMCLS, NUMWRI, NUMREA, LENOPC; 23 words). Layout is consistent across the corpus, so it maps directly to typed slice/struct parameters.

### 6. `[MEMORY]` common_binding

Bound `COMMON /FCB/` (FCB; 17 words). Layout is consistent across the corpus, so it maps directly to typed slice/struct parameters.

### 7. `[MEMORY]` common_binding

Bound `COMMON /XFIST/` (IFSTMX, IFSTCA, IFIST; 114 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 8. `[MEMORY]` common_binding

Bound `COMMON /XFIAT/` (IFATUF, IFATMX, IFATCA, IFIAT; 1103 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 9. `[MEMORY]` common_binding

Bound `COMMON /XXFIAT/` (IXFIAT; 24 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 10. `[MEMORY]` common_binding

Bound `COMMON /DSUNIT/` (IUNIT; 220 words). Layout is consistent across the corpus, so it maps directly to typed slice/struct parameters.

### 11. `[CFG]` strategy_state_machine

Control flow (10 GO TOs, 6 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 12. `[CFG]` lift_do_loop · Fortran L34

Lifted Fortran `DO 15 IFST = 1, LIM, 2` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 13. `[ORACLE]` synthesize_driver · `geturn`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/geturn.f` and matching Rust parity test.

### 14. `[ORACLE]` golden_captured

Captured oracle golden `parity/golden/geturn.txt` from pinned `vendor/nastran95/mds/geturn.f`.
