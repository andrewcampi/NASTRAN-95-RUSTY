# Rusty Unit Trace: `CIFSDD` (`vendor/nastran95/mis/cifsdd.f`)

- **Engine**: Rusty (deterministic Fortran-to-Rust Etch)
- **Recorded**: `2026-12-08T21:34:26Z`
- **Steps**: 12

## Reasoning Log

### 1. `[ANALYZE]` select_unit · `cifsdd`

Inspecting `vendor/nastran95/mis/cifsdd.f`. Selecting `CIFSDD` next because it has no unresolved callees — clean leaf boundary. It accesses COMMON blocks `/CIFS1P/`, `/CIFS2P/`, `/CIFS3P/`, `/CIFS4P/`, `/CIFS5P/`.

### 2. `[MEMORY]` hollerith_pack · Fortran L23 · `icc`

Detected Hollerith constant `1HC` for `ICC`. Packed as little-endian A4 `i32` (`0x20202043`) to match the gfortran oracle.

### 3. `[MEMORY]` hollerith_pack · Fortran L23 · `ipp`

Detected Hollerith constant `1HP` for `IPP`. Packed as little-endian A4 `i32` (`0x20202050`) to match the gfortran oracle.

### 4. `[MEMORY]` common_binding

Bound `COMMON /CIFS1P/` (B1, BARDF2, BARDF5, BARDF6, BARDF7, BARDF8, KM1, SLOT, IDRDL; 9 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 5. `[MEMORY]` common_binding

Bound `COMMON /CIFS2P/` (FPHYS, FPHYS1, KM2, DMIFLG, IBCDS, FTHRU, FPHYS2; 7 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 6. `[MEMORY]` common_binding

Bound `COMMON /CIFS3P/` (GRDMSG, LA1, L7, KM3, L0, G1, LH, IGDST2, IGDST6, IGDST7, IGDST8, IDDSF, IDFREQ, IDRAD, NVAR, IDS, JMS, KMS, LPLF; 19 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 7. `[MEMORY]` common_binding

Bound `COMMON /CIFS4P/` (J, KM4, LFLSYM, FFPHYS; 23 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 8. `[MEMORY]` common_binding

Bound `COMMON /CIFS5P/` (KM5, IC, IP, ICONT, IAERO, IPOPT; 6 words). Different routines declare this block with different member names/shapes, so I am binding it through a unified word-slice view.

### 9. `[CFG]` strategy_structured

Control flow (0 GO TOs, 0 labels) is cleanly reducible. Lifted directly to structured Rust `if`/`while`/`loop` with zero state-machine boilerplate.

### 10. `[CFG]` lift_do_loop · Fortran L63

Lifted Fortran `DO 100 I = 3, 20, 1` to an explicit `while` loop preserving Fortran 77 trip-count and post-loop induction variable value.

### 11. `[ORACLE]` synthesize_driver · `cifsdd`

Synthesized deterministic 3-case bit-exact Fortran driver `parity/drivers/cifsdd.f` and matching Rust parity test.

### 12. `[ORACLE]` golden_captured

Captured oracle golden `parity/golden/cifsdd.txt` from pinned `vendor/nastran95/mis/cifsdd.f`.
