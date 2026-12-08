# Rusty Unit Trace: `BINT` (`vendor/nastran95/mis/bint.f`)

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T13:44:30Z`
- **Steps**: 6

## Reasoning Log

### 1. `[ANALYZE]` select_unit · `bint`

Inspecting `vendor/nastran95/mis/bint.f`. `BINT` is a leaf routine with zero external calls, so it can be ported and verified in complete isolation. It touches no COMMON blocks.

### 2. `[CFG]` strategy_state_machine

Control flow (4 GO TOs, 4 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 3. `[CFG]` lift_do_loop · Fortran L11

Lifted Fortran `DO 100 IT = 1, IW1, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 4. `[CFG]` lift_do_loop · Fortran L23

Lifted Fortran `DO 10 K = 2, IT, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 5. `[ORACLE]` synthesize_driver · `bint`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/bint.f` and matching Rust parity test.

### 6. `[ORACLE]` golden_captured

Captured oracle golden `parity/golden/bint.txt` from pinned `vendor/nastran95/mis/bint.f`.
