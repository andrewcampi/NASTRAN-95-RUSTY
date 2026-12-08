# Rusty Unit Trace: `ALG04` (`vendor/nastran95/mis/alg04.f`)

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T20:17:05Z`
- **Steps**: 19

## Reasoning Log

### 1. `[ANALYZE]` select_unit · `alg04`

Inspecting `vendor/nastran95/mis/alg04.f`. `ALG04` calls `ALG03`, `ALG2`, `ALG29`, `ALG3`, `ALG5`, `ALG9`, all of which are already resolved in the port graph. It touches no COMMON blocks.

### 2. `[CFG]` strategy_state_machine

Control flow (31 GO TOs, 22 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 3. `[CFG]` lift_do_loop · Fortran L9

Lifted Fortran `DO 80 J = 1, NSTRMS, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 4. `[CFG]` lift_do_loop · Fortran L13

Lifted Fortran `DO 90 J = 2, NSTRMS, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 5. `[CFG]` lift_do_loop · Fortran L24

Lifted Fortran `DO 110 J = 1, NSTRMS, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 6. `[CFG]` lift_do_loop · Fortran L29

Lifted Fortran `DO 120 J = 1, ITUB, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 7. `[CFG]` lift_do_loop · Fortran L35

Lifted Fortran `DO 150 J = 1, NSTRMS, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 8. `[CFG]` lift_do_loop · Fortran L66

Lifted Fortran `DO 260 J = 1, NSTRMS, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 9. `[CFG]` lift_do_loop · Fortran L77

Lifted Fortran `DO 270 J = 1, ITUB, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 10. `[CFG]` lift_do_loop · Fortran L81

Lifted Fortran `DO 300 J = 1, NSTRMS, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 11. `[CFG]` lift_do_loop · Fortran L83

Lifted Fortran `DO 310 J = 1, NSTRMS, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 12. `[CFG]` lift_do_loop · Fortran L86

Lifted Fortran `DO 330 J = 1, NSTRMS, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 13. `[CFG]` lift_do_loop · Fortran L119

Lifted Fortran `DO 410 J = 1, NSTRMS, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 14. `[CFG]` lift_do_loop · Fortran L128

Lifted Fortran `DO 420 J = 1, ITUB, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 15. `[CFG]` lift_do_loop · Fortran L138

Lifted Fortran `DO 440 J = 1, NSTRMS, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 16. `[CFG]` lift_do_loop · Fortran L143

Lifted Fortran `DO 500 J = 1, NSTRMS, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 17. `[CFG]` lift_do_loop · Fortran L152

Lifted Fortran `DO 520 J = 1, NSTRMS, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 18. `[ORACLE]` synthesize_driver · `alg04`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/alg04.f` and matching Rust parity test.

### 19. `[ORACLE]` golden_captured

Captured oracle golden `parity/golden/alg04.txt` from pinned `vendor/nastran95/mis/alg04.f`.
