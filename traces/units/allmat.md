# Rusty Unit Trace: `ALLMAT` (`vendor/nastran95/mis/allmat.f`)

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T20:04:52Z`
- **Steps**: 43

## Reasoning Log

### 1. `[ANALYZE]` select_unit · `allmat`

Inspecting `vendor/nastran95/mis/allmat.f`. Selecting `ALLMAT` next because it has no unresolved callees — clean leaf boundary. It touches no COMMON blocks.

### 2. `[CFG]` strategy_state_machine

Control flow (35 GO TOs, 30 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 3. `[CFG]` lift_do_loop · Fortran L47

Lifted Fortran `DO 15 R = 1, NM2, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 4. `[CFG]` lift_do_loop · Fortran L52

Lifted Fortran `DO 5 I = RP1, N, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 5. `[CFG]` lift_do_loop · Fortran L61

Lifted Fortran `DO 6 I = R, N, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 6. `[CFG]` lift_do_loop · Fortran L65

Lifted Fortran `DO 7 I = 1, N, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 7. `[CFG]` lift_do_loop · Fortran L69

Lifted Fortran `DO 9 I = RP2, N, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 8. `[CFG]` lift_do_loop · Fortran L72

Lifted Fortran `DO 11 I = 1, RP1, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 9. `[CFG]` lift_do_loop · Fortran L74

Lifted Fortran `DO 10 J = RP2, N, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 10. `[CFG]` lift_do_loop · Fortran L77

Lifted Fortran `DO 13 I = RP2, N, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 11. `[CFG]` lift_do_loop · Fortran L79

Lifted Fortran `DO 12 J = RP2, N, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 12. `[CFG]` lift_do_loop · Fortran L82

Lifted Fortran `DO 14 I = RP2, N, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 13. `[CFG]` lift_do_loop · Fortran L83

Lifted Fortran `DO 14 J = RP2, N, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 14. `[CFG]` lift_do_loop · Fortran L90

Lifted Fortran `DO 16 I = 1, N, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 15. `[CFG]` lift_do_loop · Fortran L92

Lifted Fortran `DO 18 I = 2, N, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 16. `[CFG]` lift_do_loop · Fortran L95

Lifted Fortran `DO 17 J = IM1, N, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 17. `[CFG]` lift_do_loop · Fortran L100

Lifted Fortran `DO 19 I = 1, N, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 18. `[CFG]` lift_do_loop · Fortran L101

Lifted Fortran `DO 19 J = 1, N, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 19. `[CFG]` lift_do_loop · Fortran L143

Lifted Fortran `DO 31 I = 1, N, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 20. `[CFG]` lift_do_loop · Fortran L154

Lifted Fortran `DO 36 R = 1, NM1, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 21. `[CFG]` lift_do_loop · Fortran L162

Lifted Fortran `DO 33 I = INDEX, N, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 22. `[CFG]` lift_do_loop · Fortran L168

Lifted Fortran `DO 34 I = 1, R, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 23. `[CFG]` lift_do_loop · Fortran L173

Lifted Fortran `DO 35 I = RP1, INDEX, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 24. `[CFG]` lift_do_loop · Fortran L192

Lifted Fortran `DO 56 L = 1, NCAL, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 25. `[CFG]` lift_do_loop · Fortran L193

Lifted Fortran `DO 40 I = 1, N, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 26. `[CFG]` lift_do_loop · Fortran L194

Lifted Fortran `DO 39 J = 1, N, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 27. `[CFG]` lift_do_loop · Fortran L197

Lifted Fortran `DO 44 I = 1, NM1, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 28. `[CFG]` lift_do_loop · Fortran L203

Lifted Fortran `DO 41 J = I, N, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 29. `[CFG]` lift_do_loop · Fortran L209

Lifted Fortran `DO 43 J = IP1, N, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 30. `[CFG]` lift_do_loop · Fortran L212

Lifted Fortran `DO 45 I = 1, N, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 31. `[CFG]` lift_do_loop · Fortran L217

Lifted Fortran `DO 48 I = 1, NM1, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 32. `[CFG]` lift_do_loop · Fortran L219

Lifted Fortran `DO 47 J = K, NM1, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 33. `[CFG]` lift_do_loop · Fortran L224

Lifted Fortran `DO 49 I = 1, N, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 34. `[CFG]` lift_do_loop · Fortran L227

Lifted Fortran `DO 50 I = 1, N, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 35. `[CFG]` lift_do_loop · Fortran L230

Lifted Fortran `DO 51 I = 1, NM1, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 36. `[CFG]` lift_do_loop · Fortran L240

Lifted Fortran `DO 54 I = 1, NM2, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 37. `[CFG]` lift_do_loop · Fortran L243

Lifted Fortran `DO 53 J = NI1, N, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 38. `[CFG]` lift_do_loop · Fortran L249

Lifted Fortran `DO 56 I = 1, N, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 39. `[CFG]` lift_do_loop · Fortran L251

Lifted Fortran `DO 61 J = 1, NCAL, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 40. `[CFG]` lift_do_loop · Fortran L253

Lifted Fortran `DO 58 I = 1, N, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 41. `[CFG]` lift_do_loop · Fortran L260

Lifted Fortran `DO 60 I = 1, N, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 42. `[ORACLE]` synthesize_driver · `allmat`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/allmat.f` and matching Rust parity test.

### 43. `[ORACLE]` golden_captured

Captured oracle golden `parity/golden/allmat.txt` from pinned `vendor/nastran95/mis/allmat.f`.
