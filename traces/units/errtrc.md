# Rusty Unit Trace: `ERRTRC` (`vendor/nastran95/mds/errtrc.f`)

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T19:34:23Z`
- **Steps**: 5

## Reasoning Log

### 1. `[ANALYZE]` select_unit · `errtrc`

Inspecting `vendor/nastran95/mds/errtrc.f`. Selecting `ERRTRC` next because it has no unresolved callees — clean leaf boundary. It accesses COMMON blocks `/SYSTEM/`.

### 2. `[MEMORY]` common_binding

Bound `COMMON /SYSTEM/` (ISYSBF, NOUT; 178 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 3. `[CFG]` strategy_structured

Control flow (0 GO TOs, 0 labels) is cleanly reducible. Lifted directly to structured Rust `if`/`while`/`loop` with zero state-machine boilerplate.

### 4. `[ORACLE]` synthesize_driver · `errtrc`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/errtrc.f` and matching Rust parity test.

### 5. `[ORACLE]` golden_captured

Captured oracle golden `parity/golden/errtrc.txt` from pinned `vendor/nastran95/mds/errtrc.f`.
