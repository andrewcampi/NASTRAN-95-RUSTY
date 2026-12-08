# Rusty Unit Trace: `ALG16` (`vendor/nastran95/mis/alg16.f`)

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T20:02:29Z`
- **Steps**: 16

## Reasoning Log

### 1. `[ANALYZE]` select_unit · `alg16`

Inspecting `vendor/nastran95/mis/alg16.f`. `ALG16` is a leaf routine with zero external calls, so it can be ported and verified in complete isolation. It touches no COMMON blocks.

### 2. `[MEMORY]` hollerith_pack · Fortran L7 · `symbol`

Detected Hollerith constant `1H*` for `SYMBOL`. Packed as little-endian A4 `i32` (`0x2020202A`) to match the gfortran oracle.

### 3. `[MEMORY]` hollerith_pack · Fortran L7 · `dash`

Detected Hollerith constant `1H-` for `DASH`. Packed as little-endian A4 `i32` (`0x2020202D`) to match the gfortran oracle.

### 4. `[MEMORY]` hollerith_pack · Fortran L7 · `cross`

Detected Hollerith constant `1H+` for `CROSS`. Packed as little-endian A4 `i32` (`0x2020202B`) to match the gfortran oracle.

### 5. `[MEMORY]` hollerith_pack · Fortran L7 · `blank`

Detected Hollerith constant `1H` for `BLANK`. Packed as little-endian A4 `i32` (`0x20202020`) to match the gfortran oracle.

### 6. `[MEMORY]` hollerith_pack · Fortran L7 · `xi`

Detected Hollerith constant `1HI` for `XI`. Packed as little-endian A4 `i32` (`0x20202049`) to match the gfortran oracle.

### 7. `[CFG]` strategy_state_machine

Control flow (10 GO TOs, 8 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 8. `[CFG]` lift_do_loop · Fortran L13

Lifted Fortran `DO 10 I = 1, IX, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 9. `[CFG]` lift_do_loop · Fortran L52

Lifted Fortran `DO 140 KLINE = 1, 55, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 10. `[CFG]` lift_do_loop · Fortran L54

Lifted Fortran `DO 30 L = 2, 120, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 11. `[CFG]` lift_do_loop · Fortran L64

Lifted Fortran `DO 60 L = 2, 120, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 12. `[CFG]` lift_do_loop · Fortran L68

Lifted Fortran `DO 70 L = 11, 111, 10` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 13. `[CFG]` lift_do_loop · Fortran L71

Lifted Fortran `DO 100 I = 1, IX, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 14. `[CFG]` lift_do_loop · Fortran L91

Lifted Fortran `DO 150 I = 2, 13, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 15. `[ORACLE]` synthesize_driver · `alg16`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/alg16.f` and matching Rust parity test.

### 16. `[ORACLE]` golden_captured

Captured oracle golden `parity/golden/alg16.txt` from pinned `vendor/nastran95/mis/alg16.f`.
