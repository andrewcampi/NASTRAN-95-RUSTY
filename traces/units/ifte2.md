# Rusty Unit Trace: `IFTE2` (`vendor/nastran95/mis/ifte2.f`)

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T21:26:07Z`
- **Steps**: 5

## Reasoning Log

### 1. `[ANALYZE]` select_unit · `ifte2`

Inspecting `vendor/nastran95/mis/ifte2.f`. Selecting `IFTE2` next because it has no unresolved callees — clean leaf boundary. It touches no COMMON blocks.

### 2. `[CFG]` strategy_state_machine

Control flow (4 GO TOs, 4 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 3. `[CFG]` lift_do_loop · Fortran L21

Lifted Fortran `DO 110 I = 1, 50, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 4. `[ORACLE]` synthesize_driver · `ifte2`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/ifte2.f` and matching Rust parity test.

### 5. `[ORACLE]` golden_captured

Captured oracle golden `parity/golden/ifte2.txt` from pinned `vendor/nastran95/mis/ifte2.f`.
