# Rusty Feature Trace: `wave-011`

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T14:17:14Z`
- **Steps**: 28

## Reasoning Log

### 1. `[GIT]` branch_created

Created feature branch `etch/feature-wave-011` from `main`.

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

### 14. `[ANALYZE]` select_unit · `smccrd`

Inspecting `vendor/nastran95/mis/smccrd.f`. Selecting `SMCCRD` next because it has no unresolved callees — clean leaf boundary. It touches no COMMON blocks.

### 15. `[CFG]` strategy_structured

Control flow (0 GO TOs, 0 labels) is cleanly reducible. Lifted directly to structured Rust `if`/`while`/`loop` with zero state-machine boilerplate.

### 16. `[CFG]` lift_do_loop · Fortran L3

Lifted Fortran `DO 10 I = 1, ILIM, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 17. `[ORACLE]` synthesize_driver · `smccrd`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/smccrd.f` and matching Rust parity test.

### 18. `[ORACLE]` golden_captured

Compiled and ran Fortran parity driver `parity/drivers/smccrd.f` against the pinned gfortran oracle. Captured golden `parity/golden/smccrd.txt` (sha256: `c3a0df6f57a17883`).

```text
gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -o /tmp/rusty_oracle_drv parity/drivers/smccrd.f vendor/nastran95/mis/smccrd.f && /tmp/rusty_oracle_drv
```

### 19. `[ANALYZE]` select_unit · `smccrs`

Inspecting `vendor/nastran95/mis/smccrs.f`. `SMCCRS` is a leaf routine with zero external calls, so it can be ported and verified in complete isolation. It touches no COMMON blocks.

### 20. `[CFG]` strategy_structured

Control flow (0 GO TOs, 0 labels) is cleanly reducible. Lifted directly to structured Rust `if`/`while`/`loop` with zero state-machine boilerplate.

### 21. `[CFG]` lift_do_loop · Fortran L3

Lifted Fortran `DO 10 I = 1, ILIM, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 22. `[ORACLE]` synthesize_driver · `smccrs`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/smccrs.f` and matching Rust parity test.

### 23. `[ORACLE]` golden_captured

Compiled and ran Fortran parity driver `parity/drivers/smccrs.f` against the pinned gfortran oracle. Captured golden `parity/golden/smccrs.txt` (sha256: `24cb61f19038bb02`).

```text
gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -o /tmp/rusty_oracle_drv parity/drivers/smccrs.f vendor/nastran95/mis/smccrs.f && /tmp/rusty_oracle_drv
```

### 24. `[ANALYZE]` select_unit · `sadotb`

Inspecting `vendor/nastran95/mis/sadotb.f`. Selecting `SADOTB` next because it has no unresolved callees — clean leaf boundary. It touches no COMMON blocks.

### 25. `[CFG]` strategy_structured

Control flow (0 GO TOs, 0 labels) is cleanly reducible. Lifted directly to structured Rust `if`/`while`/`loop` with zero state-machine boilerplate.

### 26. `[ORACLE]` synthesize_driver · `sadotb`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/sadotb.f` and matching Rust parity test.

### 27. `[ORACLE]` golden_captured

Compiled and ran Fortran parity driver `parity/drivers/sadotb.f` against the pinned gfortran oracle. Captured golden `parity/golden/sadotb.txt` (sha256: `7d894f22974f0a93`).

```text
gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -o /tmp/rusty_oracle_drv parity/drivers/sadotb.f vendor/nastran95/mis/sadotb.f && /tmp/rusty_oracle_drv
```

### 28. `[VERIFY]` parity_exact

Rust parity test `nastran-core` passed with 0 bytes differing against `(suite)` (0 bytes verified).
