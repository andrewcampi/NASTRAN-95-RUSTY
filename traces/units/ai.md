# Rusty Unit Trace: `AI` (`vendor/nastran95/mis/ai.f`)

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T13:51:37Z`
- **Steps**: 6

## Reasoning Log

### 1. `[ANALYZE]` select_unit · `ai`

Inspecting `vendor/nastran95/mis/ai.f`. `AI` calls `BINT`, `F6211`, `F89`, `FF100`, all of which are already resolved in the port graph. It touches no COMMON blocks.

### 2. `[CFG]` strategy_state_machine

Control flow (12 GO TOs, 10 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 3. `[CFG]` lift_arith_if · Fortran L20

Line 20 `IF (IQ + 1) 100,300,50`: 3-way branch to L100/L300/L50

### 4. `[CFG]` lift_arith_if · Fortran L44

Line 44 `IF (IP + 1) 400,500,301`: 3-way branch to L400/L500/L301

### 5. `[ORACLE]` synthesize_driver · `ai`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/ai.f` and matching Rust parity test.

### 6. `[ORACLE]` golden_captured

Captured oracle golden `parity/golden/ai.txt` from pinned `vendor/nastran95/mis/ai.f`.
