# Rusty Unit Trace: `SSWTCH` (`vendor/nastran95/mis/sswtch.f`)

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T19:29:54Z`
- **Steps**: 9

## Reasoning Log

### 1. `[ANALYZE]` select_unit · `sswtch`

Inspecting `vendor/nastran95/mis/sswtch.f`. Selecting `SSWTCH` next because it has no unresolved callees — clean leaf boundary. It accesses COMMON blocks `/SEM/`, `/SYSTEM/`, `/XLINK/`.

### 2. `[MEMORY]` hollerith_pack · Fortran L32 · `renter`

Detected Hollerith constant `4HREEN` for `RENTER`. Packed as little-endian A4 `i32` (`0x4E454552`) to match the gfortran oracle.

### 3. `[MEMORY]` common_binding

Bound `COMMON /SYSTEM/` (XSYS, SWITCH; 178 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 4. `[MEMORY]` common_binding

Bound `COMMON /XLINK/` (LXLINK, MAXLNK; 222 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 5. `[MEMORY]` common_binding

Bound `COMMON /SEM/` (DUMMY, NS; 33 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 6. `[CFG]` strategy_state_machine

Control flow (5 GO TOs, 4 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 7. `[CFG]` lift_do_loop · Fortran L59

Lifted Fortran `DO 20 I = 1, MAXLNK, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 8. `[ORACLE]` synthesize_driver · `sswtch`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/sswtch.f` and matching Rust parity test.

### 9. `[ORACLE]` golden_captured

Captured oracle golden `parity/golden/sswtch.txt` from pinned `vendor/nastran95/mis/sswtch.f`.
