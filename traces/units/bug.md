# Rusty Unit Trace: `BUG` (`vendor/nastran95/mis/bug.f`)

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T21:12:34Z`
- **Steps**: 6

## Reasoning Log

### 1. `[ANALYZE]` select_unit · `bug`

Inspecting `vendor/nastran95/mis/bug.f`. `BUG` calls `A42K8`, `FP2K8`, `INT2K8`, `NUMTYP`, `SSWTCH`, all of which are already resolved in the port graph. It accesses COMMON blocks `/SYSTEM/`.

### 2. `[MEMORY]` common_binding

Bound `COMMON /SYSTEM/` (IBUF, NOUT; 178 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 3. `[MEMORY]` equivalence_lowered

Lowered 1 local `EQUIVALENCE` group(s) (2 aliased symbols) to zero-`unsafe` `WordBuf` storage.

### 4. `[CFG]` strategy_state_machine

Control flow (13 GO TOs, 14 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 5. `[ORACLE]` synthesize_driver · `bug`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/bug.f` and matching Rust parity test.

### 6. `[ORACLE]` golden_captured

Captured oracle golden `parity/golden/bug.txt` from pinned `vendor/nastran95/mis/bug.f`.
