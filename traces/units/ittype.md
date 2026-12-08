# Rusty Unit Trace: `ITTYPE` (`vendor/nastran95/mis/ittype.f`)

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T21:34:28Z`
- **Steps**: 6

## Reasoning Log

### 1. `[ANALYZE]` select_unit · `ittype`

Inspecting `vendor/nastran95/mis/ittype.f`. Selecting `ITTYPE` next because it has no unresolved callees — clean leaf boundary. It accesses COMMON blocks `/ITEMDT/`.

### 2. `[MEMORY]` common_binding

Bound `COMMON /ITEMDT/` (NITEM, ITEM; 176 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 3. `[CFG]` strategy_state_machine

Control flow (1 GO TOs, 1 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 4. `[CFG]` lift_do_loop · Fortran L17

Lifted Fortran `DO 10 I = 1, NITEM, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 5. `[ORACLE]` synthesize_driver · `ittype`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/ittype.f` and matching Rust parity test.

### 6. `[ORACLE]` golden_captured

Captured oracle golden `parity/golden/ittype.txt` from pinned `vendor/nastran95/mis/ittype.f`.
