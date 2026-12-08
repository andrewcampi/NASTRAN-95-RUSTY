# Rusty Unit Trace: `KHRBCD` (`vendor/nastran95/mds/khrbcd.f`)

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T19:29:53Z`
- **Steps**: 9

## Reasoning Log

### 1. `[ANALYZE]` select_unit · `khrbcd`

Inspecting `vendor/nastran95/mds/khrbcd.f`. `KHRBCD` is a leaf routine with zero external calls, so it can be ported and verified in complete isolation. It touches no COMMON blocks.

### 2. `[MEMORY]` equivalence_lowered

Lowered 1 local `EQUIVALENCE` group(s) (5 aliased symbols) to zero-`unsafe` `WordBuf` storage.

### 3. `[CFG]` strategy_state_machine

Control flow (0 GO TOs, 5 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 4. `[CFG]` lift_do_loop · Fortran L33

Lifted Fortran `DO 10 I = 1, 20, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 5. `[CFG]` lift_do_loop · Fortran L43

Lifted Fortran `DO 20 I = 1, 25, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 6. `[CFG]` lift_do_loop · Fortran L72

Lifted Fortran `DO 30 I = 1, 20, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 7. `[CFG]` lift_do_loop · Fortran L82

Lifted Fortran `DO 40 I = 1, 18, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 8. `[ORACLE]` synthesize_driver · `khrbcd`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/khrbcd.f` and matching Rust parity test.

### 9. `[ORACLE]` golden_captured

Captured oracle golden `parity/golden/khrbcd.txt` from pinned `vendor/nastran95/mds/khrbcd.f`.
