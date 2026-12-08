# Rusty Unit Trace: `RSETUP` (`vendor/nastran95/mis/rsetup.f`)

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T14:21:28Z`
- **Steps**: 8

## Reasoning Log

### 1. `[ANALYZE]` select_unit · `rsetup`

Inspecting `vendor/nastran95/mis/rsetup.f`. Selecting `RSETUP` next because it has no unresolved callees — clean leaf boundary. It accesses COMMON blocks `/BANDB/`, `/BANDG/`.

### 2. `[MEMORY]` common_binding

Bound `COMMON /BANDB/` (DUM3B, NGRID; 9 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 3. `[MEMORY]` common_binding

Bound `COMMON /BANDG/` (N, IDPTH; 3 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 4. `[CFG]` strategy_state_machine

Control flow (4 GO TOs, 3 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 5. `[CFG]` lift_do_loop · Fortran L24

Lifted Fortran `DO 30 I = 1, IDPTH, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 6. `[CFG]` lift_do_loop · Fortran L26

Lifted Fortran `DO 140 I = 1, N, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 7. `[ORACLE]` synthesize_driver · `rsetup`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/rsetup.f` and matching Rust parity test.

### 8. `[ORACLE]` golden_captured

Captured oracle golden `parity/golden/rsetup.txt` from pinned `vendor/nastran95/mis/rsetup.f`.
