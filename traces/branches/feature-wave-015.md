# Rusty Feature Trace: `wave-015`

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T14:23:23Z`
- **Steps**: 43

## Reasoning Log

### 1. `[GIT]` branch_created

Created feature branch `etch/feature-wave-015` from `main`.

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

### 17. `[ANALYZE]` select_unit · `loglog`

Inspecting `vendor/nastran95/mis/loglog.f`. `LOGLOG` is a leaf routine with zero external calls, so it can be ported and verified in complete isolation. It touches no COMMON blocks.

### 18. `[CFG]` strategy_state_machine

Control flow (0 GO TOs, 2 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 19. `[ORACLE]` synthesize_driver · `loglog`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/loglog.f` and matching Rust parity test.

### 20. `[ORACLE]` golden_captured

Compiled and ran Fortran parity driver `parity/drivers/loglog.f` against the pinned gfortran oracle. Captured golden `parity/golden/loglog.txt` (sha256: `8cd5746740d601d6`).

```text
gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -o /tmp/rusty_oracle_drv parity/drivers/loglog.f vendor/nastran95/mis/loglog.f && /tmp/rusty_oracle_drv
```

### 21. `[ANALYZE]` select_unit · `encode`

Inspecting `vendor/nastran95/mis/encode.f`. Selecting `ENCODE` next because it has no unresolved callees — clean leaf boundary. It touches no COMMON blocks.

### 22. `[CFG]` strategy_structured

Control flow (1 GO TOs, 1 labels) is cleanly reducible. Lifted directly to structured Rust `if`/`while`/`loop` with zero state-machine boilerplate.

### 23. `[CFG]` lift_do_loop · Fortran L11

Lifted Fortran `DO 1 I = 1, 6, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 24. `[ORACLE]` synthesize_driver · `encode`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/encode.f` and matching Rust parity test.

### 25. `[ORACLE]` golden_captured

Compiled and ran Fortran parity driver `parity/drivers/encode.f` against the pinned gfortran oracle. Captured golden `parity/golden/encode.txt` (sha256: `3115b3070696e47e`).

```text
gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -o /tmp/rusty_oracle_drv parity/drivers/encode.f vendor/nastran95/mis/encode.f && /tmp/rusty_oracle_drv
```

### 26. `[ANALYZE]` select_unit · `geloop`

Inspecting `vendor/nastran95/mis/geloop.f`. Selecting `GELOOP` next because it has no unresolved callees — clean leaf boundary. It touches no COMMON blocks.

### 27. `[CFG]` strategy_structured

Control flow (3 GO TOs, 1 labels) is cleanly reducible. Lifted directly to structured Rust `if`/`while`/`loop` with zero state-machine boilerplate.

### 28. `[CFG]` lift_do_loop · Fortran L22

Lifted Fortran `DO 10 I = 1, NPTSM1, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 29. `[CFG]` lift_do_loop · Fortran L47

Lifted Fortran `DO 5 II = 1, 3, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 30. `[ORACLE]` synthesize_driver · `geloop`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/geloop.f` and matching Rust parity test.

### 31. `[ORACLE]` golden_captured

Compiled and ran Fortran parity driver `parity/drivers/geloop.f` against the pinned gfortran oracle. Captured golden `parity/golden/geloop.txt` (sha256: `d002146cf5746bf8`).

```text
gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -o /tmp/rusty_oracle_drv parity/drivers/geloop.f vendor/nastran95/mis/geloop.f && /tmp/rusty_oracle_drv
```

### 32. `[ANALYZE]` select_unit · `bislc2`

Inspecting `vendor/nastran95/mis/bislc2.f`. Selecting `BISLC2` next because it has no unresolved callees — clean leaf boundary. It touches no COMMON blocks.

### 33. `[CFG]` strategy_state_machine

Control flow (7 GO TOs, 11 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 34. `[CFG]` lift_arith_if · Fortran L19

Line 19 `IF (ID(1) - AA(1,K)) 30,25,40`: 3-way branch to L30/L25/L40

### 35. `[CFG]` lift_arith_if · Fortran L20

Line 20 `IF (ID(2) - AA(2,K)) 30,90,40`: 3-way branch to L30/L90/L40

### 36. `[CFG]` lift_arith_if · Fortran L24

Line 24 `IF (KHI-KLO -1) 100,60,10`: 3-way branch to L100/L60/L10

### 37. `[ORACLE]` synthesize_driver · `bislc2`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/bislc2.f` and matching Rust parity test.

### 38. `[ORACLE]` golden_captured

Compiled and ran Fortran parity driver `parity/drivers/bislc2.f` against the pinned gfortran oracle. Captured golden `parity/golden/bislc2.txt` (sha256: `bbd597e26fcdab9a`).

```text
gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -o /tmp/rusty_oracle_drv parity/drivers/bislc2.f vendor/nastran95/mis/bislc2.f && /tmp/rusty_oracle_drv
```

### 39. `[ANALYZE]` select_unit · `dadotb`

Inspecting `vendor/nastran95/mis/dadotb.f`. `DADOTB` is a leaf routine with zero external calls, so it can be ported and verified in complete isolation. It touches no COMMON blocks.

### 40. `[CFG]` strategy_structured

Control flow (0 GO TOs, 0 labels) is cleanly reducible. Lifted directly to structured Rust `if`/`while`/`loop` with zero state-machine boilerplate.

### 41. `[ORACLE]` synthesize_driver · `dadotb`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/dadotb.f` and matching Rust parity test.

### 42. `[ORACLE]` golden_captured

Compiled and ran Fortran parity driver `parity/drivers/dadotb.f` against the pinned gfortran oracle. Captured golden `parity/golden/dadotb.txt` (sha256: `daf45e0af32a7283`).

```text
gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -o /tmp/rusty_oracle_drv parity/drivers/dadotb.f vendor/nastran95/mis/dadotb.f && /tmp/rusty_oracle_drv
```

### 43. `[VERIFY]` parity_exact

Rust parity test `nastran-core` passed with 0 bytes differing against `(suite)` (0 bytes verified).
