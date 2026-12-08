# Rusty Unit Trace: `ALG25` (`vendor/nastran95/mis/alg25.f`)

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T20:17:07Z`
- **Steps**: 15

## Reasoning Log

### 1. `[ANALYZE]` select_unit · `alg25`

Inspecting `vendor/nastran95/mis/alg25.f`. `ALG25` is a leaf routine with zero external calls, so it can be ported and verified in complete isolation. It touches no COMMON blocks.

### 2. `[MEMORY]` hollerith_pack · Fortran L5 · `dash`

Detected Hollerith constant `1H-` for `DASH`. Packed as little-endian A4 `i32` (`0x2020202D`) to match the gfortran oracle.

### 3. `[MEMORY]` hollerith_pack · Fortran L5 · `cross`

Detected Hollerith constant `1H+` for `CROSS`. Packed as little-endian A4 `i32` (`0x2020202B`) to match the gfortran oracle.

### 4. `[MEMORY]` hollerith_pack · Fortran L5 · `blank`

Detected Hollerith constant `1H` for `BLANK`. Packed as little-endian A4 `i32` (`0x20202020`) to match the gfortran oracle.

### 5. `[MEMORY]` hollerith_pack · Fortran L5 · `xi`

Detected Hollerith constant `1HI` for `XI`. Packed as little-endian A4 `i32` (`0x20202049`) to match the gfortran oracle.

### 6. `[CFG]` strategy_state_machine

Control flow (9 GO TOs, 7 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 7. `[CFG]` lift_do_loop · Fortran L9

Lifted Fortran `DO 200 I = 1, IX, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 8. `[CFG]` lift_do_loop · Fortran L37

Lifted Fortran `DO 750 KLINE = 1, 55, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 9. `[CFG]` lift_do_loop · Fortran L39

Lifted Fortran `DO 265 L = 2, 120, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 10. `[CFG]` lift_do_loop · Fortran L50

Lifted Fortran `DO 360 L = 2, 120, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 11. `[CFG]` lift_do_loop · Fortran L54

Lifted Fortran `DO 365 L = 11, 111, 10` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 12. `[CFG]` lift_do_loop · Fortran L57

Lifted Fortran `DO 600 I = 1, IX, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 13. `[CFG]` lift_do_loop · Fortran L75

Lifted Fortran `DO 800 I = 2, 13, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 14. `[ORACLE]` synthesize_driver · `alg25`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/alg25.f` and matching Rust parity test.

### 15. `[ORACLE]` golden_captured

Captured oracle golden `parity/golden/alg25.txt` from pinned `vendor/nastran95/mis/alg25.f`.
