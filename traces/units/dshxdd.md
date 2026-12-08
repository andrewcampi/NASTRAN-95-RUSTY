# Rusty Unit Trace: `DSHXDD` (`vendor/nastran95/mds/dshxdd.f`)

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T19:32:07Z`
- **Steps**: 6

## Reasoning Log

### 1. `[ANALYZE]` select_unit · `dshxdd`

Inspecting `vendor/nastran95/mds/dshxdd.f`. `DSHXDD` is a leaf routine with zero external calls, so it can be ported and verified in complete isolation. It accesses COMMON blocks `/DSBUFF/`.

### 2. `[MEMORY]` common_binding

Bound `COMMON /DSBUFF/` (IIBUFF; 2048 words). Layout is consistent across the corpus, so it maps directly to typed slice/struct parameters.

### 3. `[CFG]` strategy_structured

Control flow (0 GO TOs, 0 labels) is cleanly reducible. Lifted directly to structured Rust `if`/`while`/`loop` with zero state-machine boilerplate.

### 4. `[CFG]` lift_do_loop · Fortran L4

Lifted Fortran `DO 10 K = 1, LEN, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 5. `[ORACLE]` synthesize_driver · `dshxdd`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/dshxdd.f` and matching Rust parity test.

### 6. `[ORACLE]` golden_captured

Captured oracle golden `parity/golden/dshxdd.txt` from pinned `vendor/nastran95/mds/dshxdd.f`.
