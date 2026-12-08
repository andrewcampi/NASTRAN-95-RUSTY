# Rusty Unit Trace: `CNSTDD` (`vendor/nastran95/mis/cnstdd.f`)

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T01:17:25Z`
- **Steps**: 6

## Reasoning Log

### 1. `[ANALYZE]` select_unit · `cnstdd`

Inspecting `vendor/nastran95/mis/cnstdd.f`. Selecting `CNSTDD` next because it has no unresolved callees — clean leaf boundary. It accesses COMMON blocks `/CONDAD/`, `/CONDAS/`.

### 2. `[MEMORY]` common_binding

Bound `COMMON /CONDAS/` (PI, TWOPI, RADEG, DEGRA, S4PISQ; 5 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 3. `[MEMORY]` common_binding

Bound `COMMON /CONDAD/` (DPI, D2PI, RADDEG, DEGRAD, D4PISQ; 10 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 4. `[CFG]` strategy_structured

Control flow (0 GO TOs, 0 labels) is cleanly reducible. Lifted directly to structured Rust `if`/`while`/`loop` with zero state-machine boilerplate.

### 5. `[ORACLE]` synthesize_driver · `cnstdd`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/cnstdd.f` and matching Rust parity test.

### 6. `[ORACLE]` golden_captured

Captured oracle golden `parity/golden/cnstdd.txt` from pinned `vendor/nastran95/mis/cnstdd.f`.
