# Rusty Unit Trace: `ALAMDA` (`vendor/nastran95/mis/alamda.f`)

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T19:42:47Z`
- **Steps**: 5

## Reasoning Log

### 1. `[ANALYZE]` select_unit · `alamda`

Inspecting `vendor/nastran95/mis/alamda.f`. `ALAMDA` is a leaf routine with zero external calls, so it can be ported and verified in complete isolation. It accesses COMMON blocks `/BLK1/`.

### 2. `[MEMORY]` common_binding

Bound `COMMON /BLK1/` (SCRK, SPS, SNS, DSTR, AI, PI, DEL, SIGMA, BETA, RES; 11 words). Layout is consistent across the corpus, so it maps directly to typed slice/struct parameters.

### 3. `[CFG]` strategy_state_machine

Control flow (1 GO TOs, 1 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 4. `[ORACLE]` synthesize_driver · `alamda`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/alamda.f` and matching Rust parity test.

### 5. `[ORACLE]` golden_captured

Captured oracle golden `parity/golden/alamda.txt` from pinned `vendor/nastran95/mis/alamda.f`.
