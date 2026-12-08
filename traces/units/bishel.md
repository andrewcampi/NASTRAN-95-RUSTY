# Rusty Unit Trace: `BISHEL` (`vendor/nastran95/mis/bishel.f`)

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T21:26:09Z`
- **Steps**: 7

## Reasoning Log

### 1. `[ANALYZE]` select_unit · `bishel`

Inspecting `vendor/nastran95/mis/bishel.f`. `BISHEL` calls `BISLOC`, all of which are already resolved in the port graph. It touches no COMMON blocks.

### 2. `[CFG]` strategy_state_machine

Control flow (4 GO TOs, 6 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 3. `[CFG]` lift_arith_if · Fortran L24

Line 24 `IF (LIST(1) - ARRAY(M)) 10,20,60`: 3-way branch to L10/L20/L60

### 4. `[CFG]` lift_do_loop · Fortran L34

Lifted Fortran `DO 40 I = 1, J, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 5. `[CFG]` lift_do_loop · Fortran L46

Lifted Fortran `DO 80 I = 1, NTERM, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 6. `[ORACLE]` synthesize_driver · `bishel`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/bishel.f` and matching Rust parity test.

### 7. `[ORACLE]` golden_captured

Captured oracle golden `parity/golden/bishel.txt` from pinned `vendor/nastran95/mis/bishel.f`.
