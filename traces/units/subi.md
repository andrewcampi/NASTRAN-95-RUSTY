# Rusty Unit Trace: `SUBI` (`vendor/nastran95/mis/subi.f`)

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T14:13:20Z`
- **Steps**: 4

## Reasoning Log

### 1. `[ANALYZE]` select_unit · `subi`

Inspecting `vendor/nastran95/mis/subi.f`. `SUBI` is a leaf routine with zero external calls, so it can be ported and verified in complete isolation. It touches no COMMON blocks.

### 2. `[CFG]` strategy_state_machine

Control flow (19 GO TOs, 13 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 3. `[ORACLE]` synthesize_driver · `subi`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/subi.f` and matching Rust parity test.

### 4. `[ORACLE]` golden_captured

Captured oracle golden `parity/golden/subi.txt` from pinned `vendor/nastran95/mis/subi.f`.
