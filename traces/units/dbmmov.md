# Rusty Unit Trace: `DBMMOV` (`vendor/nastran95/mds/dbmmov.f`)

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T19:38:07Z`
- **Steps**: 6

## Reasoning Log

### 1. `[ANALYZE]` select_unit · `dbmmov`

Inspecting `vendor/nastran95/mds/dbmmov.f`. `DBMMOV` is a leaf routine with zero external calls, so it can be ported and verified in complete isolation. It accesses COMMON blocks `/ZZZZZZ/`.

### 2. `[MEMORY]` common_binding

Bound `COMMON /ZZZZZZ/` (MEM; 14000000 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 3. `[CFG]` strategy_structured

Control flow (0 GO TOs, 0 labels) is cleanly reducible. Lifted directly to structured Rust `if`/`while`/`loop` with zero state-machine boilerplate.

### 4. `[CFG]` lift_do_loop · Fortran L4

Lifted Fortran `DO 10 I = 1, NO, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 5. `[ORACLE]` synthesize_driver · `dbmmov`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/dbmmov.f` and matching Rust parity test.

### 6. `[ORACLE]` golden_captured

Captured oracle golden `parity/golden/dbmmov.txt` from pinned `vendor/nastran95/mds/dbmmov.f`.
