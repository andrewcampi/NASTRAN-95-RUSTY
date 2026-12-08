# Rusty Feature Trace: `wave-010`

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T14:15:13Z`
- **Steps**: 26

## Reasoning Log

### 1. `[GIT]` branch_created

Created feature branch `etch/feature-wave-010` from `main`.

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

### 7. `[MEMORY]` unify_common_struct · `Context::ud300c`

Allocated unified `Context.ud300c` (`WordBuf::new(8429)`) for `COMMON /UD300C/` across 10 units.

### 8. `[MEMORY]` unify_common_struct · `Context::ud3prt`

Allocated unified `Context.ud3prt` (`WordBuf::new(16)`) for `COMMON /UD3PRT/` across 9 units.

### 9. `[MEMORY]` unify_common_struct · `Context::upage`

Allocated unified `Context.upage` (`WordBuf::new(16)`) for `COMMON /UPAGE/` across 2 units.

### 10. `[MEMORY]` unify_common_struct · `Context::xfiat`

Allocated unified `Context.xfiat` (`WordBuf::new(1103)`) for `COMMON /XFIAT/` across 34 units.

### 11. `[MEMORY]` unify_common_struct · `Context::xfist`

Allocated unified `Context.xfist` (`WordBuf::new(114)`) for `COMMON /XFIST/` across 35 units.

### 12. `[MEMORY]` block_data_init · `Context::new`

Lowered `BLOCK DATA GPTABD` (1937 initialized words) into `Context::new()`.

### 13. `[MEMORY]` block_data_init · `Context::new`

Lowered `BLOCK DATA SEMDBD` (1394 initialized words) into `Context::new()`.

### 14. `[ANALYZE]` select_unit · `zj`

Inspecting `vendor/nastran95/mis/zj.f`. Selecting `ZJ` next because it has no unresolved callees — clean leaf boundary. It touches no COMMON blocks.

### 15. `[CFG]` strategy_structured

Control flow (0 GO TOs, 0 labels) is cleanly reducible. Lifted directly to structured Rust `if`/`while`/`loop` with zero state-machine boilerplate.

### 16. `[CFG]` lift_do_loop · Fortran L10

Lifted Fortran `DO 200 I = 1, 20, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 17. `[ORACLE]` synthesize_driver · `zj`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/zj.f` and matching Rust parity test.

### 18. `[ORACLE]` golden_captured

Compiled and ran Fortran parity driver `parity/drivers/zj.f` against the pinned gfortran oracle. Captured golden `parity/golden/zj.txt` (sha256: `4e2075a8d10fac4c`).

```text
gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -o /tmp/rusty_oracle_drv parity/drivers/zj.f vendor/nastran95/mis/zj.f && /tmp/rusty_oracle_drv
```

### 19. `[ANALYZE]` select_unit · `findc`

Inspecting `vendor/nastran95/mis/findc.f`. Selecting `FINDC` next because it has no unresolved callees — clean leaf boundary. It touches no COMMON blocks.

### 20. `[CFG]` strategy_state_machine

Control flow (4 GO TOs, 3 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 21. `[CFG]` lift_do_loop · Fortran L9

Lifted Fortran `DO 10 I = 1, N, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 22. `[CFG]` lift_do_loop · Fortran L17

Lifted Fortran `DO 30 K = 1, J, 2` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 23. `[CFG]` lift_do_loop · Fortran L20

Lifted Fortran `DO 20 L = K, J, 2` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 24. `[ORACLE]` synthesize_driver · `findc`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/findc.f` and matching Rust parity test.

### 25. `[ORACLE]` golden_captured

Compiled and ran Fortran parity driver `parity/drivers/findc.f` against the pinned gfortran oracle. Captured golden `parity/golden/findc.txt` (sha256: `75c6215e1630444c`).

```text
gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -o /tmp/rusty_oracle_drv parity/drivers/findc.f vendor/nastran95/mis/findc.f && /tmp/rusty_oracle_drv
```

### 26. `[VERIFY]` parity_exact

Rust parity test `nastran-core` passed with 0 bytes differing against `(suite)` (0 bytes verified).
