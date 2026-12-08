# Rusty Unit Trace: `CDETM2` (`vendor/nastran95/mis/cdetm2.f`)

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T21:28:50Z`
- **Steps**: 13

## Reasoning Log

### 1. `[ANALYZE]` select_unit · `cdetm2`

Inspecting `vendor/nastran95/mis/cdetm2.f`. Selecting `CDETM2` next because it has no unresolved callees — clean leaf boundary. It touches no COMMON blocks.

### 2. `[MEMORY]` equivalence_lowered

Lowered 1 local `EQUIVALENCE` group(s) (4 aliased symbols) to zero-`unsafe` `WordBuf` storage.

### 3. `[CFG]` strategy_state_machine

Control flow (19 GO TOs, 17 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 4. `[CFG]` lift_do_loop · Fortran L13

Lifted Fortran `DO 10 I = 1, 3, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 5. `[CFG]` lift_do_loop · Fortran L16

Lifted Fortran `DO 20 I = 2, 6, 2` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 6. `[CFG]` lift_do_loop · Fortran L24

Lifted Fortran `DO 30 I = 1, 3, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 7. `[CFG]` lift_do_loop · Fortran L33

Lifted Fortran `DO 80 I = 1, 3, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 8. `[CFG]` lift_arith_if · Fortran L49

Line 49 `IF (IPS(2)-IPS(3)) 100,90,130`: 3-way branch to L100/L90/L130

### 9. `[CFG]` lift_arith_if · Fortran L51

Line 51 `IF (IPS(1)-IPS(3)) 120,110,160`: 3-way branch to L120/L110/L160

### 10. `[CFG]` lift_arith_if · Fortran L57

Line 57 `IF (IPS(1)-IPS(2)) 150,140,160`: 3-way branch to L150/L140/L160

### 11. `[CFG]` lift_arith_if · Fortran L63

Line 63 `IF (IPS(2)-IPS(3)) 180,170,190`: 3-way branch to L180/L170/L190

### 12. `[ORACLE]` synthesize_driver · `cdetm2`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/cdetm2.f` and matching Rust parity test.

### 13. `[ORACLE]` golden_captured

Captured oracle golden `parity/golden/cdetm2.txt` from pinned `vendor/nastran95/mis/cdetm2.f`.
