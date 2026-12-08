# Rusty Unit Trace: `DBMLBK` (`vendor/nastran95/mds/dbmlbk.f`)

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T19:40:25Z`
- **Steps**: 10

## Reasoning Log

### 1. `[ANALYZE]` select_unit · `dbmlbk`

Inspecting `vendor/nastran95/mds/dbmlbk.f`. `DBMLBK` is a leaf routine with zero external calls, so it can be ported and verified in complete isolation. It accesses COMMON blocks `/DBM/`, `/DSDEVC/`, `/DSIO/`, `/DSNAME/`, `/FCB/`, `/ZZZZZZ/`.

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

Bound `COMMON /ZZZZZZ/` (MEM; 14000000 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 8. `[CFG]` strategy_state_machine

Control flow (3 GO TOs, 2 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 9. `[ORACLE]` synthesize_driver · `dbmlbk`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/dbmlbk.f` and matching Rust parity test.

### 10. `[ORACLE]` golden_captured

Captured oracle golden `parity/golden/dbmlbk.txt` from pinned `vendor/nastran95/mds/dbmlbk.f`.
