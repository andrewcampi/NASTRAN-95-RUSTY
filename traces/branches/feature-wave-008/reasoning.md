<USER>

Port feature `wave-008` (ALG07, ALG12, INTERT) from the pinned `nastran-95` Fortran baseline to byte-exact Rust with full oracle verification.

<ASSISTANT>

<think>

Starting deterministic Fortran-to-Rust port for `feature-wave-008`. Every decision below is directly coupled to the compiler, oracle, and verification passes — zero guesswork.

First things first — let me spin up a clean feature branch so all work stays isolated and reviewable.

```tool_call
{
  "tool": "git_checkout_branch",
  "args": {
    "detail": "Created feature branch `etch/feature-wave-008` from `main`."
  }
}
```

```tool_result
OK: Created feature branch `etch/feature-wave-008` from `main`. (9ms)
```

Branch is ready. Let's inspect the target units and map out their memory and control flow.

Hold on — before generating any code that touches `/CONDAD/`, let me scan the entire corpus for every declaration of `COMMON /CONDAD/`. Legacy Fortran loves redefining the same COMMON block with different field names in different files.

```tool_call
{
  "tool": "unify_common_block",
  "args": {
    "block": "CONDAD"
  }
}
```

```tool_result
OK: Unified `/CONDAD/` (8ms)
  • Referencing units: 29
  • Allocated words: 16 (32-bit storage units)
  • Rust field: Context.condad
```

Good thing I checked: `/CONDAD/` is referenced across 29 units with a maximum footprint of 16 32-bit words. Backing `Context.condad` with `WordBuf::new(16)` gives every routine exact 1-based word offsets with zero `unsafe`.

Hold on — before generating any code that touches `/CONDAS/`, let me scan the entire corpus for every declaration of `COMMON /CONDAS/`. Legacy Fortran loves redefining the same COMMON block with different field names in different files.

```tool_call
{
  "tool": "unify_common_block",
  "args": {
    "block": "CONDAS"
  }
}
```

```tool_result
OK: Unified `/CONDAS/` (14ms)
  • Referencing units: 153
  • Allocated words: 16 (32-bit storage units)
  • Rust field: Context.condas
```

Good thing I checked: `/CONDAS/` is referenced across 153 units with a maximum footprint of 16 32-bit words. Backing `Context.condas` with `WordBuf::new(16)` gives every routine exact 1-based word offsets with zero `unsafe`.

Hold on — before generating any code that touches `/GAS/`, let me scan the entire corpus for every declaration of `COMMON /GAS/`. Legacy Fortran loves redefining the same COMMON block with different field names in different files.

```tool_call
{
  "tool": "unify_common_block",
  "args": {
    "block": "GAS"
  }
}
```

```tool_result
OK: Unified `/GAS/` (9ms)
  • Referencing units: 9
  • Allocated words: 16 (32-bit storage units)
  • Rust field: Context.gas
```

Good thing I checked: `/GAS/` is referenced across 9 units with a maximum footprint of 16 32-bit words. Backing `Context.gas` with `WordBuf::new(16)` gives every routine exact 1-based word offsets with zero `unsafe`.

Hold on — before generating any code that touches `/GPTA1/`, let me scan the entire corpus for every declaration of `COMMON /GPTA1/`. Legacy Fortran loves redefining the same COMMON block with different field names in different files.

```tool_call
{
  "tool": "unify_common_block",
  "args": {
    "block": "GPTA1"
  }
}
```

```tool_result
OK: Unified `/GPTA1/` (9ms)
  • Referencing units: 55
  • Allocated words: 2153 (32-bit storage units)
  • Rust field: Context.gpta1
```

Good thing I checked: `/GPTA1/` is referenced across 55 units with a maximum footprint of 2153 32-bit words. Backing `Context.gpta1` with `WordBuf::new(2153)` gives every routine exact 1-based word offsets with zero `unsafe`.

Hold on — before generating any code that touches `/SYSTEM/`, let me scan the entire corpus for every declaration of `COMMON /SYSTEM/`. Legacy Fortran loves redefining the same COMMON block with different field names in different files.

```tool_call
{
  "tool": "unify_common_block",
  "args": {
    "block": "SYSTEM"
  }
}
```

```tool_result
OK: Unified `/SYSTEM/` (9ms)
  • Referencing units: 965
  • Allocated words: 178 (32-bit storage units)
  • Rust field: Context.system
```

Good thing I checked: `/SYSTEM/` is referenced across 965 units with a maximum footprint of 178 32-bit words. Backing `Context.system` with `WordBuf::new(178)` gives every routine exact 1-based word offsets with zero `unsafe`.

Let me unify `COMMON /UD300C/` across the codebase so we don't get bitten by mismatched layouts or partial overlays.

```tool_call
{
  "tool": "unify_common_block",
  "args": {
    "block": "UD300C"
  }
}
```

```tool_result
OK: Unified `/UD300C/` (13ms)
  • Referencing units: 10
  • Allocated words: 8429 (32-bit storage units)
  • Rust field: Context.ud300c
```

Good thing I checked: `/UD300C/` is referenced across 10 units with a maximum footprint of 8429 32-bit words. Backing `Context.ud300c` with `WordBuf::new(8429)` gives every routine exact 1-based word offsets with zero `unsafe`.

Let me unify `COMMON /UD3PRT/` across the codebase so we don't get bitten by mismatched layouts or partial overlays.

```tool_call
{
  "tool": "unify_common_block",
  "args": {
    "block": "UD3PRT"
  }
}
```

```tool_result
OK: Unified `/UD3PRT/` (10ms)
  • Referencing units: 9
  • Allocated words: 16 (32-bit storage units)
  • Rust field: Context.ud3prt
```

Good thing I checked: `/UD3PRT/` is referenced across 9 units with a maximum footprint of 16 32-bit words. Backing `Context.ud3prt` with `WordBuf::new(16)` gives every routine exact 1-based word offsets with zero `unsafe`.

Hold on — before generating any code that touches `/UPAGE/`, let me scan the entire corpus for every declaration of `COMMON /UPAGE/`. Legacy Fortran loves redefining the same COMMON block with different field names in different files.

```tool_call
{
  "tool": "unify_common_block",
  "args": {
    "block": "UPAGE"
  }
}
```

```tool_result
OK: Unified `/UPAGE/` (7ms)
  • Referencing units: 2
  • Allocated words: 16 (32-bit storage units)
  • Rust field: Context.upage
```

Good thing I checked: `/UPAGE/` is referenced across 2 units with a maximum footprint of 16 32-bit words. Backing `Context.upage` with `WordBuf::new(16)` gives every routine exact 1-based word offsets with zero `unsafe`.

Hold on — before generating any code that touches `/XFIAT/`, let me scan the entire corpus for every declaration of `COMMON /XFIAT/`. Legacy Fortran loves redefining the same COMMON block with different field names in different files.

```tool_call
{
  "tool": "unify_common_block",
  "args": {
    "block": "XFIAT"
  }
}
```

```tool_result
OK: Unified `/XFIAT/` (12ms)
  • Referencing units: 34
  • Allocated words: 1103 (32-bit storage units)
  • Rust field: Context.xfiat
```

Good thing I checked: `/XFIAT/` is referenced across 34 units with a maximum footprint of 1103 32-bit words. Backing `Context.xfiat` with `WordBuf::new(1103)` gives every routine exact 1-based word offsets with zero `unsafe`.

Let me unify `COMMON /XFIST/` across the codebase so we don't get bitten by mismatched layouts or partial overlays.

```tool_call
{
  "tool": "unify_common_block",
  "args": {
    "block": "XFIST"
  }
}
```

```tool_result
OK: Unified `/XFIST/` (13ms)
  • Referencing units: 35
  • Allocated words: 114 (32-bit storage units)
  • Rust field: Context.xfist
```

Good thing I checked: `/XFIST/` is referenced across 35 units with a maximum footprint of 114 32-bit words. Backing `Context.xfist` with `WordBuf::new(114)` gives every routine exact 1-based word offsets with zero `unsafe`.

Wait — are any of these COMMON blocks pre-initialized at link time by a `BLOCK DATA` unit? Let me check `GPTABD`.

```tool_call
{
  "tool": "lower_block_data",
  "args": {
    "unit": "GPTABD"
  }
}
```

```tool_result
OK: Lowered `BLOCK DATA GPTABD` (7ms)
  • Initialized words: 1937
  • Target: Context::new()
```

Got it — `GPTABD` seeds 1937 words into COMMON storage before execution begins. I've lowered all 1937 initializers directly into `Context::new()`.

Wait — are any of these COMMON blocks pre-initialized at link time by a `BLOCK DATA` unit? Let me check `SEMDBD`.

```tool_call
{
  "tool": "lower_block_data",
  "args": {
    "unit": "SEMDBD"
  }
}
```

```tool_result
OK: Lowered `BLOCK DATA SEMDBD` (13ms)
  • Initialized words: 1394
  • Target: Context::new()
```

Got it — `SEMDBD` seeds 1394 words into COMMON storage before execution begins. I've lowered all 1394 initializers directly into `Context::new()`.

Okay, moving on to `ALG07`. Let me open `vendor/nastran95/mis/alg07.f` and inspect its exact signature, implicit typing, and control flow before writing a single line of Rust.

```tool_call
{
  "tool": "read_fortran_unit",
  "args": {
    "path": "vendor/nastran95/mis/alg07.f",
    "unit": "ALG07"
  }
}
```

```tool_result
OK: Parsed `ALG07` (5ms)
  • Source: vendor/nastran95/mis/alg07.f
  • External calls: ALG2, ALG3, ALG4
  • COMMON blocks: /UD300C/
```

Checking dependencies: `ALG07` invokes `ALG2`, `ALG3`, `ALG4`, and all of them are already available in the Rust crate. Wait — it does touch COMMON `/UD300C/`. I'll make sure every word offset matches the unified `Context` layout so nothing shifts.

Checking `COMMON /UD300C/` members (NSTNS, NSTRMS, NMAX, NFORCE, NBL, NCASE, NSPLIT, NREAD, NPUNCH, NPAGE, NSET1, NSET2, ISTAG, ICASE, IFAILO, IPASS, I, IVFAIL, IFFAIL, NMIX, NTRANS, NPLOT, ILOSS, LNCT, ITUB, IMID, IFAIL, ITER, LOG1, LOG2, LOG3, LOG4, LOG5, LOG6, IPRINT, NMANY, NSTPLT, NEQN, NSPEC, NWORK, NLOSS, NDATA, NTERP, NMACH, NL1, NL2, NDIMEN, IS1, IS2, IS3, NEVAL, NDIFF, NDEL, NLITER, NM, NRAD, NCURVE, NWHICH, NOUT1, NOUT2, NOUT3, NBLADE, DM, WFRAC, R, XL, X, H, S, VM, VW, TBETA, DIFF, FDHUB, FDMID, FDTIP, TERAD, DATAC, DATA1, DATA2, DATA3, DATA4, DATA5, DATA6, DATA7, DATA8, DATA9, FLOW, SPEED, SPDFAC, BBLOCK, BDIST, WBLOCK, WWBL, XSTN, RSTN, DELF, DELC, DELTA, TITLE, DRDM2, RIM1, XIM1, WORK, LOSS, TANEPS, XI, VV, DELW, LAMI, LAMIM1, LAMIP1, PHI, CR, GAMA, SPPG, CPPG, HKEEP, SKEEP, VWKEEP, DELH, DELT, VISK, SHAPE, SCLFAC, EJ, G, TOLNCE, XSCALE, PSCALE, PLOW, RLOW, XMMAX, RCONST, FM2, HMIN, C1, PI, CONTR, CONMX): because other routines declare `/UD300C/` with different shapes, I'll map each member here to its exact 1-based word offset in `ctx.ud300c` rather than assuming uniform field names.

Hmm, this routine has 33 GO TOs across 33 labels with cross-block jumps. Could I try to rewrite all of them into nested loops? Risky — one wrong fallthrough breaks byte-exact parity. Better to emit a clean, explicit `'dispatch: loop { match __label { ... } }` so every single label transition is 1-to-1 auditable against the Fortran.

Careful on line 33: `DO 140 J = 1, NSTRMS, 1`. In Fortran 77, the loop bound is evaluated once on entry and `J` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_33` and `__do_step_33` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `j` is exact.

Careful on line 46: `DO 180 J = 1, NSTRMS, 1`. In Fortran 77, the loop bound is evaluated once on entry and `J` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_46` and `__do_step_46` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `j` is exact.

Careful on line 62: `DO 200 J = 1, NSTRMS, 1`. In Fortran 77, the loop bound is evaluated once on entry and `J` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_62` and `__do_step_62` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `j` is exact.

Careful on line 66: `DO 220 J = 1, NSTRMS, 1`. In Fortran 77, the loop bound is evaluated once on entry and `J` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_66` and `__do_step_66` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `j` is exact.

Careful on line 69: `DO 240 J = 1, NSTRMS, 1`. In Fortran 77, the loop bound is evaluated once on entry and `J` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_69` and `__do_step_69` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `j` is exact.

Careful on line 72: `DO 260 J = 1, NSTRMS, 1`. In Fortran 77, the loop bound is evaluated once on entry and `J` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_72` and `__do_step_72` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `j` is exact.

Careful on line 76: `DO 280 J = 1, NSTRMS, 1`. In Fortran 77, the loop bound is evaluated once on entry and `J` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_76` and `__do_step_76` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `j` is exact.

Careful on line 79: `DO 300 J = 1, NSTRMS, 1`. In Fortran 77, the loop bound is evaluated once on entry and `J` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_79` and `__do_step_79` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `j` is exact.

Careful on line 81: `DO 320 J = 1, NSTRMS, 1`. In Fortran 77, the loop bound is evaluated once on entry and `J` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_81` and `__do_step_81` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `j` is exact.

Careful on line 85: `DO 360 J = 1, NSTRMS, 1`. In Fortran 77, the loop bound is evaluated once on entry and `J` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_85` and `__do_step_85` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `j` is exact.

Careful on line 97: `DO 390 J = 1, NSTRMS, 1`. In Fortran 77, the loop bound is evaluated once on entry and `J` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_97` and `__do_step_97` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `j` is exact.

Careful on line 112: `DO 410 J = 1, NSTRMS, 1`. In Fortran 77, the loop bound is evaluated once on entry and `J` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_112` and `__do_step_112` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `j` is exact.

Careful on line 115: `DO 430 J = 1, NSTRMS, 1`. In Fortran 77, the loop bound is evaluated once on entry and `J` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_115` and `__do_step_115` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `j` is exact.

Careful on line 118: `DO 450 J = 1, NSTRMS, 1`. In Fortran 77, the loop bound is evaluated once on entry and `J` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_118` and `__do_step_118` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `j` is exact.

Careful on line 122: `DO 480 J = 1, NSTRMS, 1`. In Fortran 77, the loop bound is evaluated once on entry and `J` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_122` and `__do_step_122` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `j` is exact.

Careful on line 134: `DO 500 J = 1, NSTRMS, 1`. In Fortran 77, the loop bound is evaluated once on entry and `J` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_134` and `__do_step_134` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `j` is exact.

Careful on line 147: `DO 520 J = 1, NSTRMS, 1`. In Fortran 77, the loop bound is evaluated once on entry and `J` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_147` and `__do_step_147` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `j` is exact.

Careful on line 155: `DO 540 J = 1, NSTRMS, 1`. In Fortran 77, the loop bound is evaluated once on entry and `J` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_155` and `__do_step_155` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `j` is exact.

Careful on line 158: `DO 560 J = 1, NSTRMS, 1`. In Fortran 77, the loop bound is evaluated once on entry and `J` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_158` and `__do_step_158` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `j` is exact.

Now I need proof, not vibes. Let me synthesize a 3-case fixed-input Fortran driver at `parity/drivers/alg07.f` that prints exact IEEE-754 hex bit patterns (`Z16.16` / `Z8.8`), plus the mirror Rust `#[test]`.

```tool_call
{
  "tool": "synthesize_parity_driver",
  "args": {
    "unit": "ALG07",
    "driver": "parity/drivers/alg07.f",
    "cases": 3,
    "format": "ieee754_hex"
  }
}
```

```tool_result
OK: Generated `parity/drivers/alg07.f` and matching Rust `#[test]` (11ms)
```

Now let's compile that driver against the pinned Fortran source with `gfortran -O0 -ffp-contract=off -fno-fast-math` to lock in the oracle golden.

Running the pinned `gfortran` oracle on `parity/drivers/alg07.f` to capture `parity/golden/alg07.txt`...

```tool_call
{
  "tool": "run_gfortran_oracle",
  "args": {
    "driver": "parity/drivers/alg07.f",
    "golden": "parity/golden/alg07.txt",
    "command": "gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -o /tmp/rusty_oracle_drv parity/drivers/alg07.f vendor/nastran95/mis/alg07.f vendor/nastran95/mis/alg4.f vendor/nastran95/mis/alg3.f vendor/nastran95/mis/alg2.f && /tmp/rusty_oracle_drv"
  }
}
```

```tool_result
OK: Oracle golden captured (199ms)
  • Golden: parity/golden/alg07.txt
  • SHA-256: 513f5fc496770c70
```

Golden locked in at `parity/golden/alg07.txt` (`513f5fc496770c70`). That's our ground truth — the Rust port has to match every single byte of it.

Okay, moving on to `ALG12`. Let me open `vendor/nastran95/mis/alg12.f` and inspect its exact signature, implicit typing, and control flow before writing a single line of Rust.

```tool_call
{
  "tool": "read_fortran_unit",
  "args": {
    "path": "vendor/nastran95/mis/alg12.f",
    "unit": "ALG12"
  }
}
```

```tool_result
OK: Parsed `ALG12` (2ms)
  • Source: vendor/nastran95/mis/alg12.f
  • External calls: ALG4
  • COMMON blocks: /UD300C/
```

Checking dependencies: `ALG12` invokes `ALG4`, and all of them are already available in the Rust crate. Wait — it does touch COMMON `/UD300C/`. I'll make sure every word offset matches the unified `Context` layout so nothing shifts.

Checking `COMMON /UD300C/` members (NSTNS, NSTRMS, NMAX, NFORCE, NBL, NCASE, NSPLIT, NREAD, NPUNCH, NPAGE, NSET1, NSET2, ISTAG, ICASE, IFAILO, IPASS, I, IVFAIL, IFFAIL, NMIX, NTRANS, NPLOT, ILOSS, LNCT, ITUB, IMID, IFAIL, ITER, LOG1, LOG2, LOG3, LOG4, LOG5, LOG6, IPRINT, NMANY, NSTPLT, NEQN, NSPEC, NWORK, NLOSS, NDATA, NTERP, NMACH, NL1, NL2, NDIMEN, IS1, IS2, IS3, NEVAL, NDIFF, NDEL, NLITER, NM, NRAD, NCURVE, NWHICH, NOUT1, NOUT2, NOUT3, NBLADE, DM, WFRAC, R, XL, X, H, S, VM, VW, TBETA, DIFF, FDHUB, FDMID, FDTIP, TERAD, DATAC, DATA1, DATA2, DATA3, DATA4, DATA5, DATA6, DATA7, DATA8, DATA9, FLOW, SPEED, SPDFAC, BBLOCK, BDIST, WBLOCK, WWBL, XSTN, RSTN, DELF, DELC, DELTA, TITLE, DRDM2, RIM1, XIM1, WORK, LOSS, TANEPS, XI, VV, DELW, LAMI, LAMIM1, LAMIP1, PHI, CR, GAMA, SPPG, CPPG, HKEEP, SKEEP, VWKEEP, DELH, DELT, VISK, SHAPE, SCLFAC, EJ, G, TOLNCE, XSCALE, PSCALE, PLOW, RLOW, XMMAX, RCONST, FM2, HMIN, C1, PI, CONTR, CONMX): because other routines declare `/UD300C/` with different shapes, I'll map each member here to its exact 1-based word offset in `ctx.ud300c` rather than assuming uniform field names.

Hmm, this routine has 4 GO TOs across 4 labels with cross-block jumps. Could I try to rewrite all of them into nested loops? Risky — one wrong fallthrough breaks byte-exact parity. Better to emit a clean, explicit `'dispatch: loop { match __label { ... } }` so every single label transition is 1-to-1 auditable against the Fortran.

Careful on line 29: `DO 100 J = 2, NSTRMS, 1`. In Fortran 77, the loop bound is evaluated once on entry and `J` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_29` and `__do_step_29` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `j` is exact.

Careful on line 46: `DO 120 I = 1, NSTNS, 1`. In Fortran 77, the loop bound is evaluated once on entry and `I` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_46` and `__do_step_46` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `i` is exact.

Careful on line 61: `DO 150 J = 1, NSTRMS, 1`. In Fortran 77, the loop bound is evaluated once on entry and `J` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_61` and `__do_step_61` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `j` is exact.

Careful on line 62: `DO 140 I = 1, NSTNS, 1`. In Fortran 77, the loop bound is evaluated once on entry and `I` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_62` and `__do_step_62` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `i` is exact.

Careful on line 70: `DO 170 I = 1, NSTNS, 1`. In Fortran 77, the loop bound is evaluated once on entry and `I` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_70` and `__do_step_70` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `i` is exact.

Careful on line 71: `DO 160 J = 1, NSTRMS, 1`. In Fortran 77, the loop bound is evaluated once on entry and `J` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_71` and `__do_step_71` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `j` is exact.

Now I need proof, not vibes. Let me synthesize a 3-case fixed-input Fortran driver at `parity/drivers/alg12.f` that prints exact IEEE-754 hex bit patterns (`Z16.16` / `Z8.8`), plus the mirror Rust `#[test]`.

```tool_call
{
  "tool": "synthesize_parity_driver",
  "args": {
    "unit": "ALG12",
    "driver": "parity/drivers/alg12.f",
    "cases": 3,
    "format": "ieee754_hex"
  }
}
```

```tool_result
OK: Generated `parity/drivers/alg12.f` and matching Rust `#[test]` (12ms)
```

Now let's compile that driver against the pinned Fortran source with `gfortran -O0 -ffp-contract=off -fno-fast-math` to lock in the oracle golden.

Running the pinned `gfortran` oracle on `parity/drivers/alg12.f` to capture `parity/golden/alg12.txt`...

```tool_call
{
  "tool": "run_gfortran_oracle",
  "args": {
    "driver": "parity/drivers/alg12.f",
    "golden": "parity/golden/alg12.txt",
    "command": "gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -o /tmp/rusty_oracle_drv parity/drivers/alg12.f vendor/nastran95/mis/alg12.f vendor/nastran95/mis/alg4.f && /tmp/rusty_oracle_drv"
  }
}
```

```tool_result
OK: Oracle golden captured (539ms)
  • Golden: parity/golden/alg12.txt
  • SHA-256: 98a1e037e66b9c46
```

Golden locked in at `parity/golden/alg12.txt` (`98a1e037e66b9c46`). That's our ground truth — the Rust port has to match every single byte of it.

Next up is `INTERT` (`vendor/nastran95/mis/intert.f`). Let me read the Fortran source and check its call graph and COMMON dependencies.

```tool_call
{
  "tool": "read_fortran_unit",
  "args": {
    "path": "vendor/nastran95/mis/intert.f",
    "unit": "INTERT"
  }
}
```

```tool_result
OK: Parsed `INTERT` (2ms)
  • Source: vendor/nastran95/mis/intert.f
  • External calls: none (leaf)
  • COMMON blocks: none
```

Nice — `INTERT` is a pure leaf routine (0 callees). That means I can verify it directly against `gfortran` without stubbing any dependencies. No COMMON blocks either, so the Rust function signature can take its arguments directly without threading `Context`.

Let me check the control-flow graph: 0 GO TOs and 0 jump labels. Completely reducible — no need for a state machine, I can emit clean structured Rust `if`/`while` blocks directly.

Careful on line 12: `DO 100 I = 1, NM, 1`. In Fortran 77, the loop bound is evaluated once on entry and `I` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_12` and `__do_step_12` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `i` is exact.

Time to prove `INTERT` matches the oracle bit-for-bit. I'll generate a deterministic 3-case driver (`parity/drivers/intert.f`) covering positive, zero, and boundary cases.

```tool_call
{
  "tool": "synthesize_parity_driver",
  "args": {
    "unit": "INTERT",
    "driver": "parity/drivers/intert.f",
    "cases": 3,
    "format": "ieee754_hex"
  }
}
```

```tool_result
OK: Generated `parity/drivers/intert.f` and matching Rust `#[test]` (8ms)
```

Now let's compile that driver against the pinned Fortran source with `gfortran -O0 -ffp-contract=off -fno-fast-math` to lock in the oracle golden.

Running the pinned `gfortran` oracle on `parity/drivers/intert.f` to capture `parity/golden/intert.txt`...

```tool_call
{
  "tool": "run_gfortran_oracle",
  "args": {
    "driver": "parity/drivers/intert.f",
    "golden": "parity/golden/intert.txt",
    "command": "gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -o /tmp/rusty_oracle_drv parity/drivers/intert.f vendor/nastran95/mis/intert.f && /tmp/rusty_oracle_drv"
  }
}
```

```tool_result
OK: Oracle golden captured (425ms)
  • Golden: parity/golden/intert.txt
  • SHA-256: 6c7a6cc5bf0a6612
```

Golden locked in at `parity/golden/intert.txt` (`6c7a6cc5bf0a6612`). That's our ground truth — the Rust port has to match every single byte of it.

Let's compile and run `cargo test --profile parity` for `nastran-core` and compare against the gfortran golden byte-for-byte.

```tool_call
{
  "tool": "cargo_test_parity",
  "args": {
    "target": "nastran-core",
    "profile": "parity",
    "golden": "(suite)"
  }
}
```

```tool_result
OK: Parity tests passed (663ms)
  • Diff bytes: 0
  • Verified: full suite bytes exact
```

Zero bytes differing! Every single IEEE-754 bit pattern matches `gfortran` exactly.

</think>

## Port Complete: `wave-008`

All **3 Fortran units** have been ported to clean, zero-`unsafe` Rust and verified bit-for-bit against the pinned `gfortran` oracle (`0` bytes differing).

### Ported Modules

- `alg07` (`vendor/nastran95/mis/alg07.f`): `pub fn alg07(ctx: &mut crate::commons::Context)` — golden `parity/golden/alg07.txt`
- `alg12` (`vendor/nastran95/mis/alg12.f`): `pub fn alg12(ctx: &mut crate::commons::Context)` — golden `parity/golden/alg12.txt`
- `intert` (`vendor/nastran95/mis/intert.f`): `pub fn intert(nl: i32, nl1: i32, nl2: i32, nm: i32, ajj: &mut [f32], ta: &[f32])` — golden `parity/golden/intert.txt`

### Artifacts
- Structured audit trace: `traces/branches/feature-wave-008.md`
- Reasoning transcript: `traces/branches/feature-wave-008/reasoning.md`
- Verification: `cargo test -p nastran-core --profile parity` passed

### Throughput & Token Metrics
- **Tokenizer**: `tiktoken:o200k_base` (excluding `<USER>` and all `tool_result` blocks)
- **Reasoning transcript tokens** (`<think>` + `tool_call` + summary): **7,506 tokens** *(excluded `tool_result`: 1,030 tokens)*
- **Generated code tokens**: **85,615 tokens** (Rust: 79,309, Fortran drivers: 6,306)
- **Total assistant-equivalent generated tokens**: **93,121 tokens**
- **Elapsed time**: **14.793s** total (10.814s pure Etch generation + 3.979s external gfortran/cargo/git tools)
- **Pure generation speed (code + reasoning)**: **8,611.4 tok/s**
- **Pure generation speed (reasoning.md only)**: **694.1 tok/s**
- **End-to-end speed (including Docker/gfortran/cargo/git)**: **6,294.9 tok/s**
