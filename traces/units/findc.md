# Rusty Unit Trace: `FINDC` (`vendor/nastran95/mis/findc.f`)

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T14:15:14Z`
- **Steps**: 7

## Reasoning Log

### 1. `[ANALYZE]` select_unit · `findc`

Inspecting `vendor/nastran95/mis/findc.f`. `FINDC` is a leaf routine with zero external calls, so it can be ported and verified in complete isolation. It touches no COMMON blocks.

### 2. `[CFG]` strategy_state_machine

Control flow (4 GO TOs, 3 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 3. `[CFG]` lift_do_loop · Fortran L9

Lifted Fortran `DO 10 I = 1, N, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 4. `[CFG]` lift_do_loop · Fortran L17

Lifted Fortran `DO 30 K = 1, J, 2` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 5. `[CFG]` lift_do_loop · Fortran L20

Lifted Fortran `DO 20 L = K, J, 2` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 6. `[ORACLE]` synthesize_driver · `findc`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/findc.f` and matching Rust parity test.

### 7. `[ORACLE]` golden_captured

Captured oracle golden `parity/golden/findc.txt` from pinned `vendor/nastran95/mis/findc.f`.
