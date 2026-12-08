# Rusty Unit Trace: `APDOE` (`vendor/nastran95/mis/apdoe.f`)

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T14:17:39Z`
- **Steps**: 6

## Reasoning Log

### 1. `[ANALYZE]` select_unit · `apdoe`

Inspecting `vendor/nastran95/mis/apdoe.f`. Selecting `APDOE` next because it has no unresolved callees — clean leaf boundary. It touches no COMMON blocks.

### 2. `[CFG]` strategy_state_machine

Control flow (6 GO TOs, 4 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 3. `[CFG]` lift_do_loop · Fortran L15

Lifted Fortran `DO 10 I = START, END, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 4. `[CFG]` lift_do_loop · Fortran L29

Lifted Fortran `DO 40 I = J, END, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 5. `[ORACLE]` synthesize_driver · `apdoe`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/apdoe.f` and matching Rust parity test.

### 6. `[ORACLE]` golden_captured

Captured oracle golden `parity/golden/apdoe.txt` from pinned `vendor/nastran95/mis/apdoe.f`.
