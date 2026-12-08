# Rusty Unit Trace: `INT2A8` (`vendor/nastran95/mis/int2a8.f`)

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T19:46:35Z`
- **Steps**: 13

## Reasoning Log

### 1. `[ANALYZE]` select_unit · `int2a8`

Inspecting `vendor/nastran95/mis/int2a8.f`. `INT2A8` calls `KHRBC2`, all of which are already resolved in the port graph. It accesses COMMON blocks `/MACHIN/`, `/SYSTEM/`.

### 2. `[MEMORY]` common_binding

Bound `COMMON /MACHIN/` (MACH; 6 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 3. `[MEMORY]` common_binding

Bound `COMMON /SYSTEM/` (DUMMY, NBPC, NBPW, NCPW; 178 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 4. `[MEMORY]` equivalence_lowered

Lowered 3 local `EQUIVALENCE` group(s) (7 aliased symbols) to zero-`unsafe` `WordBuf` storage.

### 5. `[CFG]` strategy_state_machine

Control flow (32 GO TOs, 25 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 6. `[CFG]` lift_do_loop · Fortran L50

Lifted Fortran `DO 110 J = 1, 8, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 7. `[CFG]` lift_arith_if · Fortran L68

Line 68 `IF (JX) 210,150,220`: 3-way branch to L210/L150/L220

### 8. `[CFG]` lift_arith_if · Fortran L117

Line 117 `IF (LU-NN+1) 280,250,270`: 3-way branch to L280/L250/L270

### 9. `[CFG]` lift_do_loop · Fortran L128

Lifted Fortran `DO 300 J = 1, 8, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 10. `[CFG]` lift_arith_if · Fortran L134

Line 134 `IF (NT) 320,440,330`: 3-way branch to L320/L440/L330

### 11. `[CFG]` lift_do_loop · Fortran L144

Lifted Fortran `DO 360 J = N, 8, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 12. `[ORACLE]` synthesize_driver · `int2a8`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/int2a8.f` and matching Rust parity test.

### 13. `[ORACLE]` golden_captured

Captured oracle golden `parity/golden/int2a8.txt` from pinned `vendor/nastran95/mis/int2a8.f`.
