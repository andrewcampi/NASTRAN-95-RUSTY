# Rusty Unit Trace: `FNAME` (`vendor/nastran95/mis/fname.f`)

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T01:12:08Z`
- **Steps**: 11

## Reasoning Log

### 1. `[ANALYZE]` select_unit · `fname`

Inspecting `vendor/nastran95/mis/fname.f`. Selecting `FNAME` next because it has no unresolved callees — clean leaf boundary. It accesses COMMON blocks `/XFIAT/`, `/XFIST/`.

### 2. `[MEMORY]` hollerith_pack · Fortran L8 · `nblank`

Detected Hollerith constant `4H` for `NBLANK`. Packed as little-endian A4 `i32` (`0x20202020`) to match the gfortran oracle.

### 3. `[MEMORY]` hollerith_pack · Fortran L9 · `non1`

Detected Hollerith constant `4H (NO` for `NON1`. Packed as little-endian A4 `i32` (`0x4F4E2820`) to match the gfortran oracle.

### 4. `[MEMORY]` hollerith_pack · Fortran L9 · `non2`

Detected Hollerith constant `4HNE)` for `NON2`. Packed as little-endian A4 `i32` (`0x2029454E`) to match the gfortran oracle.

### 5. `[MEMORY]` common_binding

Bound `COMMON /XFIST/` (FIST; 114 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 6. `[MEMORY]` common_binding

Bound `COMMON /XFIAT/` (FIAT; 1103 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 7. `[CFG]` strategy_state_machine

Control flow (2 GO TOs, 3 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 8. `[CFG]` lift_do_loop · Fortran L14

Lifted Fortran `DO 10 J = 3, N, 2` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 9. `[CFG]` lift_arith_if · Fortran L24

Line 24 `IF (K) 21,21,30`: folded `<= 0` -> L21, `> 0` -> L30

### 10. `[ORACLE]` synthesize_driver · `fname`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/fname.f` and matching Rust parity test.

### 11. `[ORACLE]` golden_captured

Captured oracle golden `parity/golden/fname.txt` from pinned `vendor/nastran95/mis/fname.f`.
