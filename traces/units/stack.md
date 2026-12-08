# Rusty Unit Trace: `STACK` (`vendor/nastran95/mis/stack.f`)

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T20:32:16Z`
- **Steps**: 12

## Reasoning Log

### 1. `[ANALYZE]` select_unit · `stack`

Inspecting `vendor/nastran95/mis/stack.f`. `STACK` is a leaf routine with zero external calls, so it can be ported and verified in complete isolation. It accesses COMMON blocks `/BANDD/`, `/BANDS/`.

### 2. `[MEMORY]` common_binding

Bound `COMMON /BANDS/` (NN; 11 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 3. `[MEMORY]` common_binding

Bound `COMMON /BANDD/` (DUM, KT; 9 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 4. `[CFG]` strategy_state_machine

Control flow (6 GO TOs, 5 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 5. `[CFG]` lift_do_loop · Fortran L17

Lifted Fortran `DO 10 I = 1, NN, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 6. `[CFG]` lift_do_loop · Fortran L28

Lifted Fortran `DO 30 I = 1, KT1, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 7. `[CFG]` lift_do_loop · Fortran L31

Lifted Fortran `DO 20 J = 1, K, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 8. `[CFG]` lift_do_loop · Fortran L45

Lifted Fortran `DO 70 L = 1, KT, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 9. `[CFG]` lift_do_loop · Fortran L49

Lifted Fortran `DO 50 J = I, NN1, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 10. `[CFG]` lift_do_loop · Fortran L56

Lifted Fortran `DO 90 I = 1, NN, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 11. `[ORACLE]` synthesize_driver · `stack`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/stack.f` and matching Rust parity test.

### 12. `[ORACLE]` golden_captured

Captured oracle golden `parity/golden/stack.txt` from pinned `vendor/nastran95/mis/stack.f`.
