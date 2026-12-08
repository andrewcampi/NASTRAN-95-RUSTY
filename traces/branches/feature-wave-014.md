# Rusty Feature Trace: `wave-014`

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T14:21:28Z`
- **Steps**: 34

## Reasoning Log

### 1. `[GIT]` branch_created

Created feature branch `etch/feature-wave-014` from `main`.

### 2. `[MEMORY]` unify_common_struct · `Context::bandb`

Allocated unified `Context.bandb` (`WordBuf::new(16)`) for `COMMON /BANDB/` across 16 units.

### 3. `[MEMORY]` unify_common_struct · `Context::bandg`

Allocated unified `Context.bandg` (`WordBuf::new(16)`) for `COMMON /BANDG/` across 8 units.

### 4. `[MEMORY]` unify_common_struct · `Context::bands`

Allocated unified `Context.bands` (`WordBuf::new(16)`) for `COMMON /BANDS/` across 26 units.

### 5. `[MEMORY]` unify_common_struct · `Context::condad`

Allocated unified `Context.condad` (`WordBuf::new(16)`) for `COMMON /CONDAD/` across 29 units.

### 6. `[MEMORY]` unify_common_struct · `Context::condas`

Allocated unified `Context.condas` (`WordBuf::new(16)`) for `COMMON /CONDAS/` across 153 units.

### 7. `[MEMORY]` unify_common_struct · `Context::gas`

Allocated unified `Context.gas` (`WordBuf::new(16)`) for `COMMON /GAS/` across 9 units.

### 8. `[MEMORY]` unify_common_struct · `Context::gpta1`

Allocated unified `Context.gpta1` (`WordBuf::new(2153)`) for `COMMON /GPTA1/` across 55 units.

### 9. `[MEMORY]` unify_common_struct · `Context::system`

Allocated unified `Context.system` (`WordBuf::new(178)`) for `COMMON /SYSTEM/` across 965 units.

### 10. `[MEMORY]` unify_common_struct · `Context::ud300c`

Allocated unified `Context.ud300c` (`WordBuf::new(8429)`) for `COMMON /UD300C/` across 10 units.

### 11. `[MEMORY]` unify_common_struct · `Context::ud3prt`

Allocated unified `Context.ud3prt` (`WordBuf::new(16)`) for `COMMON /UD3PRT/` across 9 units.

### 12. `[MEMORY]` unify_common_struct · `Context::upage`

Allocated unified `Context.upage` (`WordBuf::new(16)`) for `COMMON /UPAGE/` across 2 units.

### 13. `[MEMORY]` unify_common_struct · `Context::xfiat`

Allocated unified `Context.xfiat` (`WordBuf::new(1103)`) for `COMMON /XFIAT/` across 34 units.

### 14. `[MEMORY]` unify_common_struct · `Context::xfist`

Allocated unified `Context.xfist` (`WordBuf::new(114)`) for `COMMON /XFIST/` across 35 units.

### 15. `[MEMORY]` block_data_init · `Context::new`

Lowered `BLOCK DATA GPTABD` (1937 initialized words) into `Context::new()`.

### 16. `[MEMORY]` block_data_init · `Context::new`

Lowered `BLOCK DATA SEMDBD` (1394 initialized words) into `Context::new()`.

### 17. `[ANALYZE]` select_unit · `mindeg`

Inspecting `vendor/nastran95/mis/mindeg.f`. `MINDEG` is a leaf routine with zero external calls, so it can be ported and verified in complete isolation. It accesses COMMON blocks `/BANDS/`.

### 18. `[MEMORY]` common_binding

Bound `COMMON /BANDS/` (NN; 11 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 19. `[CFG]` strategy_state_machine

Control flow (3 GO TOs, 4 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 20. `[CFG]` lift_do_loop · Fortran L13

Lifted Fortran `DO 100 I = 1, NN, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 21. `[CFG]` lift_arith_if · Fortran L14

Line 14 `IF (NC) 40,50,40`: 3-way branch to L40/L50/L40

### 22. `[CFG]` lift_arith_if · Fortran L15

Line 15 `IF (IC(I) -NC) 100,50,100`: 3-way branch to L100/L50/L100

### 23. `[CFG]` lift_arith_if · Fortran L16

Line 16 `IF (M-IDEG(I)) 100,100,60`: folded `<= 0` -> L100, `> 0` -> L60

### 24. `[ORACLE]` synthesize_driver · `mindeg`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/mindeg.f` and matching Rust parity test.

### 25. `[ORACLE]` golden_captured

Compiled and ran Fortran parity driver `parity/drivers/mindeg.f` against the pinned gfortran oracle. Captured golden `parity/golden/mindeg.txt` (sha256: `6c0ce9ad7ea71c1a`).

```text
gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -o /tmp/rusty_oracle_drv parity/drivers/mindeg.f vendor/nastran95/mis/mindeg.f && /tmp/rusty_oracle_drv
```

### 26. `[ANALYZE]` select_unit · `rsetup`

Inspecting `vendor/nastran95/mis/rsetup.f`. Selecting `RSETUP` next because it has no unresolved callees — clean leaf boundary. It accesses COMMON blocks `/BANDB/`, `/BANDG/`.

### 27. `[MEMORY]` common_binding

Bound `COMMON /BANDB/` (DUM3B, NGRID; 9 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 28. `[MEMORY]` common_binding

Bound `COMMON /BANDG/` (N, IDPTH; 3 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 29. `[CFG]` strategy_state_machine

Control flow (4 GO TOs, 3 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 30. `[CFG]` lift_do_loop · Fortran L24

Lifted Fortran `DO 30 I = 1, IDPTH, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 31. `[CFG]` lift_do_loop · Fortran L26

Lifted Fortran `DO 140 I = 1, N, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 32. `[ORACLE]` synthesize_driver · `rsetup`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/rsetup.f` and matching Rust parity test.

### 33. `[ORACLE]` golden_captured

Compiled and ran Fortran parity driver `parity/drivers/rsetup.f` against the pinned gfortran oracle. Captured golden `parity/golden/rsetup.txt` (sha256: `0570394ef7815e70`).

```text
gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -o /tmp/rusty_oracle_drv parity/drivers/rsetup.f vendor/nastran95/mis/rsetup.f && /tmp/rusty_oracle_drv
```

### 34. `[VERIFY]` parity_exact

Rust parity test `nastran-core` passed with 0 bytes differing against `(suite)` (0 bytes verified).
