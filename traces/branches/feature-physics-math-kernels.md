# Rusty Feature Trace: `physics-math-kernels`

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T01:17:25Z`
- **Steps**: 35

## Reasoning Log

### 1. `[GIT]` branch_created

Created feature branch `etch/feature-physics-math-kernels` from `main`.

### 2. `[MEMORY]` unify_common_struct · `Context::condad`

Allocated unified `Context.condad` (`WordBuf::new(16)`) for `COMMON /CONDAD/` across 29 units.

### 3. `[MEMORY]` unify_common_struct · `Context::condas`

Allocated unified `Context.condas` (`WordBuf::new(16)`) for `COMMON /CONDAS/` across 153 units.

### 4. `[MEMORY]` unify_common_struct · `Context::gpta1`

Allocated unified `Context.gpta1` (`WordBuf::new(2153)`) for `COMMON /GPTA1/` across 55 units.

### 5. `[MEMORY]` unify_common_struct · `Context::system`

Allocated unified `Context.system` (`WordBuf::new(178)`) for `COMMON /SYSTEM/` across 965 units.

### 6. `[MEMORY]` unify_common_struct · `Context::xfiat`

Allocated unified `Context.xfiat` (`WordBuf::new(1103)`) for `COMMON /XFIAT/` across 34 units.

### 7. `[MEMORY]` unify_common_struct · `Context::xfist`

Allocated unified `Context.xfist` (`WordBuf::new(114)`) for `COMMON /XFIST/` across 35 units.

### 8. `[MEMORY]` block_data_init · `Context::new`

Lowered `BLOCK DATA GPTABD` (1937 initialized words) into `Context::new()`.

### 9. `[MEMORY]` block_data_init · `Context::new`

Lowered `BLOCK DATA SEMDBD` (1394 initialized words) into `Context::new()`.

### 10. `[ANALYZE]` select_unit · `cnstdd`

Inspecting `vendor/nastran95/mis/cnstdd.f`. Selecting `CNSTDD` next because it has no unresolved callees — clean leaf boundary. It accesses COMMON blocks `/CONDAD/`, `/CONDAS/`.

### 11. `[MEMORY]` common_binding

Bound `COMMON /CONDAS/` (PI, TWOPI, RADEG, DEGRA, S4PISQ; 5 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 12. `[MEMORY]` common_binding

Bound `COMMON /CONDAD/` (DPI, D2PI, RADDEG, DEGRAD, D4PISQ; 10 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 13. `[CFG]` strategy_structured

Control flow (0 GO TOs, 0 labels) is cleanly reducible. Lifted directly to structured Rust `if`/`while`/`loop` with zero state-machine boilerplate.

### 14. `[ORACLE]` synthesize_driver · `cnstdd`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/cnstdd.f` and matching Rust parity test.

### 15. `[ORACLE]` golden_captured

Compiled and ran Fortran parity driver `parity/drivers/cnstdd.f` against the pinned gfortran oracle. Captured golden `parity/golden/cnstdd.txt` (sha256: `bd9675efe919463f`).

```text
gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -o /tmp/rusty_oracle_drv parity/drivers/cnstdd.f vendor/nastran95/mis/cnstdd.f && /tmp/rusty_oracle_drv
```

### 16. `[ANALYZE]` select_unit · `csqrtx`

Inspecting `vendor/nastran95/mis/csqrtx.f`. Selecting `CSQRTX` next because it has no unresolved callees — clean leaf boundary. It touches no COMMON blocks.

### 17. `[CFG]` strategy_structured

Control flow (0 GO TOs, 0 labels) is cleanly reducible. Lifted directly to structured Rust `if`/`while`/`loop` with zero state-machine boilerplate.

### 18. `[ORACLE]` synthesize_driver · `csqrtx`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/csqrtx.f` and matching Rust parity test.

### 19. `[ORACLE]` golden_captured

Compiled and ran Fortran parity driver `parity/drivers/csqrtx.f` against the pinned gfortran oracle. Captured golden `parity/golden/csqrtx.txt` (sha256: `8d14e4b88f087446`).

```text
gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -o /tmp/rusty_oracle_drv parity/drivers/csqrtx.f vendor/nastran95/mis/csqrtx.f && /tmp/rusty_oracle_drv
```

### 20. `[ANALYZE]` select_unit · `curvps`

Inspecting `vendor/nastran95/mis/curvps.f`. Selecting `CURVPS` next because it has no unresolved callees — clean leaf boundary. It touches no COMMON blocks.

### 21. `[CFG]` strategy_state_machine

Control flow (1 GO TOs, 1 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 22. `[ORACLE]` synthesize_driver · `curvps`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/curvps.f` and matching Rust parity test.

### 23. `[ORACLE]` golden_captured

Compiled and ran Fortran parity driver `parity/drivers/curvps.f` against the pinned gfortran oracle. Captured golden `parity/golden/curvps.txt` (sha256: `f20b5926b320a79a`).

```text
gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -o /tmp/rusty_oracle_drv parity/drivers/curvps.f vendor/nastran95/mis/curvps.f && /tmp/rusty_oracle_drv
```

### 24. `[ANALYZE]` select_unit · `dapoly`

Inspecting `vendor/nastran95/mis/dapoly.f`. Selecting `DAPOLY` next because it has no unresolved callees — clean leaf boundary. It touches no COMMON blocks.

### 25. `[CFG]` strategy_structured

Control flow (0 GO TOs, 0 labels) is cleanly reducible. Lifted directly to structured Rust `if`/`while`/`loop` with zero state-machine boilerplate.

### 26. `[CFG]` lift_do_loop · Fortran L17

Lifted Fortran `DO 10 I = 1, 2, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 27. `[CFG]` lift_do_loop · Fortran L18

Lifted Fortran `DO 10 J = 1, N, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 28. `[CFG]` lift_do_loop · Fortran L23

Lifted Fortran `DO 20 NN = 1, N, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 29. `[ORACLE]` synthesize_driver · `dapoly`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/dapoly.f` and matching Rust parity test.

### 30. `[ORACLE]` golden_captured

Compiled and ran Fortran parity driver `parity/drivers/dapoly.f` against the pinned gfortran oracle. Captured golden `parity/golden/dapoly.txt` (sha256: `ff2ae30c22a09f9b`).

```text
gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -o /tmp/rusty_oracle_drv parity/drivers/dapoly.f vendor/nastran95/mis/dapoly.f && /tmp/rusty_oracle_drv
```

### 31. `[ANALYZE]` select_unit · `dipole`

Inspecting `vendor/nastran95/mis/dipole.f`. `DIPOLE` is a leaf routine with zero external calls, so it can be ported and verified in complete isolation. It touches no COMMON blocks.

### 32. `[CFG]` strategy_state_machine

Control flow (4 GO TOs, 3 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 33. `[ORACLE]` synthesize_driver · `dipole`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/dipole.f` and matching Rust parity test.

### 34. `[ORACLE]` golden_captured

Compiled and ran Fortran parity driver `parity/drivers/dipole.f` against the pinned gfortran oracle. Captured golden `parity/golden/dipole.txt` (sha256: `d002146cf5746bf8`).

```text
gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -o /tmp/rusty_oracle_drv parity/drivers/dipole.f vendor/nastran95/mis/dipole.f && /tmp/rusty_oracle_drv
```

### 35. `[VERIFY]` parity_exact

Rust parity test `nastran-core` passed with 0 bytes differing against `(suite)` (0 bytes verified).
