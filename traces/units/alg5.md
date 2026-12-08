# Rusty Unit Trace: `ALG5` (`vendor/nastran95/mis/alg5.f`)

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T13:46:32Z`
- **Steps**: 5

## Reasoning Log

### 1. `[ANALYZE]` select_unit · `alg5`

Inspecting `vendor/nastran95/mis/alg5.f`. `ALG5` calls `ALG4`, all of which are already resolved in the port graph. It accesses COMMON blocks `/GAS/`.

### 2. `[MEMORY]` common_binding

Bound `COMMON /GAS/` (G, EJ, R, CP, GAMMA, ROJCP; 6 words). Layout is consistent across the corpus, so it maps directly to typed slice/struct parameters.

### 3. `[CFG]` strategy_structured

Control flow (0 GO TOs, 0 labels) is cleanly reducible. Lifted directly to structured Rust `if`/`while`/`loop` with zero state-machine boilerplate.

### 4. `[ORACLE]` synthesize_driver · `alg5`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/alg5.f` and matching Rust parity test.

### 5. `[ORACLE]` golden_captured

Captured oracle golden `parity/golden/alg5.txt` from pinned `vendor/nastran95/mis/alg5.f`.
