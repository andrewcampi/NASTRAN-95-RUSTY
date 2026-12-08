# Rusty Unit Trace: `REDU` (`vendor/nastran95/mis/redu.f`)

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T20:27:21Z`
- **Steps**: 15

## Reasoning Log

### 1. `[ANALYZE]` select_unit · `redu`

Inspecting `vendor/nastran95/mis/redu.f`. `REDU` is a leaf routine with zero external calls, so it can be ported and verified in complete isolation. It accesses COMMON blocks `/SYSTEM/`, `/XMSSG/`.

### 2. `[MEMORY]` hollerith_pack · Fortran L9 · `name`

Detected Hollerith constant `4HNAME` for `NAME`. Packed as little-endian A4 `i32` (`0x454D414E`) to match the gfortran oracle.

### 3. `[MEMORY]` hollerith_pack · Fortran L9 · `eqs`

Detected Hollerith constant `4H=` for `EQS`. Packed as little-endian A4 `i32` (`0x2020203D`) to match the gfortran oracle.

### 4. `[MEMORY]` hollerith_pack · Fortran L9 · `blank`

Detected Hollerith constant `4H` for `BLANK`. Packed as little-endian A4 `i32` (`0x20202020`) to match the gfortran oracle.

### 5. `[MEMORY]` common_binding

Bound `COMMON /XMSSG/` (UFM; 43 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 6. `[MEMORY]` common_binding

Bound `COMMON /SYSTEM/` (IBUF, IOUT; 178 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 7. `[CFG]` strategy_state_machine

Control flow (13 GO TOs, 10 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 8. `[CFG]` lift_do_loop · Fortran L13

Lifted Fortran `DO 10 I = 1, 6, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 9. `[CFG]` lift_do_loop · Fortran L17

Lifted Fortran `DO 20 I = 1, 2, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 10. `[CFG]` lift_do_loop · Fortran L20

Lifted Fortran `DO 30 I = 3, 6, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 11. `[CFG]` lift_do_loop · Fortran L37

Lifted Fortran `DO 40 I = 1, NX, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 12. `[CFG]` lift_do_loop · Fortran L47

Lifted Fortran `DO 38 J = 1, 3, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 13. `[CFG]` lift_do_loop · Fortran L59

Lifted Fortran `DO 70 I = 1, NAS, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 14. `[ORACLE]` synthesize_driver · `redu`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/redu.f` and matching Rust parity test.

### 15. `[ORACLE]` golden_captured

Captured oracle golden `parity/golden/redu.txt` from pinned `vendor/nastran95/mis/redu.f`.
