# Rusty Unit Trace: `DSMSG1` (`vendor/nastran95/mds/dsmsg1.f`)

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T19:40:26Z`
- **Steps**: 9

## Reasoning Log

### 1. `[ANALYZE]` select_unit · `dsmsg1`

Inspecting `vendor/nastran95/mds/dsmsg1.f`. Selecting `DSMSG1` next because it has no unresolved callees — clean leaf boundary. It accesses COMMON blocks `/PACKX/`, `/SYSTEM/`, `/UNPAKX/`, `/ZBLPKX/`, `/ZNTPKX/`.

### 2. `[MEMORY]` common_binding

Bound `COMMON /ZBLPKX/` (A1, IROW1; 5 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 3. `[MEMORY]` common_binding

Bound `COMMON /ZNTPKX/` (A2, IROW2, IEOL2, IEOR2; 7 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 4. `[MEMORY]` common_binding

Bound `COMMON /PACKX/` (ITIN3, ITOUT3, IROW3, NROW3, INCR3; 5 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 5. `[MEMORY]` common_binding

Bound `COMMON /UNPAKX/` (ITOUT4, IROW4, NROW4, INCR4; 4 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 6. `[MEMORY]` common_binding

Bound `COMMON /SYSTEM/` (NONE, IWR; 178 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 7. `[CFG]` strategy_structured

Control flow (0 GO TOs, 0 labels) is cleanly reducible. Lifted directly to structured Rust `if`/`while`/`loop` with zero state-machine boilerplate.

### 8. `[ORACLE]` synthesize_driver · `dsmsg1`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/dsmsg1.f` and matching Rust parity test.

### 9. `[ORACLE]` golden_captured

Captured oracle golden `parity/golden/dsmsg1.txt` from pinned `vendor/nastran95/mds/dsmsg1.f`.
