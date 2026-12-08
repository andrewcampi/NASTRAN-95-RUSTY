# Rusty Unit Trace: `K2B` (`vendor/nastran95/mds/k2b.f`)

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T19:29:52Z`
- **Steps**: 5

## Reasoning Log

### 1. `[ANALYZE]` select_unit · `k2b`

Inspecting `vendor/nastran95/mds/k2b.f`. `K2B` is a leaf routine with zero external calls, so it can be ported and verified in complete isolation. It touches no COMMON blocks.

### 2. `[MEMORY]` equivalence_lowered

Lowered 1 local `EQUIVALENCE` group(s) (3 aliased symbols) to zero-`unsafe` `WordBuf` storage.

### 3. `[CFG]` strategy_state_machine

Control flow (2 GO TOs, 3 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 4. `[ORACLE]` synthesize_driver · `k2b`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/k2b.f` and matching Rust parity test.

### 5. `[ORACLE]` golden_captured

Captured oracle golden `parity/golden/k2b.txt` from pinned `vendor/nastran95/mds/k2b.f`.
