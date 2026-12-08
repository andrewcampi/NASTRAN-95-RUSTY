# Rusty Unit Trace: `SCAT` (`vendor/nastran95/mis/scat.f`)

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T20:32:15Z`
- **Steps**: 8

## Reasoning Log

### 1. `[ANALYZE]` select_unit · `scat`

Inspecting `vendor/nastran95/mis/scat.f`. `SCAT` is a leaf routine with zero external calls, so it can be ported and verified in complete isolation. It accesses COMMON blocks `/BANDB/`, `/BANDS/`, `/SYSTEM/`.

### 2. `[MEMORY]` common_binding

Bound `COMMON /BANDB/` (DUM3B, NGRID; 9 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 3. `[MEMORY]` common_binding

Bound `COMMON /BANDS/` (NN, DUM3, MAXGRD, MAXDEG, KMOD; 11 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 4. `[MEMORY]` common_binding

Bound `COMMON /SYSTEM/` (ISYS, NOUT; 178 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 5. `[CFG]` strategy_state_machine

Control flow (5 GO TOs, 5 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 6. `[CFG]` lift_do_loop · Fortran L18

Lifted Fortran `DO 50 I = 1, NCON, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 7. `[ORACLE]` synthesize_driver · `scat`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/scat.f` and matching Rust parity test.

### 8. `[ORACLE]` golden_captured

Captured oracle golden `parity/golden/scat.txt` from pinned `vendor/nastran95/mis/scat.f`.
