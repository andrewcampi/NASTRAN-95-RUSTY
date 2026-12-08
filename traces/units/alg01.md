# Rusty Unit Trace: `ALG01` (`vendor/nastran95/mis/alg01.f`)

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T13:46:31Z`
- **Steps**: 10

## Reasoning Log

### 1. `[ANALYZE]` select_unit · `alg01`

Inspecting `vendor/nastran95/mis/alg01.f`. Selecting `ALG01` next because it has no unresolved callees — clean leaf boundary. It touches no COMMON blocks.

### 2. `[CFG]` strategy_state_machine

Control flow (13 GO TOs, 13 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 3. `[CFG]` lift_do_loop · Fortran L13

Lifted Fortran `DO 110 I = 2, N, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 4. `[CFG]` lift_do_loop · Fortran L24

Lifted Fortran `DO 120 II = 2, NDATA, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 5. `[CFG]` lift_do_loop · Fortran L32

Lifted Fortran `DO 200 I = 1, NXY, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 6. `[CFG]` lift_do_loop · Fortran L59

Lifted Fortran `DO 220 I = 1, NXY, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 7. `[CFG]` lift_do_loop · Fortran L64

Lifted Fortran `DO 250 I = 1, NXY, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 8. `[CFG]` lift_do_loop · Fortran L72

Lifted Fortran `DO 260 I = 1, NXY, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 9. `[ORACLE]` synthesize_driver · `alg01`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/alg01.f` and matching Rust parity test.

### 10. `[ORACLE]` golden_captured

Captured oracle golden `parity/golden/alg01.txt` from pinned `vendor/nastran95/mis/alg01.f`.
