# Rusty Unit Trace: `IDF2` (`vendor/nastran95/mis/idf2.f`)

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T20:07:25Z`
- **Steps**: 4

## Reasoning Log

### 1. `[ANALYZE]` select_unit · `idf2`

Inspecting `vendor/nastran95/mis/idf2.f`. Selecting `IDF2` next because it has no unresolved callees — clean leaf boundary. It touches no COMMON blocks.

### 2. `[CFG]` strategy_state_machine

Control flow (11 GO TOs, 8 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 3. `[ORACLE]` synthesize_driver · `idf2`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/idf2.f` and matching Rust parity test.

### 4. `[ORACLE]` golden_captured

Captured oracle golden `parity/golden/idf2.txt` from pinned `vendor/nastran95/mis/idf2.f`.
