# Rusty Program Entry Trace: `CHKFIL` (`vendor/nastran95/mds/chkfil.f`)

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T21:34:26Z`
- **Steps**: 2

## Reasoning Log

### 1. `[ANALYZE]` select_unit · `chkfil`

Inspecting `vendor/nastran95/mds/chkfil.f`. `CHKFIL` calls `EXIT`, all of which are already resolved in the port graph. It touches no COMMON blocks.

### 2. `[CFG]` strategy_state_machine

Control flow (1 GO TOs, 1 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.
