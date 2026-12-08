# Rusty Unit Trace: `DIPOLE` (`vendor/nastran95/mis/dipole.f`)

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T01:17:27Z`
- **Steps**: 4

## Reasoning Log

### 1. `[ANALYZE]` select_unit · `dipole`

Inspecting `vendor/nastran95/mis/dipole.f`. Selecting `DIPOLE` next because it has no unresolved callees — clean leaf boundary. It touches no COMMON blocks.

### 2. `[CFG]` strategy_state_machine

Control flow (4 GO TOs, 3 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 3. `[ORACLE]` synthesize_driver · `dipole`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/dipole.f` and matching Rust parity test.

### 4. `[ORACLE]` golden_captured

Captured oracle golden `parity/golden/dipole.txt` from pinned `vendor/nastran95/mis/dipole.f`.
