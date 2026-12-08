# Rusty Unit Trace: `INSERT` (`vendor/nastran95/mis/insert.f`)

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T01:12:07Z`
- **Steps**: 4

## Reasoning Log

### 1. `[ANALYZE]` select_unit · `insert`

Inspecting `vendor/nastran95/mis/insert.f`. `INSERT` is a leaf routine with zero external calls, so it can be ported and verified in complete isolation. It touches no COMMON blocks.

### 2. `[CFG]` strategy_state_machine

Control flow (6 GO TOs, 4 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 3. `[ORACLE]` synthesize_driver · `insert`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/insert.f` and matching Rust parity test.

### 4. `[ORACLE]` golden_captured

Captured oracle golden `parity/golden/insert.txt` from pinned `vendor/nastran95/mis/insert.f`.
