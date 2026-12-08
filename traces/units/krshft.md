# Rusty Unit Trace: `KRSHFT` (`vendor/nastran95/mis/krshft.f`)

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T20:27:20Z`
- **Steps**: 6

## Reasoning Log

### 1. `[ANALYZE]` select_unit · `krshft`

Inspecting `vendor/nastran95/mis/krshft.f`. Selecting `KRSHFT` next because it has no unresolved callees — clean leaf boundary. It accesses COMMON blocks `/MACHIN/`, `/SYSTEM/`.

### 2. `[MEMORY]` common_binding

Bound `COMMON /MACHIN/` (MAC, LQRO; 6 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 3. `[MEMORY]` common_binding

Bound `COMMON /SYSTEM/` (DUMMY, NBPC; 178 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 4. `[CFG]` strategy_state_machine

Control flow (2 GO TOs, 3 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 5. `[ORACLE]` synthesize_driver · `krshft`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/krshft.f` and matching Rust parity test.

### 6. `[ORACLE]` golden_captured

Captured oracle golden `parity/golden/krshft.txt` from pinned `vendor/nastran95/mis/krshft.f`.
