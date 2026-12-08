# Rusty Unit Trace: `ALG18` (`vendor/nastran95/mis/alg18.f`)

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T13:46:30Z`
- **Steps**: 6

## Reasoning Log

### 1. `[ANALYZE]` select_unit · `alg18`

Inspecting `vendor/nastran95/mis/alg18.f`. Selecting `ALG18` next because it has no unresolved callees — clean leaf boundary. It touches no COMMON blocks.

### 2. `[CFG]` strategy_state_machine

Control flow (1 GO TOs, 1 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 3. `[CFG]` lift_do_loop · Fortran L18

Lifted Fortran `DO 10 J = I3, I2, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 4. `[CFG]` lift_do_loop · Fortran L26

Lifted Fortran `DO 30 J = I3, I2, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 5. `[ORACLE]` synthesize_driver · `alg18`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/alg18.f` and matching Rust parity test.

### 6. `[ORACLE]` golden_captured

Captured oracle golden `parity/golden/alg18.txt` from pinned `vendor/nastran95/mis/alg18.f`.
