# Rusty Unit Trace: `ARRM` (`vendor/nastran95/mis/arrm.f`)

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T14:17:40Z`
- **Steps**: 9

## Reasoning Log

### 1. `[ANALYZE]` select_unit · `arrm`

Inspecting `vendor/nastran95/mis/arrm.f`. Selecting `ARRM` next because it has no unresolved callees — clean leaf boundary. It touches no COMMON blocks.

### 2. `[CFG]` strategy_state_machine

Control flow (14 GO TOs, 14 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 3. `[CFG]` lift_do_loop · Fortran L7

Lifted Fortran `DO 30 I = 1, 3, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 4. `[CFG]` lift_arith_if · Fortran L20

Line 20 `IF (ND(2) - ND(3)) 50,40,80`: 3-way branch to L50/L40/L80

### 5. `[CFG]` lift_arith_if · Fortran L22

Line 22 `IF (ND(1) - ND(3)) 70,60,110`: 3-way branch to L70/L60/L110

### 6. `[CFG]` lift_arith_if · Fortran L34

Line 34 `IF (ND(1) - ND(2)) 100,90,110`: 3-way branch to L100/L90/L110

### 7. `[CFG]` lift_arith_if · Fortran L45

Line 45 `IF (ND(2) - ND(3)) 130,120,140`: 3-way branch to L130/L120/L140

### 8. `[ORACLE]` synthesize_driver · `arrm`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/arrm.f` and matching Rust parity test.

### 9. `[ORACLE]` golden_captured

Captured oracle golden `parity/golden/arrm.txt` from pinned `vendor/nastran95/mis/arrm.f`.
