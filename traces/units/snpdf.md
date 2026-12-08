# Rusty Unit Trace: `SNPDF` (`vendor/nastran95/mis/snpdf.f`)

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T14:13:21Z`
- **Steps**: 5

## Reasoning Log

### 1. `[ANALYZE]` select_unit · `snpdf`

Inspecting `vendor/nastran95/mis/snpdf.f`. Selecting `SNPDF` next because it has no unresolved callees — clean leaf boundary. It touches no COMMON blocks.

### 2. `[CFG]` strategy_state_machine

Control flow (9 GO TOs, 8 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 3. `[CFG]` lift_arith_if · Fortran L57

Line 57 `IF (CAB*CBB) 40,50,50`: folded `< 0` -> L40, `>= 0` -> L50

### 4. `[ORACLE]` synthesize_driver · `snpdf`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/snpdf.f` and matching Rust parity test.

### 5. `[ORACLE]` golden_captured

Captured oracle golden `parity/golden/snpdf.txt` from pinned `vendor/nastran95/mis/snpdf.f`.
