# Rusty Unit Trace: `SADOTB` (`vendor/nastran95/mis/sadotb.f`)

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T14:17:15Z`
- **Steps**: 4

## Reasoning Log

### 1. `[ANALYZE]` select_unit · `sadotb`

Inspecting `vendor/nastran95/mis/sadotb.f`. `SADOTB` is a leaf routine with zero external calls, so it can be ported and verified in complete isolation. It touches no COMMON blocks.

### 2. `[CFG]` strategy_structured

Control flow (0 GO TOs, 0 labels) is cleanly reducible. Lifted directly to structured Rust `if`/`while`/`loop` with zero state-machine boilerplate.

### 3. `[ORACLE]` synthesize_driver · `sadotb`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/sadotb.f` and matching Rust parity test.

### 4. `[ORACLE]` golden_captured

Captured oracle golden `parity/golden/sadotb.txt` from pinned `vendor/nastran95/mis/sadotb.f`.
