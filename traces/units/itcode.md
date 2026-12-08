# Rusty Unit Trace: `ITCODE` (`vendor/nastran95/mis/itcode.f`)

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T21:34:27Z`
- **Steps**: 7

## Reasoning Log

### 1. `[ANALYZE]` select_unit · `itcode`

Inspecting `vendor/nastran95/mis/itcode.f`. `ITCODE` is a leaf routine with zero external calls, so it can be ported and verified in complete isolation. It accesses COMMON blocks `/ITEMDT/`, `/SYS/`.

### 2. `[MEMORY]` common_binding

Bound `COMMON /ITEMDT/` (NITEM, ITEM; 176 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 3. `[MEMORY]` common_binding

Bound `COMMON /SYS/` (SYS, IFRST; 6 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 4. `[CFG]` strategy_state_machine

Control flow (1 GO TOs, 1 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 5. `[CFG]` lift_do_loop · Fortran L10

Lifted Fortran `DO 10 I = 1, NITEM, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 6. `[ORACLE]` synthesize_driver · `itcode`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/itcode.f` and matching Rust parity test.

### 7. `[ORACLE]` golden_captured

Captured oracle golden `parity/golden/itcode.txt` from pinned `vendor/nastran95/mis/itcode.f`.
