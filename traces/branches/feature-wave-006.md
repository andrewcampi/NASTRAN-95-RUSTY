# Rusty Feature Trace: `wave-006`

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T13:51:36Z`
- **Steps**: 32

## Reasoning Log

### 1. `[GIT]` branch_created

Created feature branch `etch/feature-wave-006` from `main`.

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

### 13. `[ANALYZE]` select_unit · `bisloc`

Inspecting `vendor/nastran95/mis/bisloc.f`. `BISLOC` is a leaf routine with zero external calls, so it can be ported and verified in complete isolation. It touches no COMMON blocks.

### 14. `[CFG]` strategy_state_machine

Control flow (10 GO TOs, 14 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 15. `[CFG]` lift_arith_if · Fortran L23

Line 23 `IF (ID-ARR(J)) 30,90,40`: 3-way branch to L30/L90/L40

### 16. `[CFG]` lift_arith_if · Fortran L27

Line 27 `IF (KHI-KLO -1) 100,60,10`: 3-way branch to L100/L60/L10

### 17. `[CFG]` lift_do_loop · Fortran L44

Lifted Fortran `DO 130 J = 1, KHI, LEN` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 18. `[CFG]` lift_arith_if · Fortran L45

Line 45 `IF (ARR(J)-ID) 130,90,140`: 3-way branch to L130/L90/L140

### 19. `[ORACLE]` synthesize_driver · `bisloc`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/bisloc.f` and matching Rust parity test.

### 20. `[ORACLE]` golden_captured

Compiled and ran Fortran parity driver `parity/drivers/bisloc.f` against the pinned gfortran oracle. Captured golden `parity/golden/bisloc.txt` (sha256: `4a896525207544c7`).

```text
gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -o /tmp/rusty_oracle_drv parity/drivers/bisloc.f vendor/nastran95/mis/bisloc.f && /tmp/rusty_oracle_drv
```

### 21. `[ANALYZE]` select_unit · `ai`

Inspecting `vendor/nastran95/mis/ai.f`. `AI` calls `BINT`, `F6211`, `F89`, `FF100`, all of which are already resolved in the port graph. It touches no COMMON blocks.

### 22. `[CFG]` strategy_state_machine

Control flow (12 GO TOs, 10 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 23. `[CFG]` lift_arith_if · Fortran L20

Line 20 `IF (IQ + 1) 100,300,50`: 3-way branch to L100/L300/L50

### 24. `[CFG]` lift_arith_if · Fortran L44

Line 44 `IF (IP + 1) 400,500,301`: 3-way branch to L400/L500/L301

### 25. `[ORACLE]` synthesize_driver · `ai`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/ai.f` and matching Rust parity test.

### 26. `[ORACLE]` golden_captured

Compiled and ran Fortran parity driver `parity/drivers/ai.f` against the pinned gfortran oracle. Captured golden `parity/golden/ai.txt` (sha256: `acda9e5cee034bd9`).

```text
gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -o /tmp/rusty_oracle_drv parity/drivers/ai.f vendor/nastran95/mis/ai.f vendor/nastran95/mis/ff100.f vendor/nastran95/mis/f89.f vendor/nastran95/mis/f6211.f vendor/nastran95/mis/bint.f && /tmp/rusty_oracle_drv
```

### 27. `[ANALYZE]` select_unit · `alg7`

Inspecting `vendor/nastran95/mis/alg7.f`. Selecting `ALG7` next because it has no unresolved callees — clean leaf boundary. It accesses COMMON blocks `/GAS/`.

### 28. `[MEMORY]` common_binding

Bound `COMMON /GAS/` (G, EJ, R, CP, GAMMA, ROJCP; 6 words). Layout is consistent across the corpus, so it maps directly to typed slice/struct parameters.

### 29. `[CFG]` strategy_structured

Control flow (0 GO TOs, 0 labels) is cleanly reducible. Lifted directly to structured Rust `if`/`while`/`loop` with zero state-machine boilerplate.

### 30. `[ORACLE]` synthesize_driver · `alg7`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/alg7.f` and matching Rust parity test.

### 31. `[ORACLE]` golden_captured

Compiled and ran Fortran parity driver `parity/drivers/alg7.f` against the pinned gfortran oracle. Captured golden `parity/golden/alg7.txt` (sha256: `1c7c45e6bb8b23a6`).

```text
gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -o /tmp/rusty_oracle_drv parity/drivers/alg7.f vendor/nastran95/mis/alg7.f && /tmp/rusty_oracle_drv
```

### 32. `[VERIFY]` parity_exact

Rust parity test `nastran-core` passed with 0 bytes differing against `(suite)` (0 bytes verified).
