# Rusty Unit Trace: `CURVPS` (`vendor/nastran95/mis/curvps.f`)

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T01:17:26Z`
- **Steps**: 4

## Reasoning Log

### 1. `[ANALYZE]` select_unit · `curvps`

Inspecting `vendor/nastran95/mis/curvps.f`. Selecting `CURVPS` next because it has no unresolved callees — clean leaf boundary. It touches no COMMON blocks.

### 2. `[CFG]` strategy_state_machine

Control flow (1 GO TOs, 1 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 3. `[ORACLE]` synthesize_driver · `curvps`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/curvps.f` and matching Rust parity test.

### 4. `[ORACLE]` golden_captured

Captured oracle golden `parity/golden/curvps.txt` from pinned `vendor/nastran95/mis/curvps.f`.
