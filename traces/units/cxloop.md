# Rusty Unit Trace: `CXLOOP` (`vendor/nastran95/mis/cxloop.f`)

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T20:24:12Z`
- **Steps**: 6

## Reasoning Log

### 1. `[ANALYZE]` select_unit · `cxloop`

Inspecting `vendor/nastran95/mis/cxloop.f`. Selecting `CXLOOP` next because it has no unresolved callees — clean leaf boundary. It touches no COMMON blocks.

### 2. `[CFG]` strategy_state_machine

Control flow (0 GO TOs, 1 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 3. `[CFG]` lift_do_loop · Fortran L5

Lifted Fortran `DO 10 I = 1, NN, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 4. `[CFG]` lift_do_loop · Fortran L10

Lifted Fortran `DO 20 I = 1, MM, 2` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 5. `[ORACLE]` synthesize_driver · `cxloop`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/cxloop.f` and matching Rust parity test.

### 6. `[ORACLE]` golden_captured

Captured oracle golden `parity/golden/cxloop.txt` from pinned `vendor/nastran95/mis/cxloop.f`.
