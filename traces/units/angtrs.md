# Rusty Unit Trace: `ANGTRS` (`vendor/nastran95/mis/angtrs.f`)

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T20:27:20Z`
- **Steps**: 6

## Reasoning Log

### 1. `[ANALYZE]` select_unit · `angtrs`

Inspecting `vendor/nastran95/mis/angtrs.f`. `ANGTRS` is a leaf routine with zero external calls, so it can be ported and verified in complete isolation. It touches no COMMON blocks.

### 2. `[CFG]` strategy_state_machine

Control flow (2 GO TOs, 2 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 3. `[CFG]` lift_do_loop · Fortran L14

Lifted Fortran `DO 10 I = 1, 9, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 4. `[CFG]` lift_do_loop · Fortran L33

Lifted Fortran `DO 20 I = 1, 9, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 5. `[ORACLE]` synthesize_driver · `angtrs`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/angtrs.f` and matching Rust parity test.

### 6. `[ORACLE]` golden_captured

Captured oracle golden `parity/golden/angtrs.txt` from pinned `vendor/nastran95/mis/angtrs.f`.
