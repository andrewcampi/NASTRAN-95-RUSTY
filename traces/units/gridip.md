# Rusty Unit Trace: `GRIDIP` (`vendor/nastran95/mis/gridip.f`)

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T21:28:49Z`
- **Steps**: 6

## Reasoning Log

### 1. `[ANALYZE]` select_unit · `gridip`

Inspecting `vendor/nastran95/mis/gridip.f`. `GRIDIP` calls `BISLOC`, `MASKN`, all of which are already resolved in the port graph. It accesses COMMON blocks `/CMBFND/`.

### 2. `[MEMORY]` common_binding

Bound `COMMON /CMBFND/` (INAM, IERR; 3 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 3. `[CFG]` strategy_state_machine

Control flow (1 GO TOs, 2 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 4. `[CFG]` lift_do_loop · Fortran L56

Lifted Fortran `DO 20 I = 1, NOAPP, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 5. `[ORACLE]` synthesize_driver · `gridip`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/gridip.f` and matching Rust parity test.

### 6. `[ORACLE]` golden_captured

Captured oracle golden `parity/golden/gridip.txt` from pinned `vendor/nastran95/mis/gridip.f`.
