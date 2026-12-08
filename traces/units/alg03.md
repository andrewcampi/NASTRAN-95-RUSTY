# Rusty Unit Trace: `ALG03` (`vendor/nastran95/mis/alg03.f`)

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T13:32:46Z`
- **Steps**: 6

## Reasoning Log

### 1. `[ANALYZE]` select_unit · `alg03`

Inspecting `vendor/nastran95/mis/alg03.f`. Selecting `ALG03` next because it has no unresolved callees — clean leaf boundary. It accesses COMMON blocks `/UD3PRT/`, `/UPAGE/`.

### 2. `[MEMORY]` common_binding

Bound `COMMON /UPAGE/` (LIMIT, LQ; 2 words). Layout is consistent across the corpus, so it maps directly to typed slice/struct parameters.

### 3. `[MEMORY]` common_binding

Bound `COMMON /UD3PRT/` (IPRTC; 3 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 4. `[CFG]` strategy_structured

Control flow (0 GO TOs, 0 labels) is cleanly reducible. Lifted directly to structured Rust `if`/`while`/`loop` with zero state-machine boilerplate.

### 5. `[ORACLE]` synthesize_driver · `alg03`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/alg03.f` and matching Rust parity test.

### 6. `[ORACLE]` golden_captured

Captured oracle golden `parity/golden/alg03.txt` from pinned `vendor/nastran95/mis/alg03.f`.
