# Rusty Feature Trace: `core-geom-utils`

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T01:12:05Z`
- **Steps**: 42

## Reasoning Log

### 1. `[GIT]` branch_created

Created feature branch `etch/feature-core-geom-utils` from `main`.

### 2. `[MEMORY]` unify_common_struct · `Context::gpta1`

Allocated unified `Context.gpta1` (`WordBuf::new(2153)`) for `COMMON /GPTA1/` across 55 units.

### 3. `[MEMORY]` unify_common_struct · `Context::system`

Allocated unified `Context.system` (`WordBuf::new(178)`) for `COMMON /SYSTEM/` across 965 units.

### 4. `[MEMORY]` unify_common_struct · `Context::xfiat`

Allocated unified `Context.xfiat` (`WordBuf::new(1103)`) for `COMMON /XFIAT/` across 34 units.

### 5. `[MEMORY]` unify_common_struct · `Context::xfist`

Allocated unified `Context.xfist` (`WordBuf::new(114)`) for `COMMON /XFIST/` across 35 units.

### 6. `[MEMORY]` block_data_init · `Context::new`

Lowered `BLOCK DATA GPTABD` (1937 initialized words) into `Context::new()`.

### 7. `[MEMORY]` block_data_init · `Context::new`

Lowered `BLOCK DATA SEMDBD` (1394 initialized words) into `Context::new()`.

### 8. `[ANALYZE]` select_unit · `daxb`

Inspecting `vendor/nastran95/mis/daxb.f`. `DAXB` is a leaf routine with zero external calls, so it can be ported and verified in complete isolation. It touches no COMMON blocks.

### 9. `[CFG]` strategy_structured

Control flow (0 GO TOs, 0 labels) is cleanly reducible. Lifted directly to structured Rust `if`/`while`/`loop` with zero state-machine boilerplate.

### 10. `[ORACLE]` synthesize_driver · `daxb`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/daxb.f` and matching Rust parity test.

### 11. `[ORACLE]` golden_captured

Compiled and ran Fortran parity driver `parity/drivers/daxb.f` against the pinned gfortran oracle. Captured golden `parity/golden/daxb.txt` (sha256: `0b87d973363adf4f`).

```text
gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -o /tmp/rusty_oracle_drv parity/drivers/daxb.f vendor/nastran95/mis/daxb.f && /tmp/rusty_oracle_drv
```

### 12. `[ANALYZE]` select_unit · `dcross`

Inspecting `vendor/nastran95/mis/dcross.f`. Selecting `DCROSS` next because it has no unresolved callees — clean leaf boundary. It touches no COMMON blocks.

### 13. `[CFG]` strategy_structured

Control flow (0 GO TOs, 0 labels) is cleanly reducible. Lifted directly to structured Rust `if`/`while`/`loop` with zero state-machine boilerplate.

### 14. `[ORACLE]` synthesize_driver · `dcross`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/dcross.f` and matching Rust parity test.

### 15. `[ORACLE]` golden_captured

Compiled and ran Fortran parity driver `parity/drivers/dcross.f` against the pinned gfortran oracle. Captured golden `parity/golden/dcross.txt` (sha256: `efbc48121108f325`).

```text
gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -o /tmp/rusty_oracle_drv parity/drivers/dcross.f vendor/nastran95/mis/dcross.f && /tmp/rusty_oracle_drv
```

### 16. `[ANALYZE]` select_unit · `dnorm`

Inspecting `vendor/nastran95/mis/dnorm.f`. Selecting `DNORM` next because it has no unresolved callees — clean leaf boundary. It touches no COMMON blocks.

### 17. `[CFG]` strategy_structured

Control flow (0 GO TOs, 0 labels) is cleanly reducible. Lifted directly to structured Rust `if`/`while`/`loop` with zero state-machine boilerplate.

### 18. `[ORACLE]` synthesize_driver · `dnorm`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/dnorm.f` and matching Rust parity test.

### 19. `[ORACLE]` golden_captured

Compiled and ran Fortran parity driver `parity/drivers/dnorm.f` against the pinned gfortran oracle. Captured golden `parity/golden/dnorm.txt` (sha256: `7818c437061010a0`).

```text
gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -o /tmp/rusty_oracle_drv parity/drivers/dnorm.f vendor/nastran95/mis/dnorm.f && /tmp/rusty_oracle_drv
```

### 20. `[ANALYZE]` select_unit · `insert`

Inspecting `vendor/nastran95/mis/insert.f`. Selecting `INSERT` next because it has no unresolved callees — clean leaf boundary. It touches no COMMON blocks.

### 21. `[CFG]` strategy_state_machine

Control flow (6 GO TOs, 4 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 22. `[ORACLE]` synthesize_driver · `insert`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/insert.f` and matching Rust parity test.

### 23. `[ORACLE]` golden_captured

Compiled and ran Fortran parity driver `parity/drivers/insert.f` against the pinned gfortran oracle. Captured golden `parity/golden/insert.txt` (sha256: `628e824129fd092f`).

```text
gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -o /tmp/rusty_oracle_drv parity/drivers/insert.f vendor/nastran95/mis/insert.f && /tmp/rusty_oracle_drv
```

### 24. `[ANALYZE]` select_unit · `delset`

Inspecting `vendor/nastran95/mis/delset.f`. `DELSET` is a leaf routine with zero external calls, so it can be ported and verified in complete isolation. It accesses COMMON blocks `/GPTA1/`, `/SYSTEM/`.

### 25. `[MEMORY]` common_binding

Bound `COMMON /SYSTEM/` (NSKIP, IDUM; 178 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 26. `[MEMORY]` common_binding

Bound `COMMON /GPTA1/` (NELEM, LAST, INCR, NE; 2153 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 27. `[CFG]` strategy_structured

Control flow (0 GO TOs, 0 labels) is cleanly reducible. Lifted directly to structured Rust `if`/`while`/`loop` with zero state-machine boilerplate.

### 28. `[CFG]` lift_do_loop · Fortran L17

Lifted Fortran `DO 100 I = 1, 9, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 29. `[ORACLE]` synthesize_driver · `delset`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/delset.f` and matching Rust parity test.

### 30. `[ORACLE]` golden_captured

Compiled and ran Fortran parity driver `parity/drivers/delset.f` against the pinned gfortran oracle. Captured golden `parity/golden/delset.txt` (sha256: `71d8b757aa17dd41`).

```text
gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -o /tmp/rusty_oracle_drv parity/drivers/delset.f vendor/nastran95/mis/delset.f && /tmp/rusty_oracle_drv
```

### 31. `[ANALYZE]` select_unit · `fname`

Inspecting `vendor/nastran95/mis/fname.f`. `FNAME` is a leaf routine with zero external calls, so it can be ported and verified in complete isolation. It accesses COMMON blocks `/XFIAT/`, `/XFIST/`.

### 32. `[MEMORY]` hollerith_pack · Fortran L8 · `nblank`

Detected Hollerith constant `4H` for `NBLANK`. Packed as little-endian A4 `i32` (`0x20202020`) to match the gfortran oracle.

### 33. `[MEMORY]` hollerith_pack · Fortran L9 · `non1`

Detected Hollerith constant `4H (NO` for `NON1`. Packed as little-endian A4 `i32` (`0x4F4E2820`) to match the gfortran oracle.

### 34. `[MEMORY]` hollerith_pack · Fortran L9 · `non2`

Detected Hollerith constant `4HNE)` for `NON2`. Packed as little-endian A4 `i32` (`0x2029454E`) to match the gfortran oracle.

### 35. `[MEMORY]` common_binding

Bound `COMMON /XFIST/` (FIST; 114 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 36. `[MEMORY]` common_binding

Bound `COMMON /XFIAT/` (FIAT; 1103 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 37. `[CFG]` strategy_state_machine

Control flow (2 GO TOs, 3 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 38. `[CFG]` lift_do_loop · Fortran L14

Lifted Fortran `DO 10 J = 3, N, 2` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 39. `[CFG]` lift_arith_if · Fortran L24

Line 24 `IF (K) 21,21,30`: folded `<= 0` -> L21, `> 0` -> L30

### 40. `[ORACLE]` synthesize_driver · `fname`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/fname.f` and matching Rust parity test.

### 41. `[ORACLE]` golden_captured

Compiled and ran Fortran parity driver `parity/drivers/fname.f` against the pinned gfortran oracle. Captured golden `parity/golden/fname.txt` (sha256: `d2160a4e8cbd3182`).

```text
gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -o /tmp/rusty_oracle_drv parity/drivers/fname.f vendor/nastran95/mis/fname.f && /tmp/rusty_oracle_drv
```

### 42. `[VERIFY]` parity_exact

Rust parity test `nastran-core` passed with 0 bytes differing against `(suite)` (0 bytes verified).
