# Rusty Feature Trace: `wave-009`

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T14:13:20Z`
- **Steps**: 23

## Reasoning Log

### 1. `[GIT]` branch_created

Created feature branch `etch/feature-wave-009` from `main`.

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

### 14. `[ANALYZE]` select_unit · `subi`

Inspecting `vendor/nastran95/mis/subi.f`. Selecting `SUBI` next because it has no unresolved callees — clean leaf boundary. It touches no COMMON blocks.

### 15. `[CFG]` strategy_state_machine

Control flow (19 GO TOs, 13 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 16. `[ORACLE]` synthesize_driver · `subi`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/subi.f` and matching Rust parity test.

### 17. `[ORACLE]` golden_captured

Compiled and ran Fortran parity driver `parity/drivers/subi.f` against the pinned gfortran oracle. Captured golden `parity/golden/subi.txt` (sha256: `09f32e1bca775fbb`).

```text
gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -o /tmp/rusty_oracle_drv parity/drivers/subi.f vendor/nastran95/mis/subi.f && /tmp/rusty_oracle_drv
```

### 18. `[ANALYZE]` select_unit · `snpdf`

Inspecting `vendor/nastran95/mis/snpdf.f`. Selecting `SNPDF` next because it has no unresolved callees — clean leaf boundary. It touches no COMMON blocks.

### 19. `[CFG]` strategy_state_machine

Control flow (9 GO TOs, 8 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 20. `[CFG]` lift_arith_if · Fortran L57

Line 57 `IF (CAB*CBB) 40,50,50`: folded `< 0` -> L40, `>= 0` -> L50

### 21. `[ORACLE]` synthesize_driver · `snpdf`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/snpdf.f` and matching Rust parity test.

### 22. `[ORACLE]` golden_captured

Compiled and ran Fortran parity driver `parity/drivers/snpdf.f` against the pinned gfortran oracle. Captured golden `parity/golden/snpdf.txt` (sha256: `043168afaeeb91bb`).

```text
gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -o /tmp/rusty_oracle_drv parity/drivers/snpdf.f vendor/nastran95/mis/snpdf.f && /tmp/rusty_oracle_drv
```

### 23. `[VERIFY]` parity_exact

Rust parity test `nastran-core` passed with 0 bytes differing against `(suite)` (0 bytes verified).
