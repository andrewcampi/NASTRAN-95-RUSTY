# Rusty Unit Trace: `FZY2` (`vendor/nastran95/mis/fzy2.f`)

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T20:07:23Z`
- **Steps**: 4

## Reasoning Log

### 1. `[ANALYZE]` select_unit · `fzy2`

Inspecting `vendor/nastran95/mis/fzy2.f`. `FZY2` is a leaf routine with zero external calls, so it can be ported and verified in complete isolation. It touches no COMMON blocks.

### 2. `[CFG]` strategy_state_machine

Control flow (29 GO TOs, 26 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 3. `[ORACLE]` synthesize_driver · `fzy2`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/fzy2.f` and matching Rust parity test.

### 4. `[ORACLE]` golden_captured

Captured oracle golden `parity/golden/fzy2.txt` from pinned `vendor/nastran95/mis/fzy2.f`.
