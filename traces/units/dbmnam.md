# Rusty Unit Trace: `DBMNAM` (`vendor/nastran95/mds/dbmnam.f`)

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T13:28:59Z`
- **Steps**: 9

## Reasoning Log

### 1. `[ANALYZE]` select_unit · `dbmnam`

Inspecting `vendor/nastran95/mds/dbmnam.f`. `DBMNAM` is a leaf routine with zero external calls, so it can be ported and verified in complete isolation. It accesses COMMON blocks `/XFIAT/`, `/XFIST/`.

### 2. `[MEMORY]` hollerith_pack · Fortran L14 · `pool`

Detected Hollerith constant `4HPOOL` for `POOL`. Packed as little-endian A4 `i32` (`0x4C4F4F50`) to match the gfortran oracle.

### 3. `[MEMORY]` hollerith_pack · Fortran L14 · `blank`

Detected Hollerith constant `4H` for `BLANK`. Packed as little-endian A4 `i32` (`0x20202020`) to match the gfortran oracle.

### 4. `[MEMORY]` common_binding

Bound `COMMON /XFIST/` (FIST; 114 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 5. `[MEMORY]` common_binding

Bound `COMMON /XFIAT/` (FIAT; 1103 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 6. `[CFG]` strategy_state_machine

Control flow (4 GO TOs, 3 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 7. `[CFG]` lift_do_loop · Fortran L17

Lifted Fortran `DO 10 I = 1, LIM, 2` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 8. `[ORACLE]` synthesize_driver · `dbmnam`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/dbmnam.f` and matching Rust parity test.

### 9. `[ORACLE]` golden_captured

Captured oracle golden `parity/golden/dbmnam.txt` from pinned `vendor/nastran95/mds/dbmnam.f`.
