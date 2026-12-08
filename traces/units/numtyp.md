# Rusty Unit Trace: `NUMTYP` (`vendor/nastran95/mds/numtyp.f`)

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T19:29:54Z`
- **Steps**: 6

## Reasoning Log

### 1. `[ANALYZE]` select_unit · `numtyp`

Inspecting `vendor/nastran95/mds/numtyp.f`. Selecting `NUMTYP` next because it has no unresolved callees — clean leaf boundary. It touches no COMMON blocks.

### 2. `[MEMORY]` equivalence_lowered

Lowered 1 local `EQUIVALENCE` group(s) (2 aliased symbols) to zero-`unsafe` `WordBuf` storage.

### 3. `[CFG]` strategy_state_machine

Control flow (11 GO TOs, 5 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 4. `[CFG]` lift_do_loop · Fortran L25

Lifted Fortran `DO 100 I = 1, 4, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 5. `[ORACLE]` synthesize_driver · `numtyp`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/numtyp.f` and matching Rust parity test.

### 6. `[ORACLE]` golden_captured

Captured oracle golden `parity/golden/numtyp.txt` from pinned `vendor/nastran95/mds/numtyp.f`.
