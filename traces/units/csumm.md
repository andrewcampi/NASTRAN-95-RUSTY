# Rusty Unit Trace: `CSUMM` (`vendor/nastran95/mis/csumm.f`)

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T21:31:39Z`
- **Steps**: 5

## Reasoning Log

### 1. `[ANALYZE]` select_unit · `csumm`

Inspecting `vendor/nastran95/mis/csumm.f`. Selecting `CSUMM` next because it has no unresolved callees — clean leaf boundary. It touches no COMMON blocks.

### 2. `[CFG]` strategy_state_machine

Control flow (18 GO TOs, 15 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 3. `[CFG]` lift_arith_if · Fortran L13

Line 13 `IF (ID1-ID2) 30,50,20`: 3-way branch to L30/L50/L20

### 4. `[ORACLE]` synthesize_driver · `csumm`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/csumm.f` and matching Rust parity test.

### 5. `[ORACLE]` golden_captured

Captured oracle golden `parity/golden/csumm.txt` from pinned `vendor/nastran95/mis/csumm.f`.
