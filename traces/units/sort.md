# Rusty Unit Trace: `SORT` (`vendor/nastran95/mis/sort.f`)

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T21:21:03Z`
- **Steps**: 23

## Reasoning Log

### 1. `[ANALYZE]` select_unit · `sort`

Inspecting `vendor/nastran95/mis/sort.f`. `SORT` calls `KHRFN1`, all of which are already resolved in the port graph. It accesses COMMON blocks `/MACHIN/`, `/SYSTEM/`, `/TWO/`.

### 2. `[MEMORY]` common_binding

Bound `COMMON /SYSTEM/` (IBUF, NOUT, DM37, NBPW; 178 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 3. `[MEMORY]` common_binding

Bound `COMMON /MACHIN/` (MACH, IJHLF, LQRO; 6 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 4. `[MEMORY]` common_binding

Bound `COMMON /TWO/` (TWO; 33 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 5. `[MEMORY]` equivalence_lowered

Lowered 2 local `EQUIVALENCE` group(s) (4 aliased symbols) to zero-`unsafe` `WordBuf` storage.

### 6. `[CFG]` strategy_state_machine

Control flow (33 GO TOs, 30 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 7. `[CFG]` lift_do_loop · Fortran L116

Lifted Fortran `DO 20 I = 1, NC, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 8. `[CFG]` lift_arith_if · Fortran L138

Line 138 `IF (ZI-ZN) 170,70,150`: 3-way branch to L170/L70/L150

### 9. `[CFG]` lift_arith_if · Fortran L140

Line 140 `IF (Z(KEY+1,I)-Z(KEY+1,N)) 170,170,150`: folded `<= 0` -> L170, `> 0` -> L150

### 10. `[CFG]` lift_arith_if · Fortran L141

Line 141 `IF (RI-RN) 170,170,150`: folded `<= 0` -> L170, `> 0` -> L150

### 11. `[CFG]` lift_arith_if · Fortran L150

Line 150 `IF (KHRFN1(ZERO,4,ZI,1) - KHRFN1(ZERO,4,ZN,1)) 170,110,150`: 3-way branch to L170/L110/L150

### 12. `[CFG]` lift_arith_if · Fortran L153

Line 153 `IF (KHRFN1(ZERO,4,ZI,2) - KHRFN1(ZERO,4,ZN,2)) 170,120,150`: 3-way branch to L170/L120/L150

### 13. `[CFG]` lift_arith_if · Fortran L154

Line 154 `IF (KHRFN1(ZERO,4,ZI,3) - KHRFN1(ZERO,4,ZN,3)) 170,130,150`: 3-way branch to L170/L130/L150

### 14. `[CFG]` lift_arith_if · Fortran L155

Line 155 `IF (KHRFN1(ZERO,4,ZI,4) - KHRFN1(ZERO,4,ZN,4)) 170,140,150`: 3-way branch to L170/L140/L150

### 15. `[CFG]` lift_do_loop · Fortran L161

Lifted Fortran `DO 160 L = 1, NR, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 16. `[CFG]` lift_arith_if · Fortran L168

Line 168 `IF (J-K) 40,40,30`: folded `<= 0` -> L40, `> 0` -> L30

### 17. `[CFG]` lift_do_loop · Fortran L170

Lifted Fortran `DO 190 I = 1, NC, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 18. `[CFG]` lift_do_loop · Fortran L181

Lifted Fortran `DO 210 I = 1, J, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 19. `[CFG]` lift_do_loop · Fortran L184

Lifted Fortran `DO 270 II = 2, NC, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 20. `[CFG]` lift_do_loop · Fortran L191

Lifted Fortran `DO 260 I = 1, NR, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 21. `[CFG]` lift_do_loop · Fortran L194

Lifted Fortran `DO 250 J = JJ, II, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 22. `[ORACLE]` synthesize_driver · `sort`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/sort.f` and matching Rust parity test.

### 23. `[ORACLE]` golden_captured

Captured oracle golden `parity/golden/sort.txt` from pinned `vendor/nastran95/mis/sort.f`.
