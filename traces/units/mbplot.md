# Rusty Unit Trace: `MBPLOT` (`vendor/nastran95/mis/mbplot.f`)

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T20:21:34Z`
- **Steps**: 14

## Reasoning Log

### 1. `[ANALYZE]` select_unit · `mbplot`

Inspecting `vendor/nastran95/mis/mbplot.f`. Selecting `MBPLOT` next because it has no unresolved callees — clean leaf boundary. It accesses COMMON blocks `/MBOXC/`, `/SYSTEM/`.

### 2. `[MEMORY]` hollerith_pack · Fortran L12 · `blank`

Detected Hollerith constant `1H` for `BLANK`. Packed as little-endian A4 `i32` (`0x20202020`) to match the gfortran oracle.

### 3. `[MEMORY]` hollerith_pack · Fortran L12 · `dia`

Detected Hollerith constant `1H.` for `DIA`. Packed as little-endian A4 `i32` (`0x2020202E`) to match the gfortran oracle.

### 4. `[MEMORY]` hollerith_pack · Fortran L12 · `wg`

Detected Hollerith constant `1HS` for `WG`. Packed as little-endian A4 `i32` (`0x20202053`) to match the gfortran oracle.

### 5. `[MEMORY]` hollerith_pack · Fortran L12 · `fp`

Detected Hollerith constant `1H1` for `FP`. Packed as little-endian A4 `i32` (`0x20202031`) to match the gfortran oracle.

### 6. `[MEMORY]` hollerith_pack · Fortran L12 · `tp`

Detected Hollerith constant `1H2` for `TP`. Packed as little-endian A4 `i32` (`0x20202032`) to match the gfortran oracle.

### 7. `[MEMORY]` hollerith_pack · Fortran L12 · `wk`

Detected Hollerith constant `1H,` for `WK`. Packed as little-endian A4 `i32` (`0x2020202C`) to match the gfortran oracle.

### 8. `[MEMORY]` common_binding

Bound `COMMON /SYSTEM/` (SYS, N6; 178 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 9. `[MEMORY]` common_binding

Bound `COMMON /MBOXC/` (NJJ, CRANK1, CRANK2, CNTRL1, CNTRL2, NBOX, NPTS0, NPTS1, NPTS2, ASYM, GC, CR, MACH, BETA, EK, EKBAR, EKM, BOXL, BOXW, BOXA, NCB, NSB, NSBD, NTOTE, KC, KC1, KC2, KCT, KC1T, KC2T; 30 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 10. `[CFG]` strategy_state_machine

Control flow (19 GO TOs, 12 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 11. `[CFG]` lift_do_loop · Fortran L21

Lifted Fortran `DO 3100 I = 1, NCBMX, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 12. `[CFG]` lift_do_loop · Fortran L22

Lifted Fortran `DO 1900 J = 1, NSBM, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 13. `[ORACLE]` synthesize_driver · `mbplot`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/mbplot.f` and matching Rust parity test.

### 14. `[ORACLE]` golden_captured

Captured oracle golden `parity/golden/mbplot.txt` from pinned `vendor/nastran95/mis/mbplot.f`.
