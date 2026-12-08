# Rusty Feature Trace: `wave-003`

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T13:32:46Z`
- **Steps**: 39

## Reasoning Log

### 1. `[GIT]` branch_created

Created feature branch `etch/feature-wave-003` from `main`.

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

### 7. `[MEMORY]` unify_common_struct · `Context::ud3prt`

Allocated unified `Context.ud3prt` (`WordBuf::new(16)`) for `COMMON /UD3PRT/` across 9 units.

### 8. `[MEMORY]` unify_common_struct · `Context::upage`

Allocated unified `Context.upage` (`WordBuf::new(16)`) for `COMMON /UPAGE/` across 2 units.

### 9. `[MEMORY]` unify_common_struct · `Context::xfiat`

Allocated unified `Context.xfiat` (`WordBuf::new(1103)`) for `COMMON /XFIAT/` across 34 units.

### 10. `[MEMORY]` unify_common_struct · `Context::xfist`

Allocated unified `Context.xfist` (`WordBuf::new(114)`) for `COMMON /XFIST/` across 35 units.

### 11. `[MEMORY]` block_data_init · `Context::new`

Lowered `BLOCK DATA GPTABD` (1937 initialized words) into `Context::new()`.

### 12. `[MEMORY]` block_data_init · `Context::new`

Lowered `BLOCK DATA SEMDBD` (1394 initialized words) into `Context::new()`.

### 13. `[ANALYZE]` select_unit · `alg03`

Inspecting `vendor/nastran95/mis/alg03.f`. Selecting `ALG03` next because it has no unresolved callees — clean leaf boundary. It accesses COMMON blocks `/UD3PRT/`, `/UPAGE/`.

### 14. `[MEMORY]` common_binding

Bound `COMMON /UPAGE/` (LIMIT, LQ; 2 words). Layout is consistent across the corpus, so it maps directly to typed slice/struct parameters.

### 15. `[MEMORY]` common_binding

Bound `COMMON /UD3PRT/` (IPRTC; 3 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 16. `[CFG]` strategy_structured

Control flow (0 GO TOs, 0 labels) is cleanly reducible. Lifted directly to structured Rust `if`/`while`/`loop` with zero state-machine boilerplate.

### 17. `[ORACLE]` synthesize_driver · `alg03`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/alg03.f` and matching Rust parity test.

### 18. `[ORACLE]` golden_captured

Compiled and ran Fortran parity driver `parity/drivers/alg03.f` against the pinned gfortran oracle. Captured golden `parity/golden/alg03.txt` (sha256: `b0688bb9a07770df`).

```text
gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -o /tmp/rusty_oracle_drv parity/drivers/alg03.f vendor/nastran95/mis/alg03.f && /tmp/rusty_oracle_drv
```

### 19. `[ANALYZE]` select_unit · `alg2`

Inspecting `vendor/nastran95/mis/alg2.f`. `ALG2` is a leaf routine with zero external calls, so it can be ported and verified in complete isolation. It accesses COMMON blocks `/GAS/`.

### 20. `[MEMORY]` common_binding

Bound `COMMON /GAS/` (G, EJ, R, CP, GAMMA, ROJCP; 6 words). Layout is consistent across the corpus, so it maps directly to typed slice/struct parameters.

### 21. `[CFG]` strategy_structured

Control flow (0 GO TOs, 0 labels) is cleanly reducible. Lifted directly to structured Rust `if`/`while`/`loop` with zero state-machine boilerplate.

### 22. `[ORACLE]` synthesize_driver · `alg2`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/alg2.f` and matching Rust parity test.

### 23. `[ORACLE]` golden_captured

Compiled and ran Fortran parity driver `parity/drivers/alg2.f` against the pinned gfortran oracle. Captured golden `parity/golden/alg2.txt` (sha256: `d4e633538a05decd`).

```text
gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -o /tmp/rusty_oracle_drv parity/drivers/alg2.f vendor/nastran95/mis/alg2.f && /tmp/rusty_oracle_drv
```

### 24. `[ANALYZE]` select_unit · `alg3`

Inspecting `vendor/nastran95/mis/alg3.f`. Selecting `ALG3` next because it has no unresolved callees — clean leaf boundary. It accesses COMMON blocks `/GAS/`.

### 25. `[MEMORY]` common_binding

Bound `COMMON /GAS/` (G, EJ, R, CP, GAMMA, ROJCP; 6 words). Layout is consistent across the corpus, so it maps directly to typed slice/struct parameters.

### 26. `[CFG]` strategy_structured

Control flow (0 GO TOs, 0 labels) is cleanly reducible. Lifted directly to structured Rust `if`/`while`/`loop` with zero state-machine boilerplate.

### 27. `[ORACLE]` synthesize_driver · `alg3`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/alg3.f` and matching Rust parity test.

### 28. `[ORACLE]` golden_captured

Compiled and ran Fortran parity driver `parity/drivers/alg3.f` against the pinned gfortran oracle. Captured golden `parity/golden/alg3.txt` (sha256: `d4e633538a05decd`).

```text
gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -o /tmp/rusty_oracle_drv parity/drivers/alg3.f vendor/nastran95/mis/alg3.f && /tmp/rusty_oracle_drv
```

### 29. `[ANALYZE]` select_unit · `alg4`

Inspecting `vendor/nastran95/mis/alg4.f`. `ALG4` is a leaf routine with zero external calls, so it can be ported and verified in complete isolation. It accesses COMMON blocks `/GAS/`.

### 30. `[MEMORY]` common_binding

Bound `COMMON /GAS/` (G, EJ, R, CP, GAMMA, ROJCP; 6 words). Layout is consistent across the corpus, so it maps directly to typed slice/struct parameters.

### 31. `[CFG]` strategy_structured

Control flow (0 GO TOs, 0 labels) is cleanly reducible. Lifted directly to structured Rust `if`/`while`/`loop` with zero state-machine boilerplate.

### 32. `[ORACLE]` synthesize_driver · `alg4`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/alg4.f` and matching Rust parity test.

### 33. `[ORACLE]` golden_captured

Compiled and ran Fortran parity driver `parity/drivers/alg4.f` against the pinned gfortran oracle. Captured golden `parity/golden/alg4.txt` (sha256: `648ebc2192bfda0d`).

```text
gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -o /tmp/rusty_oracle_drv parity/drivers/alg4.f vendor/nastran95/mis/alg4.f && /tmp/rusty_oracle_drv
```

### 34. `[ANALYZE]` select_unit · `alg9`

Inspecting `vendor/nastran95/mis/alg9.f`. `ALG9` is a leaf routine with zero external calls, so it can be ported and verified in complete isolation. It accesses COMMON blocks `/GAS/`.

### 35. `[MEMORY]` common_binding

Bound `COMMON /GAS/` (G, EJ, R, CP, GAMMA, ROJCP; 6 words). Layout is consistent across the corpus, so it maps directly to typed slice/struct parameters.

### 36. `[CFG]` strategy_structured

Control flow (0 GO TOs, 0 labels) is cleanly reducible. Lifted directly to structured Rust `if`/`while`/`loop` with zero state-machine boilerplate.

### 37. `[ORACLE]` synthesize_driver · `alg9`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/alg9.f` and matching Rust parity test.

### 38. `[ORACLE]` golden_captured

Compiled and ran Fortran parity driver `parity/drivers/alg9.f` against the pinned gfortran oracle. Captured golden `parity/golden/alg9.txt` (sha256: `a6f958a89be69404`).

```text
gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -o /tmp/rusty_oracle_drv parity/drivers/alg9.f vendor/nastran95/mis/alg9.f && /tmp/rusty_oracle_drv
```

### 39. `[VERIFY]` parity_exact

Rust parity test `nastran-core` passed with 0 bytes differing against `(suite)` (0 bytes verified).
