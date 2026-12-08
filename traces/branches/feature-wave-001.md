# Rusty Feature Trace: `wave-001`

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T13:28:59Z`
- **Steps**: 28

## Reasoning Log

### 1. `[GIT]` branch_created

Created feature branch `etch/feature-wave-001` from `main`.

### 2. `[MEMORY]` unify_common_struct · `Context::condad`

Allocated unified `Context.condad` (`WordBuf::new(16)`) for `COMMON /CONDAD/` across 29 units.

### 3. `[MEMORY]` unify_common_struct · `Context::condas`

Allocated unified `Context.condas` (`WordBuf::new(16)`) for `COMMON /CONDAS/` across 153 units.

### 4. `[MEMORY]` unify_common_struct · `Context::gpta1`

Allocated unified `Context.gpta1` (`WordBuf::new(2153)`) for `COMMON /GPTA1/` across 55 units.

### 5. `[MEMORY]` unify_common_struct · `Context::system`

Allocated unified `Context.system` (`WordBuf::new(178)`) for `COMMON /SYSTEM/` across 965 units.

### 6. `[MEMORY]` unify_common_struct · `Context::xfiat`

Allocated unified `Context.xfiat` (`WordBuf::new(1103)`) for `COMMON /XFIAT/` across 34 units.

### 7. `[MEMORY]` unify_common_struct · `Context::xfist`

Allocated unified `Context.xfist` (`WordBuf::new(114)`) for `COMMON /XFIST/` across 35 units.

### 8. `[MEMORY]` block_data_init · `Context::new`

Lowered `BLOCK DATA GPTABD` (1937 initialized words) into `Context::new()`.

### 9. `[MEMORY]` block_data_init · `Context::new`

Lowered `BLOCK DATA SEMDBD` (1394 initialized words) into `Context::new()`.

### 10. `[ANALYZE]` select_unit · `dbmnam`

Inspecting `vendor/nastran95/mds/dbmnam.f`. Selecting `DBMNAM` next because it has no unresolved callees — clean leaf boundary. It accesses COMMON blocks `/XFIAT/`, `/XFIST/`.

### 11. `[MEMORY]` hollerith_pack · Fortran L14 · `pool`

Detected Hollerith constant `4HPOOL` for `POOL`. Packed as little-endian A4 `i32` (`0x4C4F4F50`) to match the gfortran oracle.

### 12. `[MEMORY]` hollerith_pack · Fortran L14 · `blank`

Detected Hollerith constant `4H` for `BLANK`. Packed as little-endian A4 `i32` (`0x20202020`) to match the gfortran oracle.

### 13. `[MEMORY]` common_binding

Bound `COMMON /XFIST/` (FIST; 114 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 14. `[MEMORY]` common_binding

Bound `COMMON /XFIAT/` (FIAT; 1103 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 15. `[CFG]` strategy_state_machine

Control flow (4 GO TOs, 3 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 16. `[CFG]` lift_do_loop · Fortran L17

Lifted Fortran `DO 10 I = 1, LIM, 2` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 17. `[ORACLE]` synthesize_driver · `dbmnam`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/dbmnam.f` and matching Rust parity test.

### 18. `[ORACLE]` golden_captured

Compiled and ran Fortran parity driver `parity/drivers/dbmnam.f` against the pinned gfortran oracle. Captured golden `parity/golden/dbmnam.txt` (sha256: `22d05305e2d7b847`).

```text
gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -o /tmp/rusty_oracle_drv parity/drivers/dbmnam.f vendor/nastran95/mds/dbmnam.f && /tmp/rusty_oracle_drv
```

### 19. `[ANALYZE]` select_unit · `makmcb`

Inspecting `vendor/nastran95/mis/makmcb.f`. `MAKMCB` is a leaf routine with zero external calls, so it can be ported and verified in complete isolation. It touches no COMMON blocks.

### 20. `[CFG]` strategy_structured

Control flow (0 GO TOs, 0 labels) is cleanly reducible. Lifted directly to structured Rust `if`/`while`/`loop` with zero state-machine boilerplate.

### 21. `[ORACLE]` synthesize_driver · `makmcb`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/makmcb.f` and matching Rust parity test.

### 22. `[ORACLE]` golden_captured

Compiled and ran Fortran parity driver `parity/drivers/makmcb.f` against the pinned gfortran oracle. Captured golden `parity/golden/makmcb.txt` (sha256: `572d7cc33fbef7f6`).

```text
gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -o /tmp/rusty_oracle_drv parity/drivers/makmcb.f vendor/nastran95/mis/makmcb.f && /tmp/rusty_oracle_drv
```

### 23. `[ANALYZE]` select_unit · `zeroc`

Inspecting `vendor/nastran95/mis/zeroc.f`. Selecting `ZEROC` next because it has no unresolved callees — clean leaf boundary. It touches no COMMON blocks.

### 24. `[CFG]` strategy_structured

Control flow (0 GO TOs, 0 labels) is cleanly reducible. Lifted directly to structured Rust `if`/`while`/`loop` with zero state-machine boilerplate.

### 25. `[CFG]` lift_do_loop · Fortran L7

Lifted Fortran `DO 10 I = 1, N, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 26. `[ORACLE]` synthesize_driver · `zeroc`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/zeroc.f` and matching Rust parity test.

### 27. `[ORACLE]` golden_captured

Compiled and ran Fortran parity driver `parity/drivers/zeroc.f` against the pinned gfortran oracle. Captured golden `parity/golden/zeroc.txt` (sha256: `aec7b4cb4321e0df`).

```text
gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -o /tmp/rusty_oracle_drv parity/drivers/zeroc.f vendor/nastran95/mis/zeroc.f && /tmp/rusty_oracle_drv
```

### 28. `[VERIFY]` parity_exact

Rust parity test `nastran-core` passed with 0 bytes differing against `(suite)` (0 bytes verified).
