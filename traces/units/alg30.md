# Rusty Unit Trace: `ALG30` (`vendor/nastran95/mis/alg30.f`)

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T13:46:33Z`
- **Steps**: 11

## Reasoning Log

### 1. `[ANALYZE]` select_unit · `alg30`

Inspecting `vendor/nastran95/mis/alg30.f`. Selecting `ALG30` next because it has no unresolved callees — clean leaf boundary. It touches no COMMON blocks.

### 2. `[CFG]` strategy_state_machine

Control flow (8 GO TOs, 7 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 3. `[CFG]` lift_do_loop · Fortran L6

Lifted Fortran `DO 100 J = 1, N, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 4. `[CFG]` lift_do_loop · Fortran L9

Lifted Fortran `DO 120 J = 1, N, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 5. `[CFG]` lift_do_loop · Fortran L11

Lifted Fortran `DO 115 L = 1, N, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 6. `[CFG]` lift_do_loop · Fortran L23

Lifted Fortran `DO 140 L = 1, N, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 7. `[CFG]` lift_do_loop · Fortran L34

Lifted Fortran `DO 160 L = 1, N, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 8. `[CFG]` lift_do_loop · Fortran L39

Lifted Fortran `DO 180 L1 = 1, N, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 9. `[CFG]` lift_do_loop · Fortran L43

Lifted Fortran `DO 170 L = 1, N, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 10. `[ORACLE]` synthesize_driver · `alg30`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/alg30.f` and matching Rust parity test.

### 11. `[ORACLE]` golden_captured

Captured oracle golden `parity/golden/alg30.txt` from pinned `vendor/nastran95/mis/alg30.f`.
