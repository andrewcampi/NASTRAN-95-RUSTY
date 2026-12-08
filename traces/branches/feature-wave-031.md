# Rusty Feature Trace: `wave-031`

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T20:24:43Z`
- **Steps**: 102

## Reasoning Log

### 1. `[GIT]` branch_created

Created feature branch `etch/feature-wave-031` from `main`.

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

### 20. `[MEMORY]` unify_common_struct · `Context::mboxc`

Allocated unified `Context.mboxc` (`WordBuf::new(30)`) for `COMMON /MBOXC/` across 10 units.

### 21. `[MEMORY]` unify_common_struct · `Context::ntime`

Allocated unified `Context.ntime` (`WordBuf::new(24)`) for `COMMON /NTIME/` across 16 units.

### 22. `[MEMORY]` unify_common_struct · `Context::packx`

Allocated unified `Context.packx` (`WordBuf::new(16)`) for `COMMON /PACKX/` across 218 units.

### 23. `[MEMORY]` unify_common_struct · `Context::sdcomx`

Allocated unified `Context.sdcomx` (`WordBuf::new(66)`) for `COMMON /SDCOMX/` across 6 units.

### 24. `[MEMORY]` unify_common_struct · `Context::sem`

Allocated unified `Context.sem` (`WordBuf::new(33)`) for `COMMON /SEM/` across 10 units.

### 25. `[MEMORY]` unify_common_struct · `Context::sfact`

Allocated unified `Context.sfact` (`WordBuf::new(38)`) for `COMMON /SFACT/` across 32 units.

### 26. `[MEMORY]` unify_common_struct · `Context::smcomx`

Allocated unified `Context.smcomx` (`WordBuf::new(81)`) for `COMMON /SMCOMX/` across 14 units.

### 27. `[MEMORY]` unify_common_struct · `Context::smcomy`

Allocated unified `Context.smcomy` (`WordBuf::new(16)`) for `COMMON /SMCOMY/` across 14 units.

### 28. `[MEMORY]` unify_common_struct · `Context::sturmx`

Allocated unified `Context.sturmx` (`WordBuf::new(16)`) for `COMMON /STURMX/` across 20 units.

### 29. `[MEMORY]` unify_common_struct · `Context::system`

Allocated unified `Context.system` (`WordBuf::new(178)`) for `COMMON /SYSTEM/` across 979 units.

### 30. `[MEMORY]` unify_common_struct · `Context::ud300c`

Allocated unified `Context.ud300c` (`WordBuf::new(8429)`) for `COMMON /UD300C/` across 10 units.

### 31. `[MEMORY]` unify_common_struct · `Context::ud3prt`

Allocated unified `Context.ud3prt` (`WordBuf::new(16)`) for `COMMON /UD3PRT/` across 9 units.

### 32. `[MEMORY]` unify_common_struct · `Context::unpakx`

Allocated unified `Context.unpakx` (`WordBuf::new(16)`) for `COMMON /UNPAKX/` across 209 units.

### 33. `[MEMORY]` unify_common_struct · `Context::upage`

Allocated unified `Context.upage` (`WordBuf::new(16)`) for `COMMON /UPAGE/` across 2 units.

### 34. `[MEMORY]` unify_common_struct · `Context::xfiat`

Allocated unified `Context.xfiat` (`WordBuf::new(1103)`) for `COMMON /XFIAT/` across 34 units.

### 35. `[MEMORY]` unify_common_struct · `Context::xfist`

Allocated unified `Context.xfist` (`WordBuf::new(114)`) for `COMMON /XFIST/` across 35 units.

### 36. `[MEMORY]` unify_common_struct · `Context::xlink`

Allocated unified `Context.xlink` (`WordBuf::new(222)`) for `COMMON /XLINK/` across 6 units.

### 37. `[MEMORY]` unify_common_struct · `Context::xxfiat`

Allocated unified `Context.xxfiat` (`WordBuf::new(24)`) for `COMMON /XXFIAT/` across 8 units.

### 38. `[MEMORY]` unify_common_struct · `Context::zblpkx`

Allocated unified `Context.zblpkx` (`WordBuf::new(16)`) for `COMMON /ZBLPKX/` across 71 units.

### 39. `[MEMORY]` unify_common_struct · `Context::zntpkx`

Allocated unified `Context.zntpkx` (`WordBuf::new(16)`) for `COMMON /ZNTPKX/` across 72 units.

### 40. `[MEMORY]` unify_common_struct · `Context::zzzzzz`

Allocated unified `Context.zzzzzz` (`WordBuf::new(14000000)`) for `COMMON /ZZZZZZ/` across 766 units.

### 41. `[MEMORY]` block_data_init · `Context::new`

Lowered `BLOCK DATA GPTABD` (1937 initialized words) into `Context::new()`.

### 42. `[MEMORY]` block_data_init · `Context::new`

Lowered `BLOCK DATA SEMDBD` (2339 initialized words) into `Context::new()`.

### 43. `[ANALYZE]` select_unit · `sdcom4`

Inspecting `vendor/nastran95/mis/sdcom4.f`. Selecting `SDCOM4` next because it has no unresolved callees — clean leaf boundary. It accesses COMMON blocks `/SDCOMX/`.

### 44. `[MEMORY]` common_binding

Bound `COMMON /SDCOMX/` (ROW, C, SPFLG, START, FRSTPC, LASTPL, LASTI, SC; 66 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 45. `[CFG]` strategy_state_machine

Control flow (8 GO TOs, 6 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 46. `[CFG]` lift_do_loop · Fortran L23

Lifted Fortran `DO 48 I = START, LASTI, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 47. `[CFG]` lift_do_loop · Fortran L32

Lifted Fortran `DO 18 K = K1, C, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 48. `[CFG]` lift_do_loop · Fortran L46

Lifted Fortran `DO 28 K = I, C, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 49. `[CFG]` lift_do_loop · Fortran L56

Lifted Fortran `DO 38 K = I, LASTPL, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 50. `[ORACLE]` synthesize_driver · `sdcom4`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/sdcom4.f` and matching Rust parity test.

### 51. `[ORACLE]` golden_captured

Compiled and ran Fortran parity driver `parity/drivers/sdcom4.f` against the pinned gfortran oracle. Captured golden `parity/golden/sdcom4.txt` (sha256: `26de612625220ce9`).

```text
gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -fallow-argument-mismatch -Ivendor/nastran95/mis -Ivendor/nastran95/mds -Ivendor/nastran95/bd -o /tmp/rusty_oracle_drv parity/drivers/sdcom4.f vendor/nastran95/mis/sdcom4.f && timeout 30 /tmp/rusty_oracle_drv
```

### 52. `[ANALYZE]` select_unit · `khrfn1`

Inspecting `vendor/nastran95/mds/khrfn1.f`. Selecting `KHRFN1` next because it has no unresolved callees — clean leaf boundary. It touches no COMMON blocks.

### 53. `[MEMORY]` equivalence_lowered

Lowered 2 local `EQUIVALENCE` group(s) (4 aliased symbols) to zero-`unsafe` `WordBuf` storage.

### 54. `[CFG]` strategy_structured

Control flow (0 GO TOs, 0 labels) is cleanly reducible. Lifted directly to structured Rust `if`/`while`/`loop` with zero state-machine boilerplate.

### 55. `[ORACLE]` synthesize_driver · `khrfn1`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/khrfn1.f` and matching Rust parity test.

### 56. `[ORACLE]` golden_captured

Compiled and ran Fortran parity driver `parity/drivers/khrfn1.f` against the pinned gfortran oracle. Captured golden `parity/golden/khrfn1.txt` (sha256: `bc291ca4a0f450b7`).

```text
gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -fallow-argument-mismatch -Ivendor/nastran95/mds -Ivendor/nastran95/mis -Ivendor/nastran95/bd -o /tmp/rusty_oracle_drv parity/drivers/khrfn1.f vendor/nastran95/mds/khrfn1.f && timeout 30 /tmp/rusty_oracle_drv
```

### 57. `[ANALYZE]` select_unit · `smcrtr`

Inspecting `vendor/nastran95/mis/smcrtr.f`. Selecting `SMCRTR` next because it has no unresolved callees — clean leaf boundary. It accesses COMMON blocks `/SFACT/`, `/SMCOMX/`, `/SMCOMY/`, `/STURMX/`, `/SYSTEM/`, `/ZZZZZZ/`.

### 58. `[MEMORY]` common_binding

Bound `COMMON /SMCOMX/` (NCOL, IERROR, IVWRDS, MAXNAC, NSPILL, MAXINLOP, IDBASE, IDBMAX, IBUF1, IBUF2, OPNSCR, IOLOOP, IILOOP, LASCOL, KROW, KROWS, KROWN, KRIDX, KRIDXN, JRIDXN, JROW, JROWS, JROWN, JRIDX, JVIDX, IROW1, IROWN, KFRCOL, KLSCOL, KLSROW, IOL, IIL, KTYPE, ISKIP, INDEXV, INDEXVD, JCOL, KAROWS, MXRECL, NVTERM, KCOL, MAXNCOL, MEMFRE, MEMCOL1, MEMLCK, MEMLAS, MEMCOLN, ISPILL, KPREC, NBANDW, MAXNAR, MBLK, MOBLK; 81 words). Layout is consistent across the corpus, so it maps directly to typed slice/struct parameters.

### 59. `[MEMORY]` common_binding

Bound `COMMON /SMCOMY/` (DAJJR, DAJJI, AJJR, AJJI; 6 words). Layout is consistent across the corpus, so it maps directly to typed slice/struct parameters.

### 60. `[MEMORY]` common_binding

Bound `COMMON /SYSTEM/` (ISYSBF, NOUT, DUM1, NBPW, DUM2, ISPREC; 178 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 61. `[MEMORY]` common_binding

Bound `COMMON /SFACT/` (MCB, LLL, DBC, ISCR1, ISCR2, LCORE, DDR, DDC, POWER, SCR3, MINDD, CHLSKY; 38 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 62. `[MEMORY]` common_binding

Bound `COMMON /STURMX/` (STURM, SHFTPT, KEEP, PTSHFT, NR; 6 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 63. `[MEMORY]` common_binding

Bound `COMMON /ZZZZZZ/` (XNS; 14000000 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 64. `[CFG]` strategy_state_machine

Control flow (21 GO TOs, 21 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 65. `[CFG]` lift_do_loop · Fortran L45

Lifted Fortran `DO 1015 K = 1, NUM, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 66. `[CFG]` lift_do_loop · Fortran L56

Lifted Fortran `DO 1025 K = 1, NUM, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 67. `[CFG]` lift_do_loop · Fortran L67

Lifted Fortran `DO 1035 K = 1, NUM, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 68. `[CFG]` lift_do_loop · Fortran L78

Lifted Fortran `DO 1045 K = 1, NUM, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 69. `[CFG]` lift_do_loop · Fortran L90

Lifted Fortran `DO 2015 K = 1, NUM, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 70. `[CFG]` lift_do_loop · Fortran L102

Lifted Fortran `DO 2025 K = 1, NUM, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 71. `[CFG]` lift_do_loop · Fortran L114

Lifted Fortran `DO 2035 K = 1, NUM, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 72. `[CFG]` lift_do_loop · Fortran L126

Lifted Fortran `DO 2045 K = 1, NUM, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 73. `[CFG]` lift_do_loop · Fortran L139

Lifted Fortran `DO 3015 K = 1, NUM, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 74. `[CFG]` lift_do_loop · Fortran L151

Lifted Fortran `DO 3025 K = 1, NUM, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 75. `[CFG]` lift_do_loop · Fortran L163

Lifted Fortran `DO 3035 K = 1, NUM, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 76. `[CFG]` lift_do_loop · Fortran L174

Lifted Fortran `DO 3045 K = 1, NUM, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 77. `[CFG]` lift_do_loop · Fortran L186

Lifted Fortran `DO 4015 K = 1, NUM, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 78. `[CFG]` lift_do_loop · Fortran L199

Lifted Fortran `DO 4025 K = 1, NUM, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 79. `[CFG]` lift_do_loop · Fortran L212

Lifted Fortran `DO 4035 K = 1, NUM, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 80. `[CFG]` lift_do_loop · Fortran L224

Lifted Fortran `DO 4045 K = 1, NUM, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 81. `[ORACLE]` synthesize_driver · `smcrtr`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/smcrtr.f` and matching Rust parity test.

### 82. `[ORACLE]` golden_captured

Compiled and ran Fortran parity driver `parity/drivers/smcrtr.f` against the pinned gfortran oracle. Captured golden `parity/golden/smcrtr.txt` (sha256: `43247f502949e836`).

```text
gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -fallow-argument-mismatch -Ivendor/nastran95/mis -Ivendor/nastran95/mds -Ivendor/nastran95/bd -o /tmp/rusty_oracle_drv parity/drivers/smcrtr.f vendor/nastran95/mis/smcrtr.f && timeout 30 /tmp/rusty_oracle_drv
```

### 83. `[ANALYZE]` select_unit · `smcccd`

Inspecting `vendor/nastran95/mis/smcccd.f`. `SMCCCD` is a leaf routine with zero external calls, so it can be ported and verified in complete isolation. It touches no COMMON blocks.

### 84. `[CFG]` strategy_structured

Control flow (0 GO TOs, 0 labels) is cleanly reducible. Lifted directly to structured Rust `if`/`while`/`loop` with zero state-machine boilerplate.

### 85. `[CFG]` lift_do_loop · Fortran L3

Lifted Fortran `DO 10 I = 1, ILIM, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 86. `[ORACLE]` synthesize_driver · `smcccd`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/smcccd.f` and matching Rust parity test.

### 87. `[ORACLE]` golden_captured

Compiled and ran Fortran parity driver `parity/drivers/smcccd.f` against the pinned gfortran oracle. Captured golden `parity/golden/smcccd.txt` (sha256: `6ca6d690b70967de`).

```text
gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -fallow-argument-mismatch -Ivendor/nastran95/mis -Ivendor/nastran95/mds -Ivendor/nastran95/bd -o /tmp/rusty_oracle_drv parity/drivers/smcccd.f vendor/nastran95/mis/smcccd.f && timeout 30 /tmp/rusty_oracle_drv
```

### 88. `[ANALYZE]` select_unit · `smchlp`

Inspecting `vendor/nastran95/mis/smchlp.f`. `SMCHLP` is a leaf routine with zero external calls, so it can be ported and verified in complete isolation. It accesses COMMON blocks `/SFACT/`, `/SMCOMX/`, `/SMCOMY/`, `/STURMX/`, `/SYSTEM/`.

### 89. `[MEMORY]` common_binding

Bound `COMMON /SMCOMX/` (NCOL, IERROR, IVWRDS, MAXNAC, NSPILL, MAXINLOP, IDBASE, IDBMAX, IBUF1, IBUF2, OPNSCR, IOLOOP, IILOOP, LASCOL, KROW, KROWS, KROWN, KRIDX, KRIDXN, JRIDXN, JROW, JROWS, JROWN, JRIDX, JVIDX, IROW1, IROWN, KFRCOL, KLSCOL, KLSROW, IOL, IIL, KTYPE, ISKIP, INDEXV, INDEXVD, JCOL, KAROWS, MXRECL, NVTERM, KCOL, MAXNCOL, MEMFRE, MEMCOL1, MEMLCK, MEMLAS, MEMCOLN, ISPILL, KPREC, NBANDW, MAXNAR, MBLK, MOBLK; 81 words). Layout is consistent across the corpus, so it maps directly to typed slice/struct parameters.

### 90. `[MEMORY]` common_binding

Bound `COMMON /SMCOMY/` (DAJJR, DAJJI, AJJR, AJJI; 6 words). Layout is consistent across the corpus, so it maps directly to typed slice/struct parameters.

### 91. `[MEMORY]` common_binding

Bound `COMMON /SYSTEM/` (ISYSBF, NOUT, DUM1, NBPW, DUM2, ISPREC; 178 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 92. `[MEMORY]` common_binding

Bound `COMMON /SFACT/` (MCB, LLL, DBC, ISCR1, ISCR2, LCORE, DDR, DDC, POWER, SCR3, MINDD, CHLSKY; 38 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 93. `[MEMORY]` common_binding

Bound `COMMON /STURMX/` (STURM, SHFTPT, KEEP, PTSHFT, NR; 6 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 94. `[CFG]` strategy_structured

Control flow (0 GO TOs, 0 labels) is cleanly reducible. Lifted directly to structured Rust `if`/`while`/`loop` with zero state-machine boilerplate.

### 95. `[ORACLE]` synthesize_driver · `smchlp`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/smchlp.f` and matching Rust parity test.

### 96. `[ORACLE]` golden_captured

Compiled and ran Fortran parity driver `parity/drivers/smchlp.f` against the pinned gfortran oracle. Captured golden `parity/golden/smchlp.txt` (sha256: `61d7e3ce4ca7786b`).

```text
gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -fallow-argument-mismatch -Ivendor/nastran95/mis -Ivendor/nastran95/mds -Ivendor/nastran95/bd -o /tmp/rusty_oracle_drv parity/drivers/smchlp.f vendor/nastran95/mis/smchlp.f && timeout 30 /tmp/rusty_oracle_drv
```

### 97. `[ANALYZE]` select_unit · `smcccs`

Inspecting `vendor/nastran95/mis/smcccs.f`. `SMCCCS` is a leaf routine with zero external calls, so it can be ported and verified in complete isolation. It touches no COMMON blocks.

### 98. `[CFG]` strategy_structured

Control flow (0 GO TOs, 0 labels) is cleanly reducible. Lifted directly to structured Rust `if`/`while`/`loop` with zero state-machine boilerplate.

### 99. `[CFG]` lift_do_loop · Fortran L3

Lifted Fortran `DO 10 I = 1, ILIM, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 100. `[ORACLE]` synthesize_driver · `smcccs`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/smcccs.f` and matching Rust parity test.

### 101. `[ORACLE]` golden_captured

Compiled and ran Fortran parity driver `parity/drivers/smcccs.f` against the pinned gfortran oracle. Captured golden `parity/golden/smcccs.txt` (sha256: `92a44a2d6bd5f7ae`).

```text
gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -fallow-argument-mismatch -Ivendor/nastran95/mis -Ivendor/nastran95/mds -Ivendor/nastran95/bd -o /tmp/rusty_oracle_drv parity/drivers/smcccs.f vendor/nastran95/mis/smcccs.f && timeout 30 /tmp/rusty_oracle_drv
```

### 102. `[VERIFY]` parity_exact

Rust parity test `nastran-core` passed with 0 bytes differing against `(suite)` (0 bytes verified).
