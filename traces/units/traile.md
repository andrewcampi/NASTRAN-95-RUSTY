# Rusty Unit Trace: `TRAILE` (`vendor/nastran95/mis/traile.f`)

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T20:09:53Z`
- **Steps**: 4

## Reasoning Log

### 1. `[ANALYZE]` select_unit · `traile`

Inspecting `vendor/nastran95/mis/traile.f`. `TRAILE` is a leaf routine with zero external calls, so it can be ported and verified in complete isolation. It touches no COMMON blocks.

### 2. `[CFG]` strategy_state_machine

Control flow (2 GO TOs, 2 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 3. `[ORACLE]` synthesize_driver · `traile`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/traile.f` and matching Rust parity test.

### 4. `[ORACLE]` golden_captured

Captured oracle golden `parity/golden/traile.txt` from pinned `vendor/nastran95/mis/traile.f`.
