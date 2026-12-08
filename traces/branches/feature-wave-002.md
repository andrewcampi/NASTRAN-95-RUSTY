# Rusty Feature Trace: `wave-002`

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T13:30:51Z`
- **Steps**: 14

## Reasoning Log

### 1. `[GIT]` branch_created

Created feature branch `etch/feature-wave-002` from `main`.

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

### 10. `[ANALYZE]` select_unit · `alg17`

Inspecting `vendor/nastran95/mis/alg17.f`. Selecting `ALG17` next because it has no unresolved callees — clean leaf boundary. It touches no COMMON blocks.

### 11. `[CFG]` strategy_state_machine

Control flow (9 GO TOs, 8 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 12. `[ORACLE]` synthesize_driver · `alg17`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/alg17.f` and matching Rust parity test.

### 13. `[ORACLE]` golden_captured

Compiled and ran Fortran parity driver `parity/drivers/alg17.f` against the pinned gfortran oracle. Captured golden `parity/golden/alg17.txt` (sha256: `c06bd25cd517a133`).

```text
gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -o /tmp/rusty_oracle_drv parity/drivers/alg17.f vendor/nastran95/mis/alg17.f && /tmp/rusty_oracle_drv
```

### 14. `[VERIFY]` parity_exact

Rust parity test `nastran-core` passed with 0 bytes differing against `(suite)` (0 bytes verified).
