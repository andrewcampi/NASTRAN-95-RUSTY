# Rusty Unit Trace: `INVERD` (`vendor/nastran95/mis/inverd.f`)

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T21:37:19Z`
- **Steps**: 21

## Reasoning Log

### 1. `[ANALYZE]` select_unit · `inverd`

Inspecting `vendor/nastran95/mis/inverd.f`. Selecting `INVERD` next because it has no unresolved callees — clean leaf boundary. It accesses COMMON blocks `/MACHIN/`.

### 2. `[MEMORY]` common_binding

Bound `COMMON /MACHIN/` (MACH; 6 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 3. `[MEMORY]` equivalence_lowered

Lowered 3 local `EQUIVALENCE` group(s) (7 aliased symbols) to zero-`unsafe` `WordBuf` storage.

### 4. `[CFG]` strategy_state_machine

Control flow (13 GO TOs, 10 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 5. `[CFG]` lift_do_loop · Fortran L28

Lifted Fortran `DO 10 J = 1, N, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 6. `[CFG]` lift_do_loop · Fortran L30

Lifted Fortran `DO 130 I = 1, N, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 7. `[CFG]` lift_do_loop · Fortran L35

Lifted Fortran `DO 40 J = 1, N, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 8. `[CFG]` lift_do_loop · Fortran L37

Lifted Fortran `DO 30 K = 1, N, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 9. `[CFG]` lift_arith_if · Fortran L38

Line 38 `IF (INDEX(K,3) - 1) 20,30,190`: 3-way branch to L20/L30/L190

### 10. `[CFG]` lift_do_loop · Fortran L53

Lifted Fortran `DO 50 L = 1, N, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 11. `[CFG]` lift_do_loop · Fortran L58

Lifted Fortran `DO 60 L = 1, M, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 12. `[CFG]` lift_do_loop · Fortran L81

Lifted Fortran `DO 80 L = 1, N, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 13. `[CFG]` lift_do_loop · Fortran L84

Lifted Fortran `DO 90 L = 1, M, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 14. `[CFG]` lift_do_loop · Fortran L89

Lifted Fortran `DO 130 L1 = 1, N, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 15. `[CFG]` lift_do_loop · Fortran L94

Lifted Fortran `DO 110 L = 1, N, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 16. `[CFG]` lift_do_loop · Fortran L97

Lifted Fortran `DO 120 L = 1, M, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 17. `[CFG]` lift_do_loop · Fortran L103

Lifted Fortran `DO 150 I = 1, N, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 18. `[CFG]` lift_do_loop · Fortran L108

Lifted Fortran `DO 140 K = 1, N, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 19. `[CFG]` lift_do_loop · Fortran L114

Lifted Fortran `DO 170 K = 1, N, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 20. `[ORACLE]` synthesize_driver · `inverd`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/inverd.f` and matching Rust parity test.

### 21. `[ORACLE]` golden_captured

Captured oracle golden `parity/golden/inverd.txt` from pinned `vendor/nastran95/mis/inverd.f`.
