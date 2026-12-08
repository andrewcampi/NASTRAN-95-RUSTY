# Rusty Unit Trace: `AXLOOP` (`vendor/nastran95/mis/axloop.f`)

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T20:29:46Z`
- **Steps**: 9

## Reasoning Log

### 1. `[ANALYZE]` select_unit · `axloop`

Inspecting `vendor/nastran95/mis/axloop.f`. `AXLOOP` is a leaf routine with zero external calls, so it can be ported and verified in complete isolation. It accesses COMMON blocks `/BLANK/`, `/SYSTEM/`, `/XMSSG/`.

### 2. `[MEMORY]` common_binding

Bound `COMMON /XMSSG/` (UFM, UWM; 43 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 3. `[MEMORY]` common_binding

Bound `COMMON /SYSTEM/` (SYSBUF, OTPE; 178 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 4. `[MEMORY]` common_binding

Bound `COMMON /BLANK/` (IDUM, EPSE; 116 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 5. `[CFG]` strategy_state_machine

Control flow (9 GO TOs, 7 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 6. `[CFG]` lift_do_loop · Fortran L143

Lifted Fortran `DO 240 N = 1, 15000, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 7. `[CFG]` lift_do_loop · Fortran L166

Lifted Fortran `DO 260 N = 1, 15000, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 8. `[ORACLE]` synthesize_driver · `axloop`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/axloop.f` and matching Rust parity test.

### 9. `[ORACLE]` golden_captured

Captured oracle golden `parity/golden/axloop.txt` from pinned `vendor/nastran95/mis/axloop.f`.
