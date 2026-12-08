# Rusty Feature Trace: `wave-005`

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T13:46:30Z`
- **Steps**: 50

## Reasoning Log

### 1. `[GIT]` branch_created

Created feature branch `etch/feature-wave-005` from `main`.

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

### 13. `[ANALYZE]` select_unit · `alg18`

Inspecting `vendor/nastran95/mis/alg18.f`. Selecting `ALG18` next because it has no unresolved callees — clean leaf boundary. It touches no COMMON blocks.

### 14. `[CFG]` strategy_state_machine

Control flow (1 GO TOs, 1 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 15. `[CFG]` lift_do_loop · Fortran L18

Lifted Fortran `DO 10 J = I3, I2, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 16. `[CFG]` lift_do_loop · Fortran L26

Lifted Fortran `DO 30 J = I3, I2, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 17. `[ORACLE]` synthesize_driver · `alg18`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/alg18.f` and matching Rust parity test.

### 18. `[ORACLE]` golden_captured

Compiled and ran Fortran parity driver `parity/drivers/alg18.f` against the pinned gfortran oracle. Captured golden `parity/golden/alg18.txt` (sha256: `8f6f271a8c2cf2ca`).

```text
gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -o /tmp/rusty_oracle_drv parity/drivers/alg18.f vendor/nastran95/mis/alg18.f && /tmp/rusty_oracle_drv
```

### 19. `[ANALYZE]` select_unit · `alg01`

Inspecting `vendor/nastran95/mis/alg01.f`. `ALG01` is a leaf routine with zero external calls, so it can be ported and verified in complete isolation. It touches no COMMON blocks.

### 20. `[CFG]` strategy_state_machine

Control flow (13 GO TOs, 13 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 21. `[CFG]` lift_do_loop · Fortran L13

Lifted Fortran `DO 110 I = 2, N, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 22. `[CFG]` lift_do_loop · Fortran L24

Lifted Fortran `DO 120 II = 2, NDATA, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 23. `[CFG]` lift_do_loop · Fortran L32

Lifted Fortran `DO 200 I = 1, NXY, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 24. `[CFG]` lift_do_loop · Fortran L59

Lifted Fortran `DO 220 I = 1, NXY, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 25. `[CFG]` lift_do_loop · Fortran L64

Lifted Fortran `DO 250 I = 1, NXY, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 26. `[CFG]` lift_do_loop · Fortran L72

Lifted Fortran `DO 260 I = 1, NXY, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 27. `[ORACLE]` synthesize_driver · `alg01`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/alg01.f` and matching Rust parity test.

### 28. `[ORACLE]` golden_captured

Compiled and ran Fortran parity driver `parity/drivers/alg01.f` against the pinned gfortran oracle. Captured golden `parity/golden/alg01.txt` (sha256: `f3ec9f0395eb8d77`).

```text
gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -o /tmp/rusty_oracle_drv parity/drivers/alg01.f vendor/nastran95/mis/alg01.f && /tmp/rusty_oracle_drv
```

### 29. `[ANALYZE]` select_unit · `alg29`

Inspecting `vendor/nastran95/mis/alg29.f`. Selecting `ALG29` next because it has no unresolved callees — clean leaf boundary. It touches no COMMON blocks.

### 30. `[CFG]` strategy_structured

Control flow (0 GO TOs, 0 labels) is cleanly reducible. Lifted directly to structured Rust `if`/`while`/`loop` with zero state-machine boilerplate.

### 31. `[CFG]` lift_do_loop · Fortran L8

Lifted Fortran `DO 100 J = 3, N2, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 32. `[ORACLE]` synthesize_driver · `alg29`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/alg29.f` and matching Rust parity test.

### 33. `[ORACLE]` golden_captured

Compiled and ran Fortran parity driver `parity/drivers/alg29.f` against the pinned gfortran oracle. Captured golden `parity/golden/alg29.txt` (sha256: `b47edeb20d34c1a5`).

```text
gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -o /tmp/rusty_oracle_drv parity/drivers/alg29.f vendor/nastran95/mis/alg29.f && /tmp/rusty_oracle_drv
```

### 34. `[ANALYZE]` select_unit · `alg5`

Inspecting `vendor/nastran95/mis/alg5.f`. `ALG5` calls `ALG4`, all of which are already resolved in the port graph. It accesses COMMON blocks `/GAS/`.

### 35. `[MEMORY]` common_binding

Bound `COMMON /GAS/` (G, EJ, R, CP, GAMMA, ROJCP; 6 words). Layout is consistent across the corpus, so it maps directly to typed slice/struct parameters.

### 36. `[CFG]` strategy_structured

Control flow (0 GO TOs, 0 labels) is cleanly reducible. Lifted directly to structured Rust `if`/`while`/`loop` with zero state-machine boilerplate.

### 37. `[ORACLE]` synthesize_driver · `alg5`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/alg5.f` and matching Rust parity test.

### 38. `[ORACLE]` golden_captured

Compiled and ran Fortran parity driver `parity/drivers/alg5.f` against the pinned gfortran oracle. Captured golden `parity/golden/alg5.txt` (sha256: `d4e633538a05decd`).

```text
gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -o /tmp/rusty_oracle_drv parity/drivers/alg5.f vendor/nastran95/mis/alg5.f vendor/nastran95/mis/alg4.f && /tmp/rusty_oracle_drv
```

### 39. `[ANALYZE]` select_unit · `alg30`

Inspecting `vendor/nastran95/mis/alg30.f`. `ALG30` is a leaf routine with zero external calls, so it can be ported and verified in complete isolation. It touches no COMMON blocks.

### 40. `[CFG]` strategy_state_machine

Control flow (8 GO TOs, 7 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 41. `[CFG]` lift_do_loop · Fortran L6

Lifted Fortran `DO 100 J = 1, N, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 42. `[CFG]` lift_do_loop · Fortran L9

Lifted Fortran `DO 120 J = 1, N, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 43. `[CFG]` lift_do_loop · Fortran L11

Lifted Fortran `DO 115 L = 1, N, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 44. `[CFG]` lift_do_loop · Fortran L23

Lifted Fortran `DO 140 L = 1, N, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 45. `[CFG]` lift_do_loop · Fortran L34

Lifted Fortran `DO 160 L = 1, N, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 46. `[CFG]` lift_do_loop · Fortran L39

Lifted Fortran `DO 180 L1 = 1, N, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 47. `[CFG]` lift_do_loop · Fortran L43

Lifted Fortran `DO 170 L = 1, N, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 48. `[ORACLE]` synthesize_driver · `alg30`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/alg30.f` and matching Rust parity test.

### 49. `[ORACLE]` golden_captured

Compiled and ran Fortran parity driver `parity/drivers/alg30.f` against the pinned gfortran oracle. Captured golden `parity/golden/alg30.txt` (sha256: `db4bd5cde3d59cb6`).

```text
gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -o /tmp/rusty_oracle_drv parity/drivers/alg30.f vendor/nastran95/mis/alg30.f && /tmp/rusty_oracle_drv
```

### 50. `[VERIFY]` parity_exact

Rust parity test `nastran-core` passed with 0 bytes differing against `(suite)` (0 bytes verified).
