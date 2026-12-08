# Rusty Unit Trace: `SORTDG` (`vendor/nastran95/mis/sortdg.f`)

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T21:23:39Z`
- **Steps**: 7

## Reasoning Log

### 1. `[ANALYZE]` select_unit · `sortdg`

Inspecting `vendor/nastran95/mis/sortdg.f`. `SORTDG` is a leaf routine with zero external calls, so it can be ported and verified in complete isolation. It accesses COMMON blocks `/BANDG/`.

### 2. `[MEMORY]` common_binding

Bound `COMMON /BANDG/` (N, IDPTH; 3 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 3. `[CFG]` strategy_state_machine

Control flow (3 GO TOs, 3 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 4. `[CFG]` lift_do_loop · Fortran L15

Lifted Fortran `DO 30 I = 1, IND, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 5. `[CFG]` lift_do_loop · Fortran L26

Lifted Fortran `DO 50 I = 1, X2, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 6. `[ORACLE]` synthesize_driver · `sortdg`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/sortdg.f` and matching Rust parity test.

### 7. `[ORACLE]` golden_captured

Captured oracle golden `parity/golden/sortdg.txt` from pinned `vendor/nastran95/mis/sortdg.f`.
