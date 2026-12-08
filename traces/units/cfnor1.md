# Rusty Unit Trace: `CFNOR1` (`vendor/nastran95/mis/cfnor1.f`)

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T21:31:40Z`
- **Steps**: 9

## Reasoning Log

### 1. `[ANALYZE]` select_unit · `cfnor1`

Inspecting `vendor/nastran95/mis/cfnor1.f`. `CFNOR1` is a leaf routine with zero external calls, so it can be ported and verified in complete isolation. It accesses COMMON blocks `/FEERXC/`, `/SYSTEM/`, `/XMSSG/`.

### 2. `[MEMORY]` common_binding

Bound `COMMON /XMSSG/` (UFM, UWM; 43 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 3. `[MEMORY]` common_binding

Bound `COMMON /FEERXC/` (DUMXC, QPR; 29 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 4. `[MEMORY]` common_binding

Bound `COMMON /SYSTEM/` (KSYSTM; 178 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 5. `[CFG]` strategy_state_machine

Control flow (7 GO TOs, 5 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 6. `[CFG]` lift_do_loop · Fortran L41

Lifted Fortran `DO 10 I = 1, SIZE2, 2` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 7. `[CFG]` lift_do_loop · Fortran L77

Lifted Fortran `DO 40 I = 1, SIZE2, 2` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 8. `[ORACLE]` synthesize_driver · `cfnor1`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/cfnor1.f` and matching Rust parity test.

### 9. `[ORACLE]` golden_captured

Captured oracle golden `parity/golden/cfnor1.txt` from pinned `vendor/nastran95/mis/cfnor1.f`.
