# Rusty Unit Trace: `AKP2` (`vendor/nastran95/mis/akp2.f`)

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T19:42:46Z`
- **Steps**: 5

## Reasoning Log

### 1. `[ANALYZE]` select_unit · `akp2`

Inspecting `vendor/nastran95/mis/akp2.f`. Selecting `AKP2` next because it has no unresolved callees — clean leaf boundary. It accesses COMMON blocks `/BLK1/`.

### 2. `[MEMORY]` common_binding

Bound `COMMON /BLK1/` (SCRK, SPS, SNS, DSTR, AI, PI, DEL, SIGMA, BETA, RES; 11 words). Layout is consistent across the corpus, so it maps directly to typed slice/struct parameters.

### 3. `[CFG]` strategy_structured

Control flow (0 GO TOs, 0 labels) is cleanly reducible. Lifted directly to structured Rust `if`/`while`/`loop` with zero state-machine boilerplate.

### 4. `[ORACLE]` synthesize_driver · `akp2`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/akp2.f` and matching Rust parity test.

### 5. `[ORACLE]` golden_captured

Captured oracle golden `parity/golden/akp2.txt` from pinned `vendor/nastran95/mis/akp2.f`.
