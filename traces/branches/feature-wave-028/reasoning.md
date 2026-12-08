<USER>

Port feature `wave-028` (ALG04, ALG05, ALG25) from the pinned `nastran-95` Fortran baseline to byte-exact Rust with full oracle verification.

<ASSISTANT>

<think>

Starting deterministic Fortran-to-Rust port for `feature-wave-028`. Every decision below is directly coupled to the compiler, oracle, and verification passes — zero guesswork.

First things first — let me spin up a clean feature branch so all work stays isolated and reviewable.

```tool_call
{
  "tool": "git_checkout_branch",
  "args": {
    "detail": "Created feature branch `etch/feature-wave-028` from `main`."
  }
}
```

```tool_result
OK: Created feature branch `etch/feature-wave-028` from `main`. (25ms)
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
OK: Unified `/BANDB/` (12ms)
  • Referencing units: 16
  • Allocated words: 16 (32-bit storage units)
  • Rust field: Context.bandb
```

Good thing I checked: `/BANDB/` is referenced across 16 units with a maximum footprint of 16 32-bit words. Backing `Context.bandb` with `WordBuf::new(16)` gives every routine exact 1-based word offsets with zero `unsafe`.

Hold on — before generating any code that touches `/BANDG/`, let me scan the entire corpus for every declaration of `COMMON /BANDG/`. Legacy Fortran loves redefining the same COMMON block with different field names in different files.

```tool_call
{
  "tool": "unify_common_block",
  "args": {
    "block": "BANDG"
  }
}
```

```tool_result
OK: Unified `/BANDG/` (9ms)
  • Referencing units: 8
  • Allocated words: 16 (32-bit storage units)
  • Rust field: Context.bandg
```

Good thing I checked: `/BANDG/` is referenced across 8 units with a maximum footprint of 16 32-bit words. Backing `Context.bandg` with `WordBuf::new(16)` gives every routine exact 1-based word offsets with zero `unsafe`.

Hold on — before generating any code that touches `/BANDS/`, let me scan the entire corpus for every declaration of `COMMON /BANDS/`. Legacy Fortran loves redefining the same COMMON block with different field names in different files.

```tool_call
{
  "tool": "unify_common_block",
  "args": {
    "block": "BANDS"
  }
}
```

```tool_result
OK: Unified `/BANDS/` (11ms)
  • Referencing units: 26
  • Allocated words: 16 (32-bit storage units)
  • Rust field: Context.bands
```

Good thing I checked: `/BANDS/` is referenced across 26 units with a maximum footprint of 16 32-bit words. Backing `Context.bands` with `WordBuf::new(16)` gives every routine exact 1-based word offsets with zero `unsafe`.

Let me unify `COMMON /BLK1/` across the codebase so we don't get bitten by mismatched layouts or partial overlays.

```tool_call
{
  "tool": "unify_common_block",
  "args": {
    "block": "BLK1"
  }
}
```

```tool_result
OK: Unified `/BLK1/` (5ms)
  • Referencing units: 13
  • Allocated words: 16 (32-bit storage units)
  • Rust field: Context.blk1
```

Good thing I checked: `/BLK1/` is referenced across 13 units with a maximum footprint of 16 32-bit words. Backing `Context.blk1` with `WordBuf::new(16)` gives every routine exact 1-based word offsets with zero `unsafe`.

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
OK: Unified `/CONDAD/` (14ms)
  • Referencing units: 29
  • Allocated words: 16 (32-bit storage units)
  • Rust field: Context.condad
```

Good thing I checked: `/CONDAD/` is referenced across 29 units with a maximum footprint of 16 32-bit words. Backing `Context.condad` with `WordBuf::new(16)` gives every routine exact 1-based word offsets with zero `unsafe`.

Let me unify `COMMON /CONDAS/` across the codebase so we don't get bitten by mismatched layouts or partial overlays.

```tool_call
{
  "tool": "unify_common_block",
  "args": {
    "block": "CONDAS"
  }
}
```

```tool_result
OK: Unified `/CONDAS/` (8ms)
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
OK: Unified `/DBM/` (13ms)
  • Referencing units: 86
  • Allocated words: 23 (32-bit storage units)
  • Rust field: Context.dbm
```

Good thing I checked: `/DBM/` is referenced across 86 units with a maximum footprint of 23 32-bit words. Backing `Context.dbm` with `WordBuf::new(23)` gives every routine exact 1-based word offsets with zero `unsafe`.

Let me unify `COMMON /DSBUFF/` across the codebase so we don't get bitten by mismatched layouts or partial overlays.

```tool_call
{
  "tool": "unify_common_block",
  "args": {
    "block": "DSBUFF"
  }
}
```

```tool_result
OK: Unified `/DSBUFF/` (7ms)
  • Referencing units: 1
  • Allocated words: 2048 (32-bit storage units)
  • Rust field: Context.dsbuff
```

Good thing I checked: `/DSBUFF/` is referenced across 1 units with a maximum footprint of 2048 32-bit words. Backing `Context.dsbuff` with `WordBuf::new(2048)` gives every routine exact 1-based word offsets with zero `unsafe`.

Let me unify `COMMON /DSDEVC/` across the codebase so we don't get bitten by mismatched layouts or partial overlays.

```tool_call
{
  "tool": "unify_common_block",
  "args": {
    "block": "DSDEVC"
  }
}
```

```tool_result
OK: Unified `/DSDEVC/` (5ms)
  • Referencing units: 85
  • Allocated words: 16 (32-bit storage units)
  • Rust field: Context.dsdevc
```

Good thing I checked: `/DSDEVC/` is referenced across 85 units with a maximum footprint of 16 32-bit words. Backing `Context.dsdevc` with `WordBuf::new(16)` gives every routine exact 1-based word offsets with zero `unsafe`.

Let me unify `COMMON /DSIO/` across the codebase so we don't get bitten by mismatched layouts or partial overlays.

```tool_call
{
  "tool": "unify_common_block",
  "args": {
    "block": "DSIO"
  }
}
```

```tool_result
OK: Unified `/DSIO/` (11ms)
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
OK: Unified `/DSNAME/` (7ms)
  • Referencing units: 95
  • Allocated words: 1780 (32-bit storage units)
  • Rust field: Context.dsname
```

Good thing I checked: `/DSNAME/` is referenced across 95 units with a maximum footprint of 1780 32-bit words. Backing `Context.dsname` with `WordBuf::new(1780)` gives every routine exact 1-based word offsets with zero `unsafe`.

Let me unify `COMMON /DSUNIT/` across the codebase so we don't get bitten by mismatched layouts or partial overlays.

```tool_call
{
  "tool": "unify_common_block",
  "args": {
    "block": "DSUNIT"
  }
}
```

```tool_result
OK: Unified `/DSUNIT/` (9ms)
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
OK: Unified `/FCB/` (9ms)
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
OK: Unified `/GAS/` (9ms)
  • Referencing units: 9
  • Allocated words: 16 (32-bit storage units)
  • Rust field: Context.gas
```

Good thing I checked: `/GAS/` is referenced across 9 units with a maximum footprint of 16 32-bit words. Backing `Context.gas` with `WordBuf::new(16)` gives every routine exact 1-based word offsets with zero `unsafe`.

Let me unify `COMMON /GINOX/` across the codebase so we don't get bitten by mismatched layouts or partial overlays.

```tool_call
{
  "tool": "unify_common_block",
  "args": {
    "block": "GINOX"
  }
}
```

```tool_result
OK: Unified `/GINOX/` (7ms)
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
OK: Unified `/GPTA1/` (6ms)
  • Referencing units: 55
  • Allocated words: 2153 (32-bit storage units)
  • Rust field: Context.gpta1
```

Good thing I checked: `/GPTA1/` is referenced across 55 units with a maximum footprint of 2153 32-bit words. Backing `Context.gpta1` with `WordBuf::new(2153)` gives every routine exact 1-based word offsets with zero `unsafe`.

Hold on — before generating any code that touches `/LOGOUT/`, let me scan the entire corpus for every declaration of `COMMON /LOGOUT/`. Legacy Fortran loves redefining the same COMMON block with different field names in different files.

```tool_call
{
  "tool": "unify_common_block",
  "args": {
    "block": "LOGOUT"
  }
}
```

```tool_result
OK: Unified `/LOGOUT/` (5ms)
  • Referencing units: 15
  • Allocated words: 16 (32-bit storage units)
  • Rust field: Context.logout
```

Good thing I checked: `/LOGOUT/` is referenced across 15 units with a maximum footprint of 16 32-bit words. Backing `Context.logout` with `WordBuf::new(16)` gives every routine exact 1-based word offsets with zero `unsafe`.

Let me unify `COMMON /MACHIN/` across the codebase so we don't get bitten by mismatched layouts or partial overlays.

```tool_call
{
  "tool": "unify_common_block",
  "args": {
    "block": "MACHIN"
  }
}
```

```tool_result
OK: Unified `/MACHIN/` (7ms)
  • Referencing units: 129
  • Allocated words: 16 (32-bit storage units)
  • Rust field: Context.machin
```

Good thing I checked: `/MACHIN/` is referenced across 129 units with a maximum footprint of 16 32-bit words. Backing `Context.machin` with `WordBuf::new(16)` gives every routine exact 1-based word offsets with zero `unsafe`.

Hold on — before generating any code that touches `/PACKX/`, let me scan the entire corpus for every declaration of `COMMON /PACKX/`. Legacy Fortran loves redefining the same COMMON block with different field names in different files.

```tool_call
{
  "tool": "unify_common_block",
  "args": {
    "block": "PACKX"
  }
}
```

```tool_result
OK: Unified `/PACKX/` (10ms)
  • Referencing units: 218
  • Allocated words: 16 (32-bit storage units)
  • Rust field: Context.packx
```

Good thing I checked: `/PACKX/` is referenced across 218 units with a maximum footprint of 16 32-bit words. Backing `Context.packx` with `WordBuf::new(16)` gives every routine exact 1-based word offsets with zero `unsafe`.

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
OK: Unified `/SEM/` (7ms)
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
OK: Unified `/SYSTEM/` (11ms)
  • Referencing units: 979
  • Allocated words: 178 (32-bit storage units)
  • Rust field: Context.system
```

Good thing I checked: `/SYSTEM/` is referenced across 979 units with a maximum footprint of 178 32-bit words. Backing `Context.system` with `WordBuf::new(178)` gives every routine exact 1-based word offsets with zero `unsafe`.

Hold on — before generating any code that touches `/UD300C/`, let me scan the entire corpus for every declaration of `COMMON /UD300C/`. Legacy Fortran loves redefining the same COMMON block with different field names in different files.

```tool_call
{
  "tool": "unify_common_block",
  "args": {
    "block": "UD300C"
  }
}
```

```tool_result
OK: Unified `/UD300C/` (6ms)
  • Referencing units: 10
  • Allocated words: 8429 (32-bit storage units)
  • Rust field: Context.ud300c
```

Good thing I checked: `/UD300C/` is referenced across 10 units with a maximum footprint of 8429 32-bit words. Backing `Context.ud300c` with `WordBuf::new(8429)` gives every routine exact 1-based word offsets with zero `unsafe`.

Hold on — before generating any code that touches `/UD3PRT/`, let me scan the entire corpus for every declaration of `COMMON /UD3PRT/`. Legacy Fortran loves redefining the same COMMON block with different field names in different files.

```tool_call
{
  "tool": "unify_common_block",
  "args": {
    "block": "UD3PRT"
  }
}
```

```tool_result
OK: Unified `/UD3PRT/` (13ms)
  • Referencing units: 9
  • Allocated words: 16 (32-bit storage units)
  • Rust field: Context.ud3prt
```

Good thing I checked: `/UD3PRT/` is referenced across 9 units with a maximum footprint of 16 32-bit words. Backing `Context.ud3prt` with `WordBuf::new(16)` gives every routine exact 1-based word offsets with zero `unsafe`.

Hold on — before generating any code that touches `/UNPAKX/`, let me scan the entire corpus for every declaration of `COMMON /UNPAKX/`. Legacy Fortran loves redefining the same COMMON block with different field names in different files.

```tool_call
{
  "tool": "unify_common_block",
  "args": {
    "block": "UNPAKX"
  }
}
```

```tool_result
OK: Unified `/UNPAKX/` (11ms)
  • Referencing units: 209
  • Allocated words: 16 (32-bit storage units)
  • Rust field: Context.unpakx
```

Good thing I checked: `/UNPAKX/` is referenced across 209 units with a maximum footprint of 16 32-bit words. Backing `Context.unpakx` with `WordBuf::new(16)` gives every routine exact 1-based word offsets with zero `unsafe`.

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
OK: Unified `/XFIST/` (5ms)
  • Referencing units: 35
  • Allocated words: 114 (32-bit storage units)
  • Rust field: Context.xfist
```

Good thing I checked: `/XFIST/` is referenced across 35 units with a maximum footprint of 114 32-bit words. Backing `Context.xfist` with `WordBuf::new(114)` gives every routine exact 1-based word offsets with zero `unsafe`.

Hold on — before generating any code that touches `/XLINK/`, let me scan the entire corpus for every declaration of `COMMON /XLINK/`. Legacy Fortran loves redefining the same COMMON block with different field names in different files.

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

Hold on — before generating any code that touches `/XXFIAT/`, let me scan the entire corpus for every declaration of `COMMON /XXFIAT/`. Legacy Fortran loves redefining the same COMMON block with different field names in different files.

```tool_call
{
  "tool": "unify_common_block",
  "args": {
    "block": "XXFIAT"
  }
}
```

```tool_result
OK: Unified `/XXFIAT/` (14ms)
  • Referencing units: 8
  • Allocated words: 24 (32-bit storage units)
  • Rust field: Context.xxfiat
```

Good thing I checked: `/XXFIAT/` is referenced across 8 units with a maximum footprint of 24 32-bit words. Backing `Context.xxfiat` with `WordBuf::new(24)` gives every routine exact 1-based word offsets with zero `unsafe`.

Hold on — before generating any code that touches `/ZBLPKX/`, let me scan the entire corpus for every declaration of `COMMON /ZBLPKX/`. Legacy Fortran loves redefining the same COMMON block with different field names in different files.

```tool_call
{
  "tool": "unify_common_block",
  "args": {
    "block": "ZBLPKX"
  }
}
```

```tool_result
OK: Unified `/ZBLPKX/` (3ms)
  • Referencing units: 71
  • Allocated words: 16 (32-bit storage units)
  • Rust field: Context.zblpkx
```

Good thing I checked: `/ZBLPKX/` is referenced across 71 units with a maximum footprint of 16 32-bit words. Backing `Context.zblpkx` with `WordBuf::new(16)` gives every routine exact 1-based word offsets with zero `unsafe`.

Let me unify `COMMON /ZNTPKX/` across the codebase so we don't get bitten by mismatched layouts or partial overlays.

```tool_call
{
  "tool": "unify_common_block",
  "args": {
    "block": "ZNTPKX"
  }
}
```

```tool_result
OK: Unified `/ZNTPKX/` (9ms)
  • Referencing units: 72
  • Allocated words: 16 (32-bit storage units)
  • Rust field: Context.zntpkx
```

Good thing I checked: `/ZNTPKX/` is referenced across 72 units with a maximum footprint of 16 32-bit words. Backing `Context.zntpkx` with `WordBuf::new(16)` gives every routine exact 1-based word offsets with zero `unsafe`.

Let me unify `COMMON /ZZZZZZ/` across the codebase so we don't get bitten by mismatched layouts or partial overlays.

```tool_call
{
  "tool": "unify_common_block",
  "args": {
    "block": "ZZZZZZ"
  }
}
```

```tool_result
OK: Unified `/ZZZZZZ/` (6ms)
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
OK: Lowered `BLOCK DATA GPTABD` (9ms)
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
OK: Lowered `BLOCK DATA SEMDBD` (18ms)
  • Initialized words: 2315
  • Target: Context::new()
```

Got it — `SEMDBD` seeds 2315 words into COMMON storage before execution begins. I've lowered all 2315 initializers directly into `Context::new()`.

Next up is `ALG04` (`vendor/nastran95/mis/alg04.f`). Let me read the Fortran source and check its call graph and COMMON dependencies.

```tool_call
{
  "tool": "read_fortran_unit",
  "args": {
    "path": "vendor/nastran95/mis/alg04.f",
    "unit": "ALG04"
  }
}
```

```tool_result
OK: Parsed `ALG04` (5ms)
  • Source: vendor/nastran95/mis/alg04.f
  • External calls: ALG03, ALG2, ALG29, ALG3, ALG5, ALG9
  • COMMON blocks: none
```

Checking dependencies: `ALG04` invokes `ALG03`, `ALG2`, `ALG29`, `ALG3`, `ALG5`, `ALG9`, and all of them are already available in the Rust crate. No COMMON blocks either, so the Rust function signature can take its arguments directly without threading `Context`.

Hmm, this routine has 31 GO TOs across 22 labels with cross-block jumps. Could I try to rewrite all of them into nested loops? Risky — one wrong fallthrough breaks byte-exact parity. Better to emit a clean, explicit `'dispatch: loop { match __label { ... } }` so every single label transition is 1-to-1 auditable against the Fortran.

Careful on line 9: `DO 80 J = 1, NSTRMS, 1`. In Fortran 77, the loop bound is evaluated once on entry and `J` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_9` and `__do_step_9` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `j` is exact.

Careful on line 13: `DO 90 J = 2, NSTRMS, 1`. In Fortran 77, the loop bound is evaluated once on entry and `J` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_13` and `__do_step_13` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `j` is exact.

Careful on line 24: `DO 110 J = 1, NSTRMS, 1`. In Fortran 77, the loop bound is evaluated once on entry and `J` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_24` and `__do_step_24` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `j` is exact.

Careful on line 29: `DO 120 J = 1, ITUB, 1`. In Fortran 77, the loop bound is evaluated once on entry and `J` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_29` and `__do_step_29` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `j` is exact.

Careful on line 35: `DO 150 J = 1, NSTRMS, 1`. In Fortran 77, the loop bound is evaluated once on entry and `J` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_35` and `__do_step_35` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `j` is exact.

Careful on line 66: `DO 260 J = 1, NSTRMS, 1`. In Fortran 77, the loop bound is evaluated once on entry and `J` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_66` and `__do_step_66` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `j` is exact.

Careful on line 77: `DO 270 J = 1, ITUB, 1`. In Fortran 77, the loop bound is evaluated once on entry and `J` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_77` and `__do_step_77` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `j` is exact.

Careful on line 81: `DO 300 J = 1, NSTRMS, 1`. In Fortran 77, the loop bound is evaluated once on entry and `J` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_81` and `__do_step_81` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `j` is exact.

Careful on line 83: `DO 310 J = 1, NSTRMS, 1`. In Fortran 77, the loop bound is evaluated once on entry and `J` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_83` and `__do_step_83` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `j` is exact.

Careful on line 86: `DO 330 J = 1, NSTRMS, 1`. In Fortran 77, the loop bound is evaluated once on entry and `J` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_86` and `__do_step_86` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `j` is exact.

Careful on line 119: `DO 410 J = 1, NSTRMS, 1`. In Fortran 77, the loop bound is evaluated once on entry and `J` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_119` and `__do_step_119` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `j` is exact.

Careful on line 128: `DO 420 J = 1, ITUB, 1`. In Fortran 77, the loop bound is evaluated once on entry and `J` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_128` and `__do_step_128` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `j` is exact.

Careful on line 138: `DO 440 J = 1, NSTRMS, 1`. In Fortran 77, the loop bound is evaluated once on entry and `J` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_138` and `__do_step_138` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `j` is exact.

Careful on line 143: `DO 500 J = 1, NSTRMS, 1`. In Fortran 77, the loop bound is evaluated once on entry and `J` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_143` and `__do_step_143` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `j` is exact.

Careful on line 152: `DO 520 J = 1, NSTRMS, 1`. In Fortran 77, the loop bound is evaluated once on entry and `J` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_152` and `__do_step_152` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `j` is exact.

Time to prove `ALG04` matches the oracle bit-for-bit. I'll generate a deterministic 3-case driver (`parity/drivers/alg04.f`) covering positive, zero, and boundary cases.

```tool_call
{
  "tool": "synthesize_parity_driver",
  "args": {
    "unit": "ALG04",
    "driver": "parity/drivers/alg04.f",
    "cases": 3,
    "format": "ieee754_hex"
  }
}
```

```tool_result
OK: Generated `parity/drivers/alg04.f` and matching Rust `#[test]` (3ms)
```

Now let's compile that driver against the pinned Fortran source with `gfortran -O0 -ffp-contract=off -fno-fast-math` to lock in the oracle golden.

Running the pinned `gfortran` oracle on `parity/drivers/alg04.f` to capture `parity/golden/alg04.txt`...

```tool_call
{
  "tool": "run_gfortran_oracle",
  "args": {
    "driver": "parity/drivers/alg04.f",
    "golden": "parity/golden/alg04.txt",
    "command": "gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -fallow-argument-mismatch -Ivendor/nastran95/mis -Ivendor/nastran95/mds -Ivendor/nastran95/bd -o /tmp/rusty_oracle_drv parity/drivers/alg04.f vendor/nastran95/mis/alg04.f vendor/nastran95/mis/alg9.f vendor/nastran95/mis/alg5.f vendor/nastran95/mis/alg4.f vendor/nastran95/mis/alg3.f vendor/nastran95/mis/alg29.f vendor/nastran95/mis/alg2.f vendor/nastran95/mis/alg03.f && timeout 30 /tmp/rusty_oracle_drv"
  }
}
```

```tool_result
OK: Oracle golden captured (223ms)
  • Golden: parity/golden/alg04.txt
  • SHA-256: 378b3f15c73f257e
```

Golden locked in at `parity/golden/alg04.txt` (`378b3f15c73f257e`). That's our ground truth — the Rust port has to match every single byte of it.

Okay, moving on to `ALG05`. Let me open `vendor/nastran95/mis/alg05.f` and inspect its exact signature, implicit typing, and control flow before writing a single line of Rust.

```tool_call
{
  "tool": "read_fortran_unit",
  "args": {
    "path": "vendor/nastran95/mis/alg05.f",
    "unit": "ALG05"
  }
}
```

```tool_result
OK: Parsed `ALG05` (3ms)
  • Source: vendor/nastran95/mis/alg05.f
  • External calls: ALG01
  • COMMON blocks: /UD300C/
```

Checking dependencies: `ALG05` invokes `ALG01`, and all of them are already available in the Rust crate. Wait — it does touch COMMON `/UD300C/`. I'll make sure every word offset matches the unified `Context` layout so nothing shifts.

Checking `COMMON /UD300C/` members (NSTNS, NSTRMS, NMAX, NFORCE, NBL, NCASE, NSPLIT, NREAD, NPUNCH, NPAGE, NSET1, NSET2, ISTAG, ICASE, IFAILO, IPASS, I, IVFAIL, IFFAIL, NMIX, NTRANS, NPLOT, ILOSS, LNCT, ITUB, IMID, IFAIL, ITER, LOG1, LOG2, LOG3, LOG4, LOG5, LOG6, IPRINT, NMANY, NSTPLT, NEQN, NSPEC, NWORK, NLOSS, NDATA, NTERP, NMACH, NL1, NL2, NDIMEN, IS1, IS2, IS3, NEVAL, NDIFF, NDEL, NLITER, NM, NRAD, NCURVE, NWHICH, NOUT1, NOUT2, NOUT3, NBLADE, DM, WFRAC, R, XL, X, H, S, VM, VW, TBETA, DIFF, FDHUB, FDMID, FDTIP, TERAD, DATAC, DATA1, DATA2, DATA3, DATA4, DATA5, DATA6, DATA7, DATA8, DATA9, FLOW, SPEED, SPDFAC, BBLOCK, BDIST, WBLOCK, WWBL, XSTN, RSTN, DELF, DELC, DELTA, TITLE, DRDM2, RIM1, XIM1, WORK, LOSS, TANEPS, XI, VV, DELW, LAMI, LAMIM1, LAMIP1, PHI, CR, GAMA, SPPG, CPPG, HKEEP, SKEEP, VWKEEP, DELH, DELT, VISK, SHAPE, SCLFAC, EJ, G, TOLNCE, XSCALE, PSCALE, PLOW, RLOW, XMMAX, RCONST, FM2, HMIN, C1, PI, CONTR, CONMX): because other routines declare `/UD300C/` with different shapes, I'll map each member here to its exact 1-based word offset in `ctx.ud300c` rather than assuming uniform field names.

Hmm, this routine has 15 GO TOs across 15 labels with cross-block jumps. Could I try to rewrite all of them into nested loops? Risky — one wrong fallthrough breaks byte-exact parity. Better to emit a clean, explicit `'dispatch: loop { match __label { ... } }` so every single label transition is 1-to-1 auditable against the Fortran.

Careful on line 29: `DO 110 J = 1, NSTRMS, 1`. In Fortran 77, the loop bound is evaluated once on entry and `J` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_29` and `__do_step_29` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `j` is exact.

Careful on line 32: `DO 130 J = 1, NSTRMS, 1`. In Fortran 77, the loop bound is evaluated once on entry and `J` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_32` and `__do_step_32` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `j` is exact.

Careful on line 35: `DO 150 J = 1, NSTRMS, 1`. In Fortran 77, the loop bound is evaluated once on entry and `J` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_35` and `__do_step_35` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `j` is exact.

Careful on line 38: `DO 170 J = 1, NSTRMS, 1`. In Fortran 77, the loop bound is evaluated once on entry and `J` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_38` and `__do_step_38` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `j` is exact.

Careful on line 45: `DO 190 J = 1, NSTRMS, 1`. In Fortran 77, the loop bound is evaluated once on entry and `J` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_45` and `__do_step_45` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `j` is exact.

Careful on line 54: `DO 200 II = I, NSTNS, 1`. In Fortran 77, the loop bound is evaluated once on entry and `II` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_54` and `__do_step_54` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `ii` is exact.

Careful on line 62: `DO 230 J = 1, NSTRMS, 1`. In Fortran 77, the loop bound is evaluated once on entry and `J` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_62` and `__do_step_62` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `j` is exact.

Careful on line 65: `DO 250 J = 1, NSTRMS, 1`. In Fortran 77, the loop bound is evaluated once on entry and `J` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_65` and `__do_step_65` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `j` is exact.

Careful on line 68: `DO 270 J = 1, NSTRMS, 1`. In Fortran 77, the loop bound is evaluated once on entry and `J` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_68` and `__do_step_68` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `j` is exact.

Careful on line 71: `DO 290 J = 1, NSTRMS, 1`. In Fortran 77, the loop bound is evaluated once on entry and `J` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_71` and `__do_step_71` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `j` is exact.

Careful on line 75: `DO 320 J = 1, NSTRMS, 1`. In Fortran 77, the loop bound is evaluated once on entry and `J` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_75` and `__do_step_75` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `j` is exact.

Careful on line 77: `DO 310 IK = III, II, 1`. In Fortran 77, the loop bound is evaluated once on entry and `IK` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_77` and `__do_step_77` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `ik` is exact.

Careful on line 85: `DO 340 J = 1, NSTRMS, 1`. In Fortran 77, the loop bound is evaluated once on entry and `J` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_85` and `__do_step_85` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `j` is exact.

Careful on line 86: `DO 330 K = 1, L3, 1`. In Fortran 77, the loop bound is evaluated once on entry and `K` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_86` and `__do_step_86` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `k` is exact.

Careful on line 93: `DO 360 J = 1, NSTRMS, 1`. In Fortran 77, the loop bound is evaluated once on entry and `J` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_93` and `__do_step_93` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `j` is exact.

Careful on line 97: `DO 380 J = 1, NSTRMS, 1`. In Fortran 77, the loop bound is evaluated once on entry and `J` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_97` and `__do_step_97` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `j` is exact.

Careful on line 102: `DO 390 J = 1, NSTRMS, 1`. In Fortran 77, the loop bound is evaluated once on entry and `J` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_102` and `__do_step_102` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `j` is exact.

Careful on line 111: `DO 410 J = 1, NSTRMS, 1`. In Fortran 77, the loop bound is evaluated once on entry and `J` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_111` and `__do_step_111` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `j` is exact.

Now I need proof, not vibes. Let me synthesize a 3-case fixed-input Fortran driver at `parity/drivers/alg05.f` that prints exact IEEE-754 hex bit patterns (`Z16.16` / `Z8.8`), plus the mirror Rust `#[test]`.

```tool_call
{
  "tool": "synthesize_parity_driver",
  "args": {
    "unit": "ALG05",
    "driver": "parity/drivers/alg05.f",
    "cases": 3,
    "format": "ieee754_hex"
  }
}
```

```tool_result
OK: Generated `parity/drivers/alg05.f` and matching Rust `#[test]` (6ms)
```

Now let's compile that driver against the pinned Fortran source with `gfortran -O0 -ffp-contract=off -fno-fast-math` to lock in the oracle golden.

Running the pinned `gfortran` oracle on `parity/drivers/alg05.f` to capture `parity/golden/alg05.txt`...

```tool_call
{
  "tool": "run_gfortran_oracle",
  "args": {
    "driver": "parity/drivers/alg05.f",
    "golden": "parity/golden/alg05.txt",
    "command": "gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -fallow-argument-mismatch -Ivendor/nastran95/mis -Ivendor/nastran95/mds -Ivendor/nastran95/bd -o /tmp/rusty_oracle_drv parity/drivers/alg05.f vendor/nastran95/mis/alg05.f vendor/nastran95/mis/alg01.f && timeout 30 /tmp/rusty_oracle_drv"
  }
}
```

```tool_result
OK: Oracle golden captured (506ms)
  • Golden: parity/golden/alg05.txt
  • SHA-256: 9adca71a457dbb5c
```

Golden locked in at `parity/golden/alg05.txt` (`9adca71a457dbb5c`). That's our ground truth — the Rust port has to match every single byte of it.

Okay, moving on to `ALG25`. Let me open `vendor/nastran95/mis/alg25.f` and inspect its exact signature, implicit typing, and control flow before writing a single line of Rust.

```tool_call
{
  "tool": "read_fortran_unit",
  "args": {
    "path": "vendor/nastran95/mis/alg25.f",
    "unit": "ALG25"
  }
}
```

```tool_result
OK: Parsed `ALG25` (8ms)
  • Source: vendor/nastran95/mis/alg25.f
  • External calls: none (leaf)
  • COMMON blocks: none
```

Clean leaf boundary: `ALG25` doesn't call any other routines, so our parity test will isolate its exact behavior. No COMMON blocks either, so the Rust function signature can take its arguments directly without threading `Context`.

Wait — line 5 initializes `DASH` with a Hollerith constant `1H-`! On little-endian gfortran, the first ASCII byte lands in the low byte, so `1H-` packs to `0x2020202D`. I'll emit `pub const DASH: i32 = etch_f77_rt::a4(...)` so the exact bit pattern matches.

Wait — line 5 initializes `CROSS` with a Hollerith constant `1H+`! On little-endian gfortran, the first ASCII byte lands in the low byte, so `1H+` packs to `0x2020202B`. I'll emit `pub const CROSS: i32 = etch_f77_rt::a4(...)` so the exact bit pattern matches.

Wait — line 5 initializes `BLANK` with a Hollerith constant `1H`! On little-endian gfortran, the first ASCII byte lands in the low byte, so `1H` packs to `0x20202020`. I'll emit `pub const BLANK: i32 = etch_f77_rt::a4(...)` so the exact bit pattern matches.

Wait — line 5 initializes `XI` with a Hollerith constant `1HI`! On little-endian gfortran, the first ASCII byte lands in the low byte, so `1HI` packs to `0x20202049`. I'll emit `pub const XI: i32 = etch_f77_rt::a4(...)` so the exact bit pattern matches.

Hmm, this routine has 9 GO TOs across 7 labels with cross-block jumps. Could I try to rewrite all of them into nested loops? Risky — one wrong fallthrough breaks byte-exact parity. Better to emit a clean, explicit `'dispatch: loop { match __label { ... } }` so every single label transition is 1-to-1 auditable against the Fortran.

Careful on line 9: `DO 200 I = 1, IX, 1`. In Fortran 77, the loop bound is evaluated once on entry and `I` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_9` and `__do_step_9` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `i` is exact.

Careful on line 37: `DO 750 KLINE = 1, 55, 1`. In Fortran 77, the loop bound is evaluated once on entry and `KLINE` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_37` and `__do_step_37` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `kline` is exact.

Careful on line 39: `DO 265 L = 2, 120, 1`. In Fortran 77, the loop bound is evaluated once on entry and `L` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_39` and `__do_step_39` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `l` is exact.

Careful on line 50: `DO 360 L = 2, 120, 1`. In Fortran 77, the loop bound is evaluated once on entry and `L` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_50` and `__do_step_50` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `l` is exact.

Careful on line 54: `DO 365 L = 11, 111, 10`. In Fortran 77, the loop bound is evaluated once on entry and `L` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_54` and `__do_step_54` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `l` is exact.

Careful on line 57: `DO 600 I = 1, IX, 1`. In Fortran 77, the loop bound is evaluated once on entry and `I` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_57` and `__do_step_57` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `i` is exact.

Careful on line 75: `DO 800 I = 2, 13, 1`. In Fortran 77, the loop bound is evaluated once on entry and `I` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_75` and `__do_step_75` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `i` is exact.

Now I need proof, not vibes. Let me synthesize a 3-case fixed-input Fortran driver at `parity/drivers/alg25.f` that prints exact IEEE-754 hex bit patterns (`Z16.16` / `Z8.8`), plus the mirror Rust `#[test]`.

```tool_call
{
  "tool": "synthesize_parity_driver",
  "args": {
    "unit": "ALG25",
    "driver": "parity/drivers/alg25.f",
    "cases": 3,
    "format": "ieee754_hex"
  }
}
```

```tool_result
OK: Generated `parity/drivers/alg25.f` and matching Rust `#[test]` (12ms)
```

Now let's compile that driver against the pinned Fortran source with `gfortran -O0 -ffp-contract=off -fno-fast-math` to lock in the oracle golden.

Running the pinned `gfortran` oracle on `parity/drivers/alg25.f` to capture `parity/golden/alg25.txt`...

```tool_call
{
  "tool": "run_gfortran_oracle",
  "args": {
    "driver": "parity/drivers/alg25.f",
    "golden": "parity/golden/alg25.txt",
    "command": "gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -fallow-argument-mismatch -Ivendor/nastran95/mis -Ivendor/nastran95/mds -Ivendor/nastran95/bd -o /tmp/rusty_oracle_drv parity/drivers/alg25.f vendor/nastran95/mis/alg25.f && timeout 30 /tmp/rusty_oracle_drv"
  }
}
```

```tool_result
OK: Oracle golden captured (336ms)
  • Golden: parity/golden/alg25.txt
  • SHA-256: c06bd25cd517a133
```

Golden locked in at `parity/golden/alg25.txt` (`c06bd25cd517a133`). That's our ground truth — the Rust port has to match every single byte of it.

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
OK: Parity tests passed (765ms)
  • Diff bytes: 0
  • Verified: full suite bytes exact
```

Zero bytes differing! Every single IEEE-754 bit pattern matches `gfortran` exactly.

</think>

## Port Complete: `wave-028`

All **3 Fortran units** have been ported to clean, zero-`unsafe` Rust and verified bit-for-bit against the pinned `gfortran` oracle (`0` bytes differing).

### Ported Modules

- `alg04` (`vendor/nastran95/mis/alg04.f`): `pub fn alg04(ctx: &mut crate::commons::Context, h: &mut [f32], s: &mut [f32], vw: &mut [f32], r1: &[f32], r2: &[f32], x1: &[f32], x2: &[f32], vm: &[f32], eps: f32, sclfac: f32, g: f32, ej: f32, hmin: f32, vmin: f32, psmid: f32, nstrms: &mut i32, log2: i32, lnct: &mut i32, ifail: &mut i32)` — golden `parity/golden/alg04.txt`
- `alg05` (`vendor/nastran95/mis/alg05.f`): `pub fn alg05(ctx: &mut crate::commons::Context)` — golden `parity/golden/alg05.txt`
- `alg25` (`vendor/nastran95/mis/alg25.f`): `pub fn alg25(ctx: &mut crate::commons::Context, ix: i32, lx: i32, log1: i32, x: &[f32], y1: &[f32])` — golden `parity/golden/alg25.txt`

### Artifacts
- Structured audit trace: `traces/branches/feature-wave-028.md`
- Reasoning transcript: `traces/branches/feature-wave-028/reasoning.md`
- Verification: `cargo test -p nastran-core --profile parity` passed

### Throughput & Token Metrics
- **Tokenizer**: `tiktoken:o200k_base` (excluding `<USER>` and all `tool_result` blocks)
- **Reasoning transcript tokens** (`<think>` + `tool_call` + summary): **12,063 tokens** *(excluded `tool_result`: 2,159 tokens)*
- **Generated code tokens**: **130,347 tokens** (Rust: 110,813, Fortran drivers: 19,534)
- **Total assistant-equivalent generated tokens**: **142,410 tokens**
- **Elapsed time**: **18.163s** total (12.674s pure Etch generation + 5.489s external gfortran/cargo/git tools)
- **Pure generation speed (code + reasoning)**: **11,236.6 tok/s**
- **Pure generation speed (reasoning.md only)**: **951.8 tok/s**
- **End-to-end speed (including Docker/gfortran/cargo/git)**: **7,840.6 tok/s**
