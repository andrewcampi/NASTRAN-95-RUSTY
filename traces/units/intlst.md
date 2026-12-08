# Rusty Unit Trace: `INTLST` (`vendor/nastran95/mis/intlst.f`)

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T21:37:17Z`
- **Steps**: 6

## Reasoning Log

### 1. `[ANALYZE]` select_unit · `intlst`

Inspecting `vendor/nastran95/mis/intlst.f`. `INTLST` is a leaf routine with zero external calls, so it can be ported and verified in complete isolation. It touches no COMMON blocks.

### 2. `[MEMORY]` hollerith_pack · Fortran L4 · `to`

Detected Hollerith constant `2HTO` for `TO`. Packed as little-endian A4 `i32` (`0x20204F54`) to match the gfortran oracle.

### 3. `[MEMORY]` hollerith_pack · Fortran L4 · `thru`

Detected Hollerith constant `4HTHRU` for `THRU`. Packed as little-endian A4 `i32` (`0x55524854`) to match the gfortran oracle.

### 4. `[CFG]` strategy_state_machine

Control flow (3 GO TOs, 2 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 5. `[ORACLE]` synthesize_driver · `intlst`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/intlst.f` and matching Rust parity test.

### 6. `[ORACLE]` golden_captured

Captured oracle golden `parity/golden/intlst.txt` from pinned `vendor/nastran95/mis/intlst.f`.
