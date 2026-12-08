# Rusty Unit Trace: `ALG06` (`vendor/nastran95/mis/alg06.f`)

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T20:02:30Z`
- **Steps**: 27

## Reasoning Log

### 1. `[ANALYZE]` select_unit · `alg06`

Inspecting `vendor/nastran95/mis/alg06.f`. `ALG06` calls `ALG01`, `ALG30`, `ALG4`, `ALG5`, all of which are already resolved in the port graph. It touches no COMMON blocks.

### 2. `[MEMORY]` equivalence_lowered

Lowered 1 local `EQUIVALENCE` group(s) (2 aliased symbols) to zero-`unsafe` `WordBuf` storage.

### 3. `[CFG]` strategy_state_machine

Control flow (13 GO TOs, 10 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 4. `[CFG]` lift_do_loop · Fortran L12

Lifted Fortran `DO 50 J = 1, NSTRMS, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 5. `[CFG]` lift_do_loop · Fortran L19

Lifted Fortran `DO 60 J = 1, NSTRMS, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 6. `[CFG]` lift_do_loop · Fortran L23

Lifted Fortran `DO 70 J = 2, 150, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 7. `[CFG]` lift_do_loop · Fortran L26

Lifted Fortran `DO 80 J = 1, NSTRMS, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 8. `[CFG]` lift_do_loop · Fortran L30

Lifted Fortran `DO 90 J = 1, NSTRMS, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 9. `[CFG]` lift_do_loop · Fortran L38

Lifted Fortran `DO 100 J = 1, NSTRMS, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 10. `[CFG]` lift_do_loop · Fortran L42

Lifted Fortran `DO 110 J = 2, NTUB, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 11. `[CFG]` lift_do_loop · Fortran L44

Lifted Fortran `DO 270 J = 1, NSTRMS, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 12. `[CFG]` lift_arith_if · Fortran L46

Line 46 `IF (DR) 130,120,200`: 3-way branch to L130/L120/L200

### 13. `[CFG]` lift_do_loop · Fortran L51

Lifted Fortran `DO 140 JJ = 2, J, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 14. `[CFG]` lift_do_loop · Fortran L57

Lifted Fortran `DO 170 JJ = JJJ, J, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 15. `[CFG]` lift_do_loop · Fortran L62

Lifted Fortran `DO 190 JJ = 1, J, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 16. `[CFG]` lift_do_loop · Fortran L67

Lifted Fortran `DO 210 JJ = J, NSTRMS, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 17. `[CFG]` lift_do_loop · Fortran L72

Lifted Fortran `DO 240 JJJ = J, JJ, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 18. `[CFG]` lift_do_loop · Fortran L77

Lifted Fortran `DO 260 JJ = J, NSTRMS, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 19. `[CFG]` lift_do_loop · Fortran L82

Lifted Fortran `DO 280 LL = 1, 150, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 20. `[CFG]` lift_do_loop · Fortran L84

Lifted Fortran `DO 290 L = 2, 9, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 21. `[CFG]` lift_do_loop · Fortran L86

Lifted Fortran `DO 290 LL = 1, 150, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 22. `[CFG]` lift_do_loop · Fortran L88

Lifted Fortran `DO 330 L = 1, 9, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 23. `[CFG]` lift_do_loop · Fortran L89

Lifted Fortran `DO 320 J = L, 9, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 24. `[CFG]` lift_do_loop · Fortran L92

Lifted Fortran `DO 300 LL = 1, 150, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 25. `[CFG]` lift_do_loop · Fortran L99

Lifted Fortran `DO 340 J = 1, NSTRMS, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 26. `[ORACLE]` synthesize_driver · `alg06`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/alg06.f` and matching Rust parity test.

### 27. `[ORACLE]` golden_captured

Captured oracle golden `parity/golden/alg06.txt` from pinned `vendor/nastran95/mis/alg06.f`.
