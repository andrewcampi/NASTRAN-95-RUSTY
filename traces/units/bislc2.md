# Rusty Unit Trace: `BISLC2` (`vendor/nastran95/mis/bislc2.f`)

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T14:23:25Z`
- **Steps**: 7

## Reasoning Log

### 1. `[ANALYZE]` select_unit · `bislc2`

Inspecting `vendor/nastran95/mis/bislc2.f`. `BISLC2` is a leaf routine with zero external calls, so it can be ported and verified in complete isolation. It touches no COMMON blocks.

### 2. `[CFG]` strategy_state_machine

Control flow (7 GO TOs, 11 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 3. `[CFG]` lift_arith_if · Fortran L19

Line 19 `IF (ID(1) - AA(1,K)) 30,25,40`: 3-way branch to L30/L25/L40

### 4. `[CFG]` lift_arith_if · Fortran L20

Line 20 `IF (ID(2) - AA(2,K)) 30,90,40`: 3-way branch to L30/L90/L40

### 5. `[CFG]` lift_arith_if · Fortran L24

Line 24 `IF (KHI-KLO -1) 100,60,10`: 3-way branch to L100/L60/L10

### 6. `[ORACLE]` synthesize_driver · `bislc2`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/bislc2.f` and matching Rust parity test.

### 7. `[ORACLE]` golden_captured

Captured oracle golden `parity/golden/bislc2.txt` from pinned `vendor/nastran95/mis/bislc2.f`.
