# Rusty Unit Trace: `KHRFN1` (`vendor/nastran95/mds/khrfn1.f`)

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T20:24:44Z`
- **Steps**: 5

## Reasoning Log

### 1. `[ANALYZE]` select_unit · `khrfn1`

Inspecting `vendor/nastran95/mds/khrfn1.f`. Selecting `KHRFN1` next because it has no unresolved callees — clean leaf boundary. It touches no COMMON blocks.

### 2. `[MEMORY]` equivalence_lowered

Lowered 2 local `EQUIVALENCE` group(s) (4 aliased symbols) to zero-`unsafe` `WordBuf` storage.

### 3. `[CFG]` strategy_structured

Control flow (0 GO TOs, 0 labels) is cleanly reducible. Lifted directly to structured Rust `if`/`while`/`loop` with zero state-machine boilerplate.

### 4. `[ORACLE]` synthesize_driver · `khrfn1`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/khrfn1.f` and matching Rust parity test.

### 5. `[ORACLE]` golden_captured

Captured oracle golden `parity/golden/khrfn1.txt` from pinned `vendor/nastran95/mds/khrfn1.f`.
