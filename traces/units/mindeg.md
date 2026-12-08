# Rusty Unit Trace: `MINDEG` (`vendor/nastran95/mis/mindeg.f`)

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T14:21:28Z`
- **Steps**: 9

## Reasoning Log

### 1. `[ANALYZE]` select_unit · `mindeg`

Inspecting `vendor/nastran95/mis/mindeg.f`. Selecting `MINDEG` next because it has no unresolved callees — clean leaf boundary. It accesses COMMON blocks `/BANDS/`.

### 2. `[MEMORY]` common_binding

Bound `COMMON /BANDS/` (NN; 11 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 3. `[CFG]` strategy_state_machine

Control flow (3 GO TOs, 4 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 4. `[CFG]` lift_do_loop · Fortran L13

Lifted Fortran `DO 100 I = 1, NN, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 5. `[CFG]` lift_arith_if · Fortran L14

Line 14 `IF (NC) 40,50,40`: 3-way branch to L40/L50/L40

### 6. `[CFG]` lift_arith_if · Fortran L15

Line 15 `IF (IC(I) -NC) 100,50,100`: 3-way branch to L100/L50/L100

### 7. `[CFG]` lift_arith_if · Fortran L16

Line 16 `IF (M-IDEG(I)) 100,100,60`: folded `<= 0` -> L100, `> 0` -> L60

### 8. `[ORACLE]` synthesize_driver · `mindeg`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/mindeg.f` and matching Rust parity test.

### 9. `[ORACLE]` golden_captured

Captured oracle golden `parity/golden/mindeg.txt` from pinned `vendor/nastran95/mis/mindeg.f`.
