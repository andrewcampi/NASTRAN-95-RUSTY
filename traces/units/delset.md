# Rusty Unit Trace: `DELSET` (`vendor/nastran95/mis/delset.f`)

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T01:12:08Z`
- **Steps**: 7

## Reasoning Log

### 1. `[ANALYZE]` select_unit · `delset`

Inspecting `vendor/nastran95/mis/delset.f`. `DELSET` is a leaf routine with zero external calls, so it can be ported and verified in complete isolation. It accesses COMMON blocks `/GPTA1/`, `/SYSTEM/`.

### 2. `[MEMORY]` common_binding

Bound `COMMON /SYSTEM/` (NSKIP, IDUM; 178 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 3. `[MEMORY]` common_binding

Bound `COMMON /GPTA1/` (NELEM, LAST, INCR, NE; 2153 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 4. `[CFG]` strategy_structured

Control flow (0 GO TOs, 0 labels) is cleanly reducible. Lifted directly to structured Rust `if`/`while`/`loop` with zero state-machine boilerplate.

### 5. `[CFG]` lift_do_loop · Fortran L17

Lifted Fortran `DO 100 I = 1, 9, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 6. `[ORACLE]` synthesize_driver · `delset`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/delset.f` and matching Rust parity test.

### 7. `[ORACLE]` golden_captured

Captured oracle golden `parity/golden/delset.txt` from pinned `vendor/nastran95/mis/delset.f`.
