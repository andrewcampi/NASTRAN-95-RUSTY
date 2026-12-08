# Rusty Unit Trace: `BISLOC` (`vendor/nastran95/mis/bisloc.f`)

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T13:51:36Z`
- **Steps**: 8

## Reasoning Log

### 1. `[ANALYZE]` select_unit · `bisloc`

Inspecting `vendor/nastran95/mis/bisloc.f`. Selecting `BISLOC` next because it has no unresolved callees — clean leaf boundary. It touches no COMMON blocks.

### 2. `[CFG]` strategy_state_machine

Control flow (10 GO TOs, 14 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 3. `[CFG]` lift_arith_if · Fortran L23

Line 23 `IF (ID-ARR(J)) 30,90,40`: 3-way branch to L30/L90/L40

### 4. `[CFG]` lift_arith_if · Fortran L27

Line 27 `IF (KHI-KLO -1) 100,60,10`: 3-way branch to L100/L60/L10

### 5. `[CFG]` lift_do_loop · Fortran L44

Lifted Fortran `DO 130 J = 1, KHI, LEN` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 6. `[CFG]` lift_arith_if · Fortran L45

Line 45 `IF (ARR(J)-ID) 130,90,140`: 3-way branch to L130/L90/L140

### 7. `[ORACLE]` synthesize_driver · `bisloc`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/bisloc.f` and matching Rust parity test.

### 8. `[ORACLE]` golden_captured

Captured oracle golden `parity/golden/bisloc.txt` from pinned `vendor/nastran95/mis/bisloc.f`.
