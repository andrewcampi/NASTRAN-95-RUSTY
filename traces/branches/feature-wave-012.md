# Rusty Feature Trace: `wave-012`

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T14:17:37Z`
- **Steps**: 45

## Reasoning Log

### 1. `[GIT]` branch_created

Created feature branch `etch/feature-wave-012` from `main`.

### 2. `[MEMORY]` unify_common_struct · `Context::condad`

Allocated unified `Context.condad` (`WordBuf::new(16)`) for `COMMON /CONDAD/` across 29 units.

### 3. `[MEMORY]` unify_common_struct · `Context::condas`

Allocated unified `Context.condas` (`WordBuf::new(16)`) for `COMMON /CONDAS/` across 153 units.

### 4. `[MEMORY]` unify_common_struct · `Context::gas`

Allocated unified `Context.gas` (`WordBuf::new(16)`) for `COMMON /GAS/` across 9 units.

### 5. `[MEMORY]` unify_common_struct · `Context::gpta1`

Allocated unified `Context.gpta1` (`WordBuf::new(2153)`) for `COMMON /GPTA1/` across 55 units.

### 6. `[MEMORY]` unify_common_struct · `Context::system`

Allocated unified `Context.system` (`WordBuf::new(178)`) for `COMMON /SYSTEM/` across 965 units.

### 7. `[MEMORY]` unify_common_struct · `Context::ud300c`

Allocated unified `Context.ud300c` (`WordBuf::new(8429)`) for `COMMON /UD300C/` across 10 units.

### 8. `[MEMORY]` unify_common_struct · `Context::ud3prt`

Allocated unified `Context.ud3prt` (`WordBuf::new(16)`) for `COMMON /UD3PRT/` across 9 units.

### 9. `[MEMORY]` unify_common_struct · `Context::upage`

Allocated unified `Context.upage` (`WordBuf::new(16)`) for `COMMON /UPAGE/` across 2 units.

### 10. `[MEMORY]` unify_common_struct · `Context::xfiat`

Allocated unified `Context.xfiat` (`WordBuf::new(1103)`) for `COMMON /XFIAT/` across 34 units.

### 11. `[MEMORY]` unify_common_struct · `Context::xfist`

Allocated unified `Context.xfist` (`WordBuf::new(114)`) for `COMMON /XFIST/` across 35 units.

### 12. `[MEMORY]` block_data_init · `Context::new`

Lowered `BLOCK DATA GPTABD` (1937 initialized words) into `Context::new()`.

### 13. `[MEMORY]` block_data_init · `Context::new`

Lowered `BLOCK DATA SEMDBD` (1394 initialized words) into `Context::new()`.

### 14. `[ANALYZE]` select_unit · `saxb`

Inspecting `vendor/nastran95/mis/saxb.f`. Selecting `SAXB` next because it has no unresolved callees — clean leaf boundary. It touches no COMMON blocks.

### 15. `[CFG]` strategy_state_machine

Control flow (0 GO TOs, 2 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 16. `[ORACLE]` synthesize_driver · `saxb`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/saxb.f` and matching Rust parity test.

### 17. `[ORACLE]` golden_captured

Compiled and ran Fortran parity driver `parity/drivers/saxb.f` against the pinned gfortran oracle. Captured golden `parity/golden/saxb.txt` (sha256: `f13b9a76cf848b2f`).

```text
gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -o /tmp/rusty_oracle_drv parity/drivers/saxb.f vendor/nastran95/mis/saxb.f && /tmp/rusty_oracle_drv
```

### 18. `[ANALYZE]` select_unit · `apdf`

Inspecting `vendor/nastran95/mis/apdf.f`. `APDF` is a leaf routine with zero external calls, so it can be ported and verified in complete isolation. It touches no COMMON blocks.

### 19. `[CFG]` strategy_structured

Control flow (0 GO TOs, 0 labels) is cleanly reducible. Lifted directly to structured Rust `if`/`while`/`loop` with zero state-machine boilerplate.

### 20. `[ORACLE]` synthesize_driver · `apdf`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/apdf.f` and matching Rust parity test.

### 21. `[ORACLE]` golden_captured

Compiled and ran Fortran parity driver `parity/drivers/apdf.f` against the pinned gfortran oracle. Captured golden `parity/golden/apdf.txt` (sha256: `be4db64451983a2a`).

```text
gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -o /tmp/rusty_oracle_drv parity/drivers/apdf.f vendor/nastran95/mis/apdf.f && /tmp/rusty_oracle_drv
```

### 22. `[ANALYZE]` select_unit · `iapd`

Inspecting `vendor/nastran95/mis/iapd.f`. `IAPD` is a leaf routine with zero external calls, so it can be ported and verified in complete isolation. It touches no COMMON blocks.

### 23. `[CFG]` strategy_state_machine

Control flow (2 GO TOs, 2 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 24. `[ORACLE]` synthesize_driver · `iapd`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/iapd.f` and matching Rust parity test.

### 25. `[ORACLE]` golden_captured

Compiled and ran Fortran parity driver `parity/drivers/iapd.f` against the pinned gfortran oracle. Captured golden `parity/golden/iapd.txt` (sha256: `98f3855093ff83a4`).

```text
gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -o /tmp/rusty_oracle_drv parity/drivers/iapd.f vendor/nastran95/mis/iapd.f && /tmp/rusty_oracle_drv
```

### 26. `[ANALYZE]` select_unit · `apdoe`

Inspecting `vendor/nastran95/mis/apdoe.f`. Selecting `APDOE` next because it has no unresolved callees — clean leaf boundary. It touches no COMMON blocks.

### 27. `[CFG]` strategy_state_machine

Control flow (6 GO TOs, 4 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 28. `[CFG]` lift_do_loop · Fortran L15

Lifted Fortran `DO 10 I = START, END, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 29. `[CFG]` lift_do_loop · Fortran L29

Lifted Fortran `DO 40 I = J, END, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 30. `[ORACLE]` synthesize_driver · `apdoe`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/apdoe.f` and matching Rust parity test.

### 31. `[ORACLE]` golden_captured

Compiled and ran Fortran parity driver `parity/drivers/apdoe.f` against the pinned gfortran oracle. Captured golden `parity/golden/apdoe.txt` (sha256: `b84f23b904c81c3e`).

```text
gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -o /tmp/rusty_oracle_drv parity/drivers/apdoe.f vendor/nastran95/mis/apdoe.f && /tmp/rusty_oracle_drv
```

### 32. `[ANALYZE]` select_unit · `area`

Inspecting `vendor/nastran95/mis/area.f`. Selecting `AREA` next because it has no unresolved callees — clean leaf boundary. It touches no COMMON blocks.

### 33. `[CFG]` strategy_structured

Control flow (0 GO TOs, 0 labels) is cleanly reducible. Lifted directly to structured Rust `if`/`while`/`loop` with zero state-machine boilerplate.

### 34. `[ORACLE]` synthesize_driver · `area`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/area.f` and matching Rust parity test.

### 35. `[ORACLE]` golden_captured

Compiled and ran Fortran parity driver `parity/drivers/area.f` against the pinned gfortran oracle. Captured golden `parity/golden/area.txt` (sha256: `7dd0b192de6a1a98`).

```text
gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -o /tmp/rusty_oracle_drv parity/drivers/area.f vendor/nastran95/mis/area.f && /tmp/rusty_oracle_drv
```

### 36. `[ANALYZE]` select_unit · `arrm`

Inspecting `vendor/nastran95/mis/arrm.f`. `ARRM` is a leaf routine with zero external calls, so it can be ported and verified in complete isolation. It touches no COMMON blocks.

### 37. `[CFG]` strategy_state_machine

Control flow (14 GO TOs, 14 labels) contains cross-block jumps. Emitting a clean, explicit label dispatcher (`match __label`) to guarantee 100% identical execution paths without altering branch semantics.

### 38. `[CFG]` lift_do_loop · Fortran L7

Lifted Fortran `DO 30 I = 1, 3, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 39. `[CFG]` lift_arith_if · Fortran L20

Line 20 `IF (ND(2) - ND(3)) 50,40,80`: 3-way branch to L50/L40/L80

### 40. `[CFG]` lift_arith_if · Fortran L22

Line 22 `IF (ND(1) - ND(3)) 70,60,110`: 3-way branch to L70/L60/L110

### 41. `[CFG]` lift_arith_if · Fortran L34

Line 34 `IF (ND(1) - ND(2)) 100,90,110`: 3-way branch to L100/L90/L110

### 42. `[CFG]` lift_arith_if · Fortran L45

Line 45 `IF (ND(2) - ND(3)) 130,120,140`: 3-way branch to L130/L120/L140

### 43. `[ORACLE]` synthesize_driver · `arrm`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/arrm.f` and matching Rust parity test.

### 44. `[ORACLE]` golden_captured

Compiled and ran Fortran parity driver `parity/drivers/arrm.f` against the pinned gfortran oracle. Captured golden `parity/golden/arrm.txt` (sha256: `92bcf2aae71e5760`).

```text
gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -o /tmp/rusty_oracle_drv parity/drivers/arrm.f vendor/nastran95/mis/arrm.f && /tmp/rusty_oracle_drv
```

### 45. `[VERIFY]` parity_exact

Rust parity test `nastran-core` passed with 0 bytes differing against `(suite)` (0 bytes verified).
