# Rusty Unit Trace: `SUMPHI` (`vendor/nastran95/mis/sumphi.f`)

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T20:09:52Z`
- **Steps**: 6

## Reasoning Log

### 1. `[ANALYZE]` select_unit · `sumphi`

Inspecting `vendor/nastran95/mis/sumphi.f`. `SUMPHI` is a leaf routine with zero external calls, so it can be ported and verified in complete isolation. It touches no COMMON blocks.

### 2. `[CFG]` strategy_state_machine

Control flow (2 GO TOs, 1 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 3. `[CFG]` lift_do_loop · Fortran L11

Lifted Fortran `DO 400 I = 1, IXR, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 4. `[CFG]` lift_do_loop · Fortran L17

Lifted Fortran `DO 300 L = 1, LTOT, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 5. `[ORACLE]` synthesize_driver · `sumphi`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/sumphi.f` and matching Rust parity test.

### 6. `[ORACLE]` golden_captured

Captured oracle golden `parity/golden/sumphi.txt` from pinned `vendor/nastran95/mis/sumphi.f`.
