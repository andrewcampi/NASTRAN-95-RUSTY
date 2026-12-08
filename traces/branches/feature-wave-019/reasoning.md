<USER>

Port feature `wave-019` (DBMMOV, GETURN, DSSDCB) from the pinned `nastran-95` Fortran baseline to byte-exact Rust with full oracle verification.

<ASSISTANT>

<think>

Starting deterministic Fortran-to-Rust port for `feature-wave-019`. Every decision below is directly coupled to the compiler, oracle, and verification passes — zero guesswork.

First things first — let me spin up a clean feature branch so all work stays isolated and reviewable.

```tool_call
{
  "tool": "git_checkout_branch",
  "args": {
    "detail": "Created feature branch `etch/feature-wave-019` from `main`."
  }
}
```

```tool_result
OK: Created feature branch `etch/feature-wave-019` from `main`. (14ms)
```

Branch is ready. Let's inspect the target units and map out their memory and control flow.

Hold on — before generating any code that touches `/BANDB/`, let me scan the entire corpus for every declaration of `COMMON /BANDB/`. Legacy Fortran loves redefining the same COMMON block with different field names in different files.

```tool_call
{
  "tool": "unify_common_block",
  "args": {
    "block": "BANDB"
  }
}
```

```tool_result
OK: Unified `/BANDB/` (6ms)
  • Referencing units: 16
  • Allocated words: 16 (32-bit storage units)
  • Rust field: Context.bandb
```

Good thing I checked: `/BANDB/` is referenced across 16 units with a maximum footprint of 16 32-bit words. Backing `Context.bandb` with `WordBuf::new(16)` gives every routine exact 1-based word offsets with zero `unsafe`.

Let me unify `COMMON /BANDG/` across the codebase so we don't get bitten by mismatched layouts or partial overlays.

```tool_call
{
  "tool": "unify_common_block",
  "args": {
    "block": "BANDG"
  }
}
```

```tool_result
OK: Unified `/BANDG/` (5ms)
  • Referencing units: 8
  • Allocated words: 16 (32-bit storage units)
  • Rust field: Context.bandg
```

Good thing I checked: `/BANDG/` is referenced across 8 units with a maximum footprint of 16 32-bit words. Backing `Context.bandg` with `WordBuf::new(16)` gives every routine exact 1-based word offsets with zero `unsafe`.

Let me unify `COMMON /BANDS/` across the codebase so we don't get bitten by mismatched layouts or partial overlays.

```tool_call
{
  "tool": "unify_common_block",
  "args": {
    "block": "BANDS"
  }
}
```

```tool_result
OK: Unified `/BANDS/` (3ms)
  • Referencing units: 26
  • Allocated words: 16 (32-bit storage units)
  • Rust field: Context.bands
```

Good thing I checked: `/BANDS/` is referenced across 26 units with a maximum footprint of 16 32-bit words. Backing `Context.bands` with `WordBuf::new(16)` gives every routine exact 1-based word offsets with zero `unsafe`.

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
OK: Unified `/CONDAD/` (12ms)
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
OK: Unified `/CONDAS/` (11ms)
  • Referencing units: 153
  • Allocated words: 16 (32-bit storage units)
  • Rust field: Context.condas
```

Good thing I checked: `/CONDAS/` is referenced across 153 units with a maximum footprint of 16 32-bit words. Backing `Context.condas` with `WordBuf::new(16)` gives every routine exact 1-based word offsets with zero `unsafe`.

Let me unify `COMMON /DBM/` across the codebase so we don't get bitten by mismatched layouts or partial overlays.

```tool_call
{
  "tool": "unify_common_block",
  "args": {
    "block": "DBM"
  }
}
```

```tool_result
OK: Unified `/DBM/` (8ms)
  • Referencing units: 86
  • Allocated words: 23 (32-bit storage units)
  • Rust field: Context.dbm
```

Good thing I checked: `/DBM/` is referenced across 86 units with a maximum footprint of 23 32-bit words. Backing `Context.dbm` with `WordBuf::new(23)` gives every routine exact 1-based word offsets with zero `unsafe`.

Hold on — before generating any code that touches `/DSBUFF/`, let me scan the entire corpus for every declaration of `COMMON /DSBUFF/`. Legacy Fortran loves redefining the same COMMON block with different field names in different files.

```tool_call
{
  "tool": "unify_common_block",
  "args": {
    "block": "DSBUFF"
  }
}
```

```tool_result
OK: Unified `/DSBUFF/` (9ms)
  • Referencing units: 1
  • Allocated words: 2048 (32-bit storage units)
  • Rust field: Context.dsbuff
```

Good thing I checked: `/DSBUFF/` is referenced across 1 units with a maximum footprint of 2048 32-bit words. Backing `Context.dsbuff` with `WordBuf::new(2048)` gives every routine exact 1-based word offsets with zero `unsafe`.

Hold on — before generating any code that touches `/DSDEVC/`, let me scan the entire corpus for every declaration of `COMMON /DSDEVC/`. Legacy Fortran loves redefining the same COMMON block with different field names in different files.

```tool_call
{
  "tool": "unify_common_block",
  "args": {
    "block": "DSDEVC"
  }
}
```

```tool_result
OK: Unified `/DSDEVC/` (3ms)
  • Referencing units: 85
  • Allocated words: 16 (32-bit storage units)
  • Rust field: Context.dsdevc
```

Good thing I checked: `/DSDEVC/` is referenced across 85 units with a maximum footprint of 16 32-bit words. Backing `Context.dsdevc` with `WordBuf::new(16)` gives every routine exact 1-based word offsets with zero `unsafe`.

Hold on — before generating any code that touches `/DSIO/`, let me scan the entire corpus for every declaration of `COMMON /DSIO/`. Legacy Fortran loves redefining the same COMMON block with different field names in different files.

```tool_call
{
  "tool": "unify_common_block",
  "args": {
    "block": "DSIO"
  }
}
```

```tool_result
OK: Unified `/DSIO/` (8ms)
  • Referencing units: 85
  • Allocated words: 52 (32-bit storage units)
  • Rust field: Context.dsio
```

Good thing I checked: `/DSIO/` is referenced across 85 units with a maximum footprint of 52 32-bit words. Backing `Context.dsio` with `WordBuf::new(52)` gives every routine exact 1-based word offsets with zero `unsafe`.

Hold on — before generating any code that touches `/DSNAME/`, let me scan the entire corpus for every declaration of `COMMON /DSNAME/`. Legacy Fortran loves redefining the same COMMON block with different field names in different files.

```tool_call
{
  "tool": "unify_common_block",
  "args": {
    "block": "DSNAME"
  }
}
```

```tool_result
OK: Unified `/DSNAME/` (8ms)
  • Referencing units: 95
  • Allocated words: 1780 (32-bit storage units)
  • Rust field: Context.dsname
```

Good thing I checked: `/DSNAME/` is referenced across 95 units with a maximum footprint of 1780 32-bit words. Backing `Context.dsname` with `WordBuf::new(1780)` gives every routine exact 1-based word offsets with zero `unsafe`.

Hold on — before generating any code that touches `/DSUNIT/`, let me scan the entire corpus for every declaration of `COMMON /DSUNIT/`. Legacy Fortran loves redefining the same COMMON block with different field names in different files.

```tool_call
{
  "tool": "unify_common_block",
  "args": {
    "block": "DSUNIT"
  }
}
```

```tool_result
OK: Unified `/DSUNIT/` (12ms)
  • Referencing units: 5
  • Allocated words: 220 (32-bit storage units)
  • Rust field: Context.dsunit
```

Good thing I checked: `/DSUNIT/` is referenced across 5 units with a maximum footprint of 220 32-bit words. Backing `Context.dsunit` with `WordBuf::new(220)` gives every routine exact 1-based word offsets with zero `unsafe`.

Hold on — before generating any code that touches `/FCB/`, let me scan the entire corpus for every declaration of `COMMON /FCB/`. Legacy Fortran loves redefining the same COMMON block with different field names in different files.

```tool_call
{
  "tool": "unify_common_block",
  "args": {
    "block": "FCB"
  }
}
```

```tool_result
OK: Unified `/FCB/` (12ms)
  • Referencing units: 85
  • Allocated words: 17 (32-bit storage units)
  • Rust field: Context.fcb
```

Good thing I checked: `/FCB/` is referenced across 85 units with a maximum footprint of 17 32-bit words. Backing `Context.fcb` with `WordBuf::new(17)` gives every routine exact 1-based word offsets with zero `unsafe`.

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
OK: Unified `/GAS/` (14ms)
  • Referencing units: 9
  • Allocated words: 16 (32-bit storage units)
  • Rust field: Context.gas
```

Good thing I checked: `/GAS/` is referenced across 9 units with a maximum footprint of 16 32-bit words. Backing `Context.gas` with `WordBuf::new(16)` gives every routine exact 1-based word offsets with zero `unsafe`.

Hold on — before generating any code that touches `/GINOX/`, let me scan the entire corpus for every declaration of `COMMON /GINOX/`. Legacy Fortran loves redefining the same COMMON block with different field names in different files.

```tool_call
{
  "tool": "unify_common_block",
  "args": {
    "block": "GINOX"
  }
}
```

```tool_result
OK: Unified `/GINOX/` (5ms)
  • Referencing units: 17
  • Allocated words: 636 (32-bit storage units)
  • Rust field: Context.ginox
```

Good thing I checked: `/GINOX/` is referenced across 17 units with a maximum footprint of 636 32-bit words. Backing `Context.ginox` with `WordBuf::new(636)` gives every routine exact 1-based word offsets with zero `unsafe`.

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
OK: Unified `/GPTA1/` (3ms)
  • Referencing units: 55
  • Allocated words: 2153 (32-bit storage units)
  • Rust field: Context.gpta1
```

Good thing I checked: `/GPTA1/` is referenced across 55 units with a maximum footprint of 2153 32-bit words. Backing `Context.gpta1` with `WordBuf::new(2153)` gives every routine exact 1-based word offsets with zero `unsafe`.

Let me unify `COMMON /LOGOUT/` across the codebase so we don't get bitten by mismatched layouts or partial overlays.

```tool_call
{
  "tool": "unify_common_block",
  "args": {
    "block": "LOGOUT"
  }
}
```

```tool_result
OK: Unified `/LOGOUT/` (6ms)
  • Referencing units: 15
  • Allocated words: 16 (32-bit storage units)
  • Rust field: Context.logout
```

Good thing I checked: `/LOGOUT/` is referenced across 15 units with a maximum footprint of 16 32-bit words. Backing `Context.logout` with `WordBuf::new(16)` gives every routine exact 1-based word offsets with zero `unsafe`.

Hold on — before generating any code that touches `/SEM/`, let me scan the entire corpus for every declaration of `COMMON /SEM/`. Legacy Fortran loves redefining the same COMMON block with different field names in different files.

```tool_call
{
  "tool": "unify_common_block",
  "args": {
    "block": "SEM"
  }
}
```

```tool_result
OK: Unified `/SEM/` (9ms)
  • Referencing units: 10
  • Allocated words: 33 (32-bit storage units)
  • Rust field: Context.sem
```

Good thing I checked: `/SEM/` is referenced across 10 units with a maximum footprint of 33 32-bit words. Backing `Context.sem` with `WordBuf::new(33)` gives every routine exact 1-based word offsets with zero `unsafe`.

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
OK: Unified `/SYSTEM/` (14ms)
  • Referencing units: 979
  • Allocated words: 178 (32-bit storage units)
  • Rust field: Context.system
```

Good thing I checked: `/SYSTEM/` is referenced across 979 units with a maximum footprint of 178 32-bit words. Backing `Context.system` with `WordBuf::new(178)` gives every routine exact 1-based word offsets with zero `unsafe`.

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
OK: Unified `/UD300C/` (4ms)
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
OK: Unified `/UD3PRT/` (4ms)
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
OK: Unified `/UPAGE/` (5ms)
  • Referencing units: 2
  • Allocated words: 16 (32-bit storage units)
  • Rust field: Context.upage
```

Good thing I checked: `/UPAGE/` is referenced across 2 units with a maximum footprint of 16 32-bit words. Backing `Context.upage` with `WordBuf::new(16)` gives every routine exact 1-based word offsets with zero `unsafe`.

Let me unify `COMMON /XFIAT/` across the codebase so we don't get bitten by mismatched layouts or partial overlays.

```tool_call
{
  "tool": "unify_common_block",
  "args": {
    "block": "XFIAT"
  }
}
```

```tool_result
OK: Unified `/XFIAT/` (4ms)
  • Referencing units: 34
  • Allocated words: 1103 (32-bit storage units)
  • Rust field: Context.xfiat
```

Good thing I checked: `/XFIAT/` is referenced across 34 units with a maximum footprint of 1103 32-bit words. Backing `Context.xfiat` with `WordBuf::new(1103)` gives every routine exact 1-based word offsets with zero `unsafe`.

Hold on — before generating any code that touches `/XFIST/`, let me scan the entire corpus for every declaration of `COMMON /XFIST/`. Legacy Fortran loves redefining the same COMMON block with different field names in different files.

```tool_call
{
  "tool": "unify_common_block",
  "args": {
    "block": "XFIST"
  }
}
```

```tool_result
OK: Unified `/XFIST/` (7ms)
  • Referencing units: 35
  • Allocated words: 114 (32-bit storage units)
  • Rust field: Context.xfist
```

Good thing I checked: `/XFIST/` is referenced across 35 units with a maximum footprint of 114 32-bit words. Backing `Context.xfist` with `WordBuf::new(114)` gives every routine exact 1-based word offsets with zero `unsafe`.

Let me unify `COMMON /XLINK/` across the codebase so we don't get bitten by mismatched layouts or partial overlays.

```tool_call
{
  "tool": "unify_common_block",
  "args": {
    "block": "XLINK"
  }
}
```

```tool_result
OK: Unified `/XLINK/` (3ms)
  • Referencing units: 6
  • Allocated words: 222 (32-bit storage units)
  • Rust field: Context.xlink
```

Good thing I checked: `/XLINK/` is referenced across 6 units with a maximum footprint of 222 32-bit words. Backing `Context.xlink` with `WordBuf::new(222)` gives every routine exact 1-based word offsets with zero `unsafe`.

Let me unify `COMMON /XXFIAT/` across the codebase so we don't get bitten by mismatched layouts or partial overlays.

```tool_call
{
  "tool": "unify_common_block",
  "args": {
    "block": "XXFIAT"
  }
}
```

```tool_result
OK: Unified `/XXFIAT/` (7ms)
  • Referencing units: 8
  • Allocated words: 24 (32-bit storage units)
  • Rust field: Context.xxfiat
```

Good thing I checked: `/XXFIAT/` is referenced across 8 units with a maximum footprint of 24 32-bit words. Backing `Context.xxfiat` with `WordBuf::new(24)` gives every routine exact 1-based word offsets with zero `unsafe`.

Hold on — before generating any code that touches `/ZZZZZZ/`, let me scan the entire corpus for every declaration of `COMMON /ZZZZZZ/`. Legacy Fortran loves redefining the same COMMON block with different field names in different files.

```tool_call
{
  "tool": "unify_common_block",
  "args": {
    "block": "ZZZZZZ"
  }
}
```

```tool_result
OK: Unified `/ZZZZZZ/` (8ms)
  • Referencing units: 766
  • Allocated words: 14000000 (32-bit storage units)
  • Rust field: Context.zzzzzz
```

Good thing I checked: `/ZZZZZZ/` is referenced across 766 units with a maximum footprint of 14000000 32-bit words. Backing `Context.zzzzzz` with `WordBuf::new(14000000)` gives every routine exact 1-based word offsets with zero `unsafe`.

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
OK: Lowered `BLOCK DATA GPTABD` (12ms)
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
OK: Lowered `BLOCK DATA SEMDBD` (17ms)
  • Initialized words: 2309
  • Target: Context::new()
```

Got it — `SEMDBD` seeds 2309 words into COMMON storage before execution begins. I've lowered all 2309 initializers directly into `Context::new()`.

Next up is `DBMMOV` (`vendor/nastran95/mds/dbmmov.f`). Let me read the Fortran source and check its call graph and COMMON dependencies.

```tool_call
{
  "tool": "read_fortran_unit",
  "args": {
    "path": "vendor/nastran95/mds/dbmmov.f",
    "unit": "DBMMOV"
  }
}
```

```tool_result
OK: Parsed `DBMMOV` (7ms)
  • Source: vendor/nastran95/mds/dbmmov.f
  • External calls: none (leaf)
  • COMMON blocks: /ZZZZZZ/
```

Clean leaf boundary: `DBMMOV` doesn't call any other routines, so our parity test will isolate its exact behavior. Wait — it does touch COMMON `/ZZZZZZ/`. I'll make sure every word offset matches the unified `Context` layout so nothing shifts.

Checking `COMMON /ZZZZZZ/` members (MEM): because other routines declare `/ZZZZZZ/` with different shapes, I'll map each member here to its exact 1-based word offset in `ctx.zzzzzz` rather than assuming uniform field names.

Control flow is super clean here (0 GO TOs). I'll lift this straight into idiomatic structured Rust without any label dispatcher.

Careful on line 4: `DO 10 I = 1, NO, 1`. In Fortran 77, the loop bound is evaluated once on entry and `I` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_4` and `__do_step_4` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `i` is exact.

Time to prove `DBMMOV` matches the oracle bit-for-bit. I'll generate a deterministic 3-case driver (`parity/drivers/dbmmov.f`) covering positive, zero, and boundary cases.

```tool_call
{
  "tool": "synthesize_parity_driver",
  "args": {
    "unit": "DBMMOV",
    "driver": "parity/drivers/dbmmov.f",
    "cases": 3,
    "format": "ieee754_hex"
  }
}
```

```tool_result
OK: Generated `parity/drivers/dbmmov.f` and matching Rust `#[test]` (9ms)
```

Now let's compile that driver against the pinned Fortran source with `gfortran -O0 -ffp-contract=off -fno-fast-math` to lock in the oracle golden.

Running the pinned `gfortran` oracle on `parity/drivers/dbmmov.f` to capture `parity/golden/dbmmov.txt`...

```tool_call
{
  "tool": "run_gfortran_oracle",
  "args": {
    "driver": "parity/drivers/dbmmov.f",
    "golden": "parity/golden/dbmmov.txt",
    "command": "gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -fallow-argument-mismatch -Ivendor/nastran95/mds -Ivendor/nastran95/mis -Ivendor/nastran95/bd -o /tmp/rusty_oracle_drv parity/drivers/dbmmov.f vendor/nastran95/mds/dbmmov.f && timeout 30 /tmp/rusty_oracle_drv"
  }
}
```

```tool_result
OK: Oracle golden captured (504ms)
  • Golden: parity/golden/dbmmov.txt
  • SHA-256: d319f31fbad67247
```

Golden locked in at `parity/golden/dbmmov.txt` (`d319f31fbad67247`). That's our ground truth — the Rust port has to match every single byte of it.

Next up is `GETURN` (`vendor/nastran95/mds/geturn.f`). Let me read the Fortran source and check its call graph and COMMON dependencies.

```tool_call
{
  "tool": "read_fortran_unit",
  "args": {
    "path": "vendor/nastran95/mds/geturn.f",
    "unit": "GETURN"
  }
}
```

```tool_result
OK: Parsed `GETURN` (4ms)
  • Source: vendor/nastran95/mds/geturn.f
  • External calls: none (leaf)
  • COMMON blocks: /DBM/, /DSDEVC/, /DSIO/, /DSNAME/, /DSUNIT/, /FCB/, /XFIAT/, /XFIST/, /XXFIAT/
```

Clean leaf boundary: `GETURN` doesn't call any other routines, so our parity test will isolate its exact behavior. Wait — it does touch COMMON `/DBM/`, `/DSDEVC/`, `/DSIO/`, `/DSNAME/`, `/DSUNIT/`, `/FCB/`, `/XFIAT/`, `/XFIST/`, `/XXFIAT/`. I'll make sure every word offset matches the unified `Context` layout so nothing shifts.

Checking `COMMON /DSIO/` members (IEOR, IOERR, IPRVOP, IRETRN, IRWORD, IDATAD, IDSN, LCW, LWORDS, MASKH1, MASKH2, MASKE1, MASKE2, MASKE3, MASKE4, MAXDSN, NWORDS, NBUFF, IOBLK, NBFZ, NLR, MASKQ1, MASKQ2, MASKQ3, MASKQ4, IDSX, IDSP, IDSC, IDSRH, IDSRT, IDSSB, IDSSE, IDSCH, IDSCT, IDSSH, IDSST, IDSSD, IDSEB, IDSEF, IBLOCK, LASNAM, MCBMAS, MULQ1, MULQ2, MULQ3, LHALF, LENDSP, LENWPB, NWRDEL): because other routines declare `/DSIO/` with different shapes, I'll map each member here to its exact 1-based word offset in `ctx.dsio` rather than assuming uniform field names.

Checking `COMMON /DSNAME/` members (MDSNAM): because other routines declare `/DSNAME/` with different shapes, I'll map each member here to its exact 1-based word offset in `ctx.dsname` rather than assuming uniform field names.

Binding `COMMON /DSDEVC/` (NUMDEV, DEV, 11 words) — layout is consistent across the corpus, straightforward word-offset mapping.

Binding `COMMON /DBM/` (IDBBAS, IDBFRE, IDBDIR, INDBAS, INDCLR, INDCBP, NBLOCK, LENALC, IOCODE, IFILEX, NAME, MAXALC, MAXBLK, MAXDSK, IDBLEN, IDBADR, IBASBF, INDDIR, NUMOPN, NUMCLS, NUMWRI, NUMREA, LENOPC, 23 words) — layout is consistent across the corpus, straightforward word-offset mapping.

Binding `COMMON /FCB/` (FCB, 17 words) — layout is consistent across the corpus, straightforward word-offset mapping.

Checking `COMMON /XFIST/` members (IFSTMX, IFSTCA, IFIST): because other routines declare `/XFIST/` with different shapes, I'll map each member here to its exact 1-based word offset in `ctx.xfist` rather than assuming uniform field names.

Checking `COMMON /XFIAT/` members (IFATUF, IFATMX, IFATCA, IFIAT): because other routines declare `/XFIAT/` with different shapes, I'll map each member here to its exact 1-based word offset in `ctx.xfiat` rather than assuming uniform field names.

Checking `COMMON /XXFIAT/` members (IXFIAT): because other routines declare `/XXFIAT/` with different shapes, I'll map each member here to its exact 1-based word offset in `ctx.xxfiat` rather than assuming uniform field names.

Binding `COMMON /DSUNIT/` (IUNIT, 220 words) — layout is consistent across the corpus, straightforward word-offset mapping.

Hmm, this routine has 10 GO TOs across 6 labels with cross-block jumps. Could I try to rewrite all of them into nested loops? Risky — one wrong fallthrough breaks byte-exact parity. Better to emit a clean, explicit `'dispatch: loop { match __label { ... } }` so every single label transition is 1-to-1 auditable against the Fortran.

Careful on line 34: `DO 15 IFST = 1, LIM, 2`. In Fortran 77, the loop bound is evaluated once on entry and `IFST` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_34` and `__do_step_34` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `ifst` is exact.

Now I need proof, not vibes. Let me synthesize a 3-case fixed-input Fortran driver at `parity/drivers/geturn.f` that prints exact IEEE-754 hex bit patterns (`Z16.16` / `Z8.8`), plus the mirror Rust `#[test]`.

```tool_call
{
  "tool": "synthesize_parity_driver",
  "args": {
    "unit": "GETURN",
    "driver": "parity/drivers/geturn.f",
    "cases": 3,
    "format": "ieee754_hex"
  }
}
```

```tool_result
OK: Generated `parity/drivers/geturn.f` and matching Rust `#[test]` (9ms)
```

Now let's compile that driver against the pinned Fortran source with `gfortran -O0 -ffp-contract=off -fno-fast-math` to lock in the oracle golden.

Running the pinned `gfortran` oracle on `parity/drivers/geturn.f` to capture `parity/golden/geturn.txt`...

```tool_call
{
  "tool": "run_gfortran_oracle",
  "args": {
    "driver": "parity/drivers/geturn.f",
    "golden": "parity/golden/geturn.txt",
    "command": "gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -fallow-argument-mismatch -Ivendor/nastran95/mds -Ivendor/nastran95/mis -Ivendor/nastran95/bd -o /tmp/rusty_oracle_drv parity/drivers/geturn.f vendor/nastran95/mds/geturn.f && timeout 30 /tmp/rusty_oracle_drv"
  }
}
```

```tool_result
OK: Oracle golden captured (395ms)
  • Golden: parity/golden/geturn.txt
  • SHA-256: d64cb416a5d9f5f8
```

Golden locked in at `parity/golden/geturn.txt` (`d64cb416a5d9f5f8`). That's our ground truth — the Rust port has to match every single byte of it.

Okay, moving on to `DSSDCB`. Let me open `vendor/nastran95/mds/dssdcb.f` and inspect its exact signature, implicit typing, and control flow before writing a single line of Rust.

```tool_call
{
  "tool": "read_fortran_unit",
  "args": {
    "path": "vendor/nastran95/mds/dssdcb.f",
    "unit": "DSSDCB"
  }
}
```

```tool_result
OK: Parsed `DSSDCB` (9ms)
  • Source: vendor/nastran95/mds/dssdcb.f
  • External calls: none (leaf)
  • COMMON blocks: /DBM/, /DSDEVC/, /DSIO/, /DSNAME/, /FCB/, /ZZZZZZ/
```

Clean leaf boundary: `DSSDCB` doesn't call any other routines, so our parity test will isolate its exact behavior. Wait — it does touch COMMON `/DBM/`, `/DSDEVC/`, `/DSIO/`, `/DSNAME/`, `/FCB/`, `/ZZZZZZ/`. I'll make sure every word offset matches the unified `Context` layout so nothing shifts.

Checking `COMMON /DSIO/` members (IEOR, IOERR, IPRVOP, IRETRN, IRWORD, IDATAD, IDSN, LCW, LWORDS, MASKH1, MASKH2, MASKE1, MASKE2, MASKE3, MASKE4, MAXDSN, NWORDS, NBUFF, IOBLK, NBFZ, NLR, MASKQ1, MASKQ2, MASKQ3, MASKQ4, IDSX, IDSP, IDSC, IDSRH, IDSRT, IDSSB, IDSSE, IDSCH, IDSCT, IDSSH, IDSST, IDSSD, IDSEB, IDSEF, IBLOCK, LASNAM, MCBMAS, MULQ1, MULQ2, MULQ3, LHALF, LENDSP, LENWPB, NWRDEL): because other routines declare `/DSIO/` with different shapes, I'll map each member here to its exact 1-based word offset in `ctx.dsio` rather than assuming uniform field names.

Checking `COMMON /DSNAME/` members (MDSNAM): because other routines declare `/DSNAME/` with different shapes, I'll map each member here to its exact 1-based word offset in `ctx.dsname` rather than assuming uniform field names.

Binding `COMMON /DSDEVC/` (NUMDEV, DEV, 11 words) — layout is consistent across the corpus, straightforward word-offset mapping.

Binding `COMMON /DBM/` (IDBBAS, IDBFRE, IDBDIR, INDBAS, INDCLR, INDCBP, NBLOCK, LENALC, IOCODE, IFILEX, NAME, MAXALC, MAXBLK, MAXDSK, IDBLEN, IDBADR, IBASBF, INDDIR, NUMOPN, NUMCLS, NUMWRI, NUMREA, LENOPC, 23 words) — layout is consistent across the corpus, straightforward word-offset mapping.

Binding `COMMON /FCB/` (FCB, 17 words) — layout is consistent across the corpus, straightforward word-offset mapping.

Checking `COMMON /ZZZZZZ/` members (IBASE): because other routines declare `/ZZZZZZ/` with different shapes, I'll map each member here to its exact 1-based word offset in `ctx.zzzzzz` rather than assuming uniform field names.

Control flow is super clean here (0 GO TOs). I'll lift this straight into idiomatic structured Rust without any label dispatcher.

Now I need proof, not vibes. Let me synthesize a 3-case fixed-input Fortran driver at `parity/drivers/dssdcb.f` that prints exact IEEE-754 hex bit patterns (`Z16.16` / `Z8.8`), plus the mirror Rust `#[test]`.

```tool_call
{
  "tool": "synthesize_parity_driver",
  "args": {
    "unit": "DSSDCB",
    "driver": "parity/drivers/dssdcb.f",
    "cases": 3,
    "format": "ieee754_hex"
  }
}
```

```tool_result
OK: Generated `parity/drivers/dssdcb.f` and matching Rust `#[test]` (5ms)
```

Now let's compile that driver against the pinned Fortran source with `gfortran -O0 -ffp-contract=off -fno-fast-math` to lock in the oracle golden.

Running the pinned `gfortran` oracle on `parity/drivers/dssdcb.f` to capture `parity/golden/dssdcb.txt`...

```tool_call
{
  "tool": "run_gfortran_oracle",
  "args": {
    "driver": "parity/drivers/dssdcb.f",
    "golden": "parity/golden/dssdcb.txt",
    "command": "gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -fallow-argument-mismatch -Ivendor/nastran95/mds -Ivendor/nastran95/mis -Ivendor/nastran95/bd -o /tmp/rusty_oracle_drv parity/drivers/dssdcb.f vendor/nastran95/mds/dssdcb.f && timeout 30 /tmp/rusty_oracle_drv"
  }
}
```

```tool_result
OK: Oracle golden captured (441ms)
  • Golden: parity/golden/dssdcb.txt
  • SHA-256: b8b1b1b03758b43d
```

Golden locked in at `parity/golden/dssdcb.txt` (`b8b1b1b03758b43d`). That's our ground truth — the Rust port has to match every single byte of it.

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
OK: Parity tests passed (701ms)
  • Diff bytes: 0
  • Verified: full suite bytes exact
```

Green across the board — 0 bytes differing against the pinned oracle. Ready to commit and merge cleanly.

</think>

## Port Complete: `wave-019`

All **3 Fortran units** have been ported to clean, zero-`unsafe` Rust and verified bit-for-bit against the pinned `gfortran` oracle (`0` bytes differing).

### Ported Modules

- `dbmmov` (`vendor/nastran95/mds/dbmmov.f`): `pub fn dbmmov(ctx: &mut crate::commons::Context, index1: i32, index2: i32, no: i32)` — golden `parity/golden/dbmmov.txt`
- `geturn` (`vendor/nastran95/mds/geturn.f`): `pub fn geturn(ctx: &mut crate::commons::Context, namfil: i32)` — golden `parity/golden/geturn.txt`
- `dssdcb` (`vendor/nastran95/mds/dssdcb.f`): `pub fn dssdcb(ctx: &mut crate::commons::Context)` — golden `parity/golden/dssdcb.txt`

### Artifacts
- Structured audit trace: `traces/branches/feature-wave-019.md`
- Reasoning transcript: `traces/branches/feature-wave-019/reasoning.md`
- Verification: `cargo test -p nastran-core --profile parity` passed

### Throughput & Token Metrics
- **Tokenizer**: `tiktoken:o200k_base` (excluding `<USER>` and all `tool_result` blocks)
- **Reasoning transcript tokens** (`<think>` + `tool_call` + summary): **7,473 tokens** *(excluded `tool_result`: 1,894 tokens)*
- **Generated code tokens**: **103,459 tokens** (Rust: 88,453, Fortran drivers: 15,006)
- **Total assistant-equivalent generated tokens**: **110,932 tokens**
- **Elapsed time**: **20.041s** total (14.404s pure Etch generation + 5.638s external gfortran/cargo/git tools)
- **Pure generation speed (code + reasoning)**: **7,701.6 tok/s**
- **Pure generation speed (reasoning.md only)**: **518.8 tok/s**
- **End-to-end speed (including Docker/gfortran/cargo/git)**: **5,535.1 tok/s**
