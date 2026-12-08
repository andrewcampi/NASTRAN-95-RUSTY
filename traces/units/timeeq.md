# Rusty Unit Trace: `TIMEEQ` (`vendor/nastran95/mis/timeeq.f`)

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T20:24:12Z`
- **Steps**: 6

## Reasoning Log

### 1. `[ANALYZE]` select_unit · `timeeq`

Inspecting `vendor/nastran95/mis/timeeq.f`. Selecting `TIMEEQ` next because it has no unresolved callees — clean leaf boundary. It accesses COMMON blocks `/NTIME/`, `/SYSTEM/`.

### 2. `[MEMORY]` common_binding

Bound `COMMON /NTIME/` (LNTIME, TCONS; 24 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 3. `[MEMORY]` common_binding

Bound `COMMON /SYSTEM/` (KSYSTM; 178 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 4. `[CFG]` strategy_state_machine

Control flow (8 GO TOs, 10 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 5. `[ORACLE]` synthesize_driver · `timeeq`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/timeeq.f` and matching Rust parity test.

### 6. `[ORACLE]` golden_captured

Captured oracle golden `parity/golden/timeeq.txt` from pinned `vendor/nastran95/mis/timeeq.f`.
