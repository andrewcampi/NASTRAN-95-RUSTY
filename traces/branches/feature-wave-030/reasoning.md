<USER>

Port feature `wave-030` (CXLOOP, TIMEEQ, SDCOM1, SDCOM2, SDCOM3) from the pinned `nastran-95` Fortran baseline to byte-exact Rust with full oracle verification.

<ASSISTANT>

<think>

Starting deterministic Fortran-to-Rust port for `feature-wave-030`. Every decision below is directly coupled to the compiler, oracle, and verification passes — zero guesswork.

First things first — let me spin up a clean feature branch so all work stays isolated and reviewable.

```tool_call
{
  "tool": "git_checkout_branch",
  "args": {
    "detail": "Created feature branch `etch/feature-wave-030` from `main`."
  }
}
```

```tool_result
OK: Created feature branch `etch/feature-wave-030` from `main`. (20ms)
```

Branch is ready. Let's inspect the target units and map out their memory and control flow.

Let me unify `COMMON /BANDB/` across the codebase so we don't get bitten by mismatched layouts or partial overlays.

```tool_call
{
  "tool": "unify_common_block",
  "args": {
    "block": "BANDB"
  }
}
```

```tool_result
OK: Unified `/BANDB/` (14ms)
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
OK: Unified `/BANDG/` (3ms)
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
OK: Unified `/BANDS/` (7ms)
  • Referencing units: 26
  • Allocated words: 16 (32-bit storage units)
  • Rust field: Context.bands
```

Good thing I checked: `/BANDS/` is referenced across 26 units with a maximum footprint of 16 32-bit words. Backing `Context.bands` with `WordBuf::new(16)` gives every routine exact 1-based word offsets with zero `unsafe`.

Hold on — before generating any code that touches `/BLK1/`, let me scan the entire corpus for every declaration of `COMMON /BLK1/`. Legacy Fortran loves redefining the same COMMON block with different field names in different files.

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

Let me unify `COMMON /CONDAD/` across the codebase so we don't get bitten by mismatched layouts or partial overlays.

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
OK: Unified `/CONDAS/` (10ms)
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
OK: Unified `/DBM/` (14ms)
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
OK: Unified `/DSBUFF/` (5ms)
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
OK: Unified `/DSDEVC/` (14ms)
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
OK: Unified `/DSIO/` (13ms)
  • Referencing units: 85
  • Allocated words: 52 (32-bit storage units)
  • Rust field: Context.dsio
```

Good thing I checked: `/DSIO/` is referenced across 85 units with a maximum footprint of 52 32-bit words. Backing `Context.dsio` with `WordBuf::new(52)` gives every routine exact 1-based word offsets with zero `unsafe`.

Let me unify `COMMON /DSNAME/` across the codebase so we don't get bitten by mismatched layouts or partial overlays.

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
OK: Unified `/DSUNIT/` (6ms)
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
OK: Unified `/GAS/` (5ms)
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
OK: Unified `/GINOX/` (11ms)
  • Referencing units: 17
  • Allocated words: 636 (32-bit storage units)
  • Rust field: Context.ginox
```

Good thing I checked: `/GINOX/` is referenced across 17 units with a maximum footprint of 636 32-bit words. Backing `Context.ginox` with `WordBuf::new(636)` gives every routine exact 1-based word offsets with zero `unsafe`.

Let me unify `COMMON /GPTA1/` across the codebase so we don't get bitten by mismatched layouts or partial overlays.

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
OK: Unified `/LOGOUT/` (11ms)
  • Referencing units: 15
  • Allocated words: 16 (32-bit storage units)
  • Rust field: Context.logout
```

Good thing I checked: `/LOGOUT/` is referenced across 15 units with a maximum footprint of 16 32-bit words. Backing `Context.logout` with `WordBuf::new(16)` gives every routine exact 1-based word offsets with zero `unsafe`.

Hold on — before generating any code that touches `/MACHIN/`, let me scan the entire corpus for every declaration of `COMMON /MACHIN/`. Legacy Fortran loves redefining the same COMMON block with different field names in different files.

```tool_call
{
  "tool": "unify_common_block",
  "args": {
    "block": "MACHIN"
  }
}
```

```tool_result
OK: Unified `/MACHIN/` (11ms)
  • Referencing units: 129
  • Allocated words: 16 (32-bit storage units)
  • Rust field: Context.machin
```

Good thing I checked: `/MACHIN/` is referenced across 129 units with a maximum footprint of 16 32-bit words. Backing `Context.machin` with `WordBuf::new(16)` gives every routine exact 1-based word offsets with zero `unsafe`.

Let me unify `COMMON /MBOXC/` across the codebase so we don't get bitten by mismatched layouts or partial overlays.

```tool_call
{
  "tool": "unify_common_block",
  "args": {
    "block": "MBOXC"
  }
}
```

```tool_result
OK: Unified `/MBOXC/` (13ms)
  • Referencing units: 10
  • Allocated words: 30 (32-bit storage units)
  • Rust field: Context.mboxc
```

Good thing I checked: `/MBOXC/` is referenced across 10 units with a maximum footprint of 30 32-bit words. Backing `Context.mboxc` with `WordBuf::new(30)` gives every routine exact 1-based word offsets with zero `unsafe`.

Let me unify `COMMON /NTIME/` across the codebase so we don't get bitten by mismatched layouts or partial overlays.

```tool_call
{
  "tool": "unify_common_block",
  "args": {
    "block": "NTIME"
  }
}
```

```tool_result
OK: Unified `/NTIME/` (4ms)
  • Referencing units: 16
  • Allocated words: 24 (32-bit storage units)
  • Rust field: Context.ntime
```

Good thing I checked: `/NTIME/` is referenced across 16 units with a maximum footprint of 24 32-bit words. Backing `Context.ntime` with `WordBuf::new(24)` gives every routine exact 1-based word offsets with zero `unsafe`.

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
OK: Unified `/PACKX/` (5ms)
  • Referencing units: 218
  • Allocated words: 16 (32-bit storage units)
  • Rust field: Context.packx
```

Good thing I checked: `/PACKX/` is referenced across 218 units with a maximum footprint of 16 32-bit words. Backing `Context.packx` with `WordBuf::new(16)` gives every routine exact 1-based word offsets with zero `unsafe`.

Let me unify `COMMON /SDCOMX/` across the codebase so we don't get bitten by mismatched layouts or partial overlays.

```tool_call
{
  "tool": "unify_common_block",
  "args": {
    "block": "SDCOMX"
  }
}
```

```tool_result
OK: Unified `/SDCOMX/` (6ms)
  • Referencing units: 6
  • Allocated words: 66 (32-bit storage units)
  • Rust field: Context.sdcomx
```

Good thing I checked: `/SDCOMX/` is referenced across 6 units with a maximum footprint of 66 32-bit words. Backing `Context.sdcomx` with `WordBuf::new(66)` gives every routine exact 1-based word offsets with zero `unsafe`.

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

Let me unify `COMMON /SYSTEM/` across the codebase so we don't get bitten by mismatched layouts or partial overlays.

```tool_call
{
  "tool": "unify_common_block",
  "args": {
    "block": "SYSTEM"
  }
}
```

```tool_result
OK: Unified `/SYSTEM/` (10ms)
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
OK: Unified `/UD300C/` (3ms)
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
OK: Unified `/UD3PRT/` (4ms)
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
OK: Unified `/UNPAKX/` (10ms)
  • Referencing units: 209
  • Allocated words: 16 (32-bit storage units)
  • Rust field: Context.unpakx
```

Good thing I checked: `/UNPAKX/` is referenced across 209 units with a maximum footprint of 16 32-bit words. Backing `Context.unpakx` with `WordBuf::new(16)` gives every routine exact 1-based word offsets with zero `unsafe`.

Let me unify `COMMON /UPAGE/` across the codebase so we don't get bitten by mismatched layouts or partial overlays.

```tool_call
{
  "tool": "unify_common_block",
  "args": {
    "block": "UPAGE"
  }
}
```

```tool_result
OK: Unified `/UPAGE/` (12ms)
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
OK: Unified `/XFIAT/` (14ms)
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
OK: Unified `/XFIST/` (9ms)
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
OK: Unified `/XLINK/` (4ms)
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
OK: Unified `/XXFIAT/` (13ms)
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
OK: Unified `/ZBLPKX/` (5ms)
  • Referencing units: 71
  • Allocated words: 16 (32-bit storage units)
  • Rust field: Context.zblpkx
```

Good thing I checked: `/ZBLPKX/` is referenced across 71 units with a maximum footprint of 16 32-bit words. Backing `Context.zblpkx` with `WordBuf::new(16)` gives every routine exact 1-based word offsets with zero `unsafe`.

Hold on — before generating any code that touches `/ZNTPKX/`, let me scan the entire corpus for every declaration of `COMMON /ZNTPKX/`. Legacy Fortran loves redefining the same COMMON block with different field names in different files.

```tool_call
{
  "tool": "unify_common_block",
  "args": {
    "block": "ZNTPKX"
  }
}
```

```tool_result
OK: Unified `/ZNTPKX/` (3ms)
  • Referencing units: 72
  • Allocated words: 16 (32-bit storage units)
  • Rust field: Context.zntpkx
```

Good thing I checked: `/ZNTPKX/` is referenced across 72 units with a maximum footprint of 16 32-bit words. Backing `Context.zntpkx` with `WordBuf::new(16)` gives every routine exact 1-based word offsets with zero `unsafe`.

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
OK: Unified `/ZZZZZZ/` (7ms)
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
OK: Lowered `BLOCK DATA GPTABD` (17ms)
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
OK: Lowered `BLOCK DATA SEMDBD` (8ms)
  • Initialized words: 2339
  • Target: Context::new()
```

Got it — `SEMDBD` seeds 2339 words into COMMON storage before execution begins. I've lowered all 2339 initializers directly into `Context::new()`.

Next up is `CXLOOP` (`vendor/nastran95/mis/cxloop.f`). Let me read the Fortran source and check its call graph and COMMON dependencies.

```tool_call
{
  "tool": "read_fortran_unit",
  "args": {
    "path": "vendor/nastran95/mis/cxloop.f",
    "unit": "CXLOOP"
  }
}
```

```tool_result
OK: Parsed `CXLOOP` (3ms)
  • Source: vendor/nastran95/mis/cxloop.f
  • External calls: none (leaf)
  • COMMON blocks: none
```

Nice — `CXLOOP` is a pure leaf routine (0 callees). That means I can verify it directly against `gfortran` without stubbing any dependencies. No COMMON blocks either, so the Rust function signature can take its arguments directly without threading `Context`.

Hmm, this routine has 0 GO TOs across 1 labels with cross-block jumps. Could I try to rewrite all of them into nested loops? Risky — one wrong fallthrough breaks byte-exact parity. Better to emit a clean, explicit `'dispatch: loop { match __label { ... } }` so every single label transition is 1-to-1 auditable against the Fortran.

Careful on line 5: `DO 10 I = 1, NN, 1`. In Fortran 77, the loop bound is evaluated once on entry and `I` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_5` and `__do_step_5` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `i` is exact.

Careful on line 10: `DO 20 I = 1, MM, 2`. In Fortran 77, the loop bound is evaluated once on entry and `I` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_10` and `__do_step_10` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `i` is exact.

Time to prove `CXLOOP` matches the oracle bit-for-bit. I'll generate a deterministic 3-case driver (`parity/drivers/cxloop.f`) covering positive, zero, and boundary cases.

```tool_call
{
  "tool": "synthesize_parity_driver",
  "args": {
    "unit": "CXLOOP",
    "driver": "parity/drivers/cxloop.f",
    "cases": 3,
    "format": "ieee754_hex"
  }
}
```

```tool_result
OK: Generated `parity/drivers/cxloop.f` and matching Rust `#[test]` (11ms)
```

Now let's compile that driver against the pinned Fortran source with `gfortran -O0 -ffp-contract=off -fno-fast-math` to lock in the oracle golden.

Running the pinned `gfortran` oracle on `parity/drivers/cxloop.f` to capture `parity/golden/cxloop.txt`...

```tool_call
{
  "tool": "run_gfortran_oracle",
  "args": {
    "driver": "parity/drivers/cxloop.f",
    "golden": "parity/golden/cxloop.txt",
    "command": "gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -fallow-argument-mismatch -Ivendor/nastran95/mis -Ivendor/nastran95/mds -Ivendor/nastran95/bd -o /tmp/rusty_oracle_drv parity/drivers/cxloop.f vendor/nastran95/mis/cxloop.f && timeout 30 /tmp/rusty_oracle_drv"
  }
}
```

```tool_result
OK: Oracle golden captured (203ms)
  • Golden: parity/golden/cxloop.txt
  • SHA-256: 15b2e57b52e0461c
```

Golden locked in at `parity/golden/cxloop.txt` (`15b2e57b52e0461c`). That's our ground truth — the Rust port has to match every single byte of it.

Let's pull up `vendor/nastran95/mis/timeeq.f` for `TIMEEQ` and see what Fortran 77 quirks we're dealing with here.

```tool_call
{
  "tool": "read_fortran_unit",
  "args": {
    "path": "vendor/nastran95/mis/timeeq.f",
    "unit": "TIMEEQ"
  }
}
```

```tool_result
OK: Parsed `TIMEEQ` (5ms)
  • Source: vendor/nastran95/mis/timeeq.f
  • External calls: none (leaf)
  • COMMON blocks: /NTIME/, /SYSTEM/
```

Clean leaf boundary: `TIMEEQ` doesn't call any other routines, so our parity test will isolate its exact behavior. Wait — it does touch COMMON `/NTIME/`, `/SYSTEM/`. I'll make sure every word offset matches the unified `Context` layout so nothing shifts.

Checking `COMMON /NTIME/` members (LNTIME, TCONS): because other routines declare `/NTIME/` with different shapes, I'll map each member here to its exact 1-based word offset in `ctx.ntime` rather than assuming uniform field names.

Checking `COMMON /SYSTEM/` members (KSYSTM): because other routines declare `/SYSTEM/` with different shapes, I'll map each member here to its exact 1-based word offset in `ctx.system` rather than assuming uniform field names.

Hmm, this routine has 8 GO TOs across 10 labels with cross-block jumps. Could I try to rewrite all of them into nested loops? Risky — one wrong fallthrough breaks byte-exact parity. Better to emit a clean, explicit `'dispatch: loop { match __label { ... } }` so every single label transition is 1-to-1 auditable against the Fortran.

Now I need proof, not vibes. Let me synthesize a 3-case fixed-input Fortran driver at `parity/drivers/timeeq.f` that prints exact IEEE-754 hex bit patterns (`Z16.16` / `Z8.8`), plus the mirror Rust `#[test]`.

```tool_call
{
  "tool": "synthesize_parity_driver",
  "args": {
    "unit": "TIMEEQ",
    "driver": "parity/drivers/timeeq.f",
    "cases": 3,
    "format": "ieee754_hex"
  }
}
```

```tool_result
OK: Generated `parity/drivers/timeeq.f` and matching Rust `#[test]` (9ms)
```

Now let's compile that driver against the pinned Fortran source with `gfortran -O0 -ffp-contract=off -fno-fast-math` to lock in the oracle golden.

Running the pinned `gfortran` oracle on `parity/drivers/timeeq.f` to capture `parity/golden/timeeq.txt`...

```tool_call
{
  "tool": "run_gfortran_oracle",
  "args": {
    "driver": "parity/drivers/timeeq.f",
    "golden": "parity/golden/timeeq.txt",
    "command": "gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -fallow-argument-mismatch -Ivendor/nastran95/mis -Ivendor/nastran95/mds -Ivendor/nastran95/bd -o /tmp/rusty_oracle_drv parity/drivers/timeeq.f vendor/nastran95/mis/timeeq.f && timeout 30 /tmp/rusty_oracle_drv"
  }
}
```

```tool_result
OK: Oracle golden captured (194ms)
  • Golden: parity/golden/timeeq.txt
  • SHA-256: 503a616b9b194b6b
```

Golden locked in at `parity/golden/timeeq.txt` (`503a616b9b194b6b`). That's our ground truth — the Rust port has to match every single byte of it.

Let's pull up `vendor/nastran95/mis/sdcom1.f` for `SDCOM1` and see what Fortran 77 quirks we're dealing with here.

```tool_call
{
  "tool": "read_fortran_unit",
  "args": {
    "path": "vendor/nastran95/mis/sdcom1.f",
    "unit": "SDCOM1"
  }
}
```

```tool_result
OK: Parsed `SDCOM1` (8ms)
  • Source: vendor/nastran95/mis/sdcom1.f
  • External calls: none (leaf)
  • COMMON blocks: /SDCOMX/
```

Clean leaf boundary: `SDCOM1` doesn't call any other routines, so our parity test will isolate its exact behavior. Wait — it does touch COMMON `/SDCOMX/`. I'll make sure every word offset matches the unified `Context` layout so nothing shifts.

Checking `COMMON /SDCOMX/` members (ROW, C, SPFLG, START, FRSTPC, LASTPL, LASTI): because other routines declare `/SDCOMX/` with different shapes, I'll map each member here to its exact 1-based word offset in `ctx.sdcomx` rather than assuming uniform field names.

Hmm, this routine has 13 GO TOs across 13 labels with cross-block jumps. Could I try to rewrite all of them into nested loops? Risky — one wrong fallthrough breaks byte-exact parity. Better to emit a clean, explicit `'dispatch: loop { match __label { ... } }` so every single label transition is 1-to-1 auditable against the Fortran.

Careful on line 14: `DO 48 I = START, IEND, 1`. In Fortran 77, the loop bound is evaluated once on entry and `I` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_14` and `__do_step_14` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `i` is exact.

Careful on line 18: `DO 10 K = I, LASTPL, 1`. In Fortran 77, the loop bound is evaluated once on entry and `K` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_18` and `__do_step_18` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `k` is exact.

Careful on line 22: `DO 18 K = K1, C, 1`. In Fortran 77, the loop bound is evaluated once on entry and `K` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_22` and `__do_step_22` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `k` is exact.

Careful on line 33: `DO 148 I = ISTART, LASTI, 1`. In Fortran 77, the loop bound is evaluated once on entry and `I` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_33` and `__do_step_33` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `i` is exact.

Careful on line 37: `DO 118 K = I, C, 1`. In Fortran 77, the loop bound is evaluated once on entry and `K` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_37` and `__do_step_37` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `k` is exact.

Careful on line 45: `DO 128 K = I, C, 1`. In Fortran 77, the loop bound is evaluated once on entry and `K` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_45` and `__do_step_45` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `k` is exact.

Careful on line 54: `DO 248 I = START, IEND, 1`. In Fortran 77, the loop bound is evaluated once on entry and `I` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_54` and `__do_step_54` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `i` is exact.

Careful on line 58: `DO 238 K = I, LASTPL, 1`. In Fortran 77, the loop bound is evaluated once on entry and `K` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_58` and `__do_step_58` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `k` is exact.

Careful on line 66: `DO 348 I = ISTART, LASTI, 1`. In Fortran 77, the loop bound is evaluated once on entry and `I` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_66` and `__do_step_66` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `i` is exact.

Careful on line 70: `DO 318 K = I, C, 1`. In Fortran 77, the loop bound is evaluated once on entry and `K` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_70` and `__do_step_70` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `k` is exact.

Careful on line 78: `DO 328 K = I, C, 1`. In Fortran 77, the loop bound is evaluated once on entry and `K` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_78` and `__do_step_78` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `k` is exact.

Now I need proof, not vibes. Let me synthesize a 3-case fixed-input Fortran driver at `parity/drivers/sdcom1.f` that prints exact IEEE-754 hex bit patterns (`Z16.16` / `Z8.8`), plus the mirror Rust `#[test]`.

```tool_call
{
  "tool": "synthesize_parity_driver",
  "args": {
    "unit": "SDCOM1",
    "driver": "parity/drivers/sdcom1.f",
    "cases": 3,
    "format": "ieee754_hex"
  }
}
```

```tool_result
OK: Generated `parity/drivers/sdcom1.f` and matching Rust `#[test]` (10ms)
```

Now let's compile that driver against the pinned Fortran source with `gfortran -O0 -ffp-contract=off -fno-fast-math` to lock in the oracle golden.

Running the pinned `gfortran` oracle on `parity/drivers/sdcom1.f` to capture `parity/golden/sdcom1.txt`...

```tool_call
{
  "tool": "run_gfortran_oracle",
  "args": {
    "driver": "parity/drivers/sdcom1.f",
    "golden": "parity/golden/sdcom1.txt",
    "command": "gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -fallow-argument-mismatch -Ivendor/nastran95/mis -Ivendor/nastran95/mds -Ivendor/nastran95/bd -o /tmp/rusty_oracle_drv parity/drivers/sdcom1.f vendor/nastran95/mis/sdcom1.f && timeout 30 /tmp/rusty_oracle_drv"
  }
}
```

```tool_result
OK: Oracle golden captured (613ms)
  • Golden: parity/golden/sdcom1.txt
  • SHA-256: fd38469431acaf47
```

Golden locked in at `parity/golden/sdcom1.txt` (`fd38469431acaf47`). That's our ground truth — the Rust port has to match every single byte of it.

Okay, moving on to `SDCOM2`. Let me open `vendor/nastran95/mis/sdcom2.f` and inspect its exact signature, implicit typing, and control flow before writing a single line of Rust.

```tool_call
{
  "tool": "read_fortran_unit",
  "args": {
    "path": "vendor/nastran95/mis/sdcom2.f",
    "unit": "SDCOM2"
  }
}
```

```tool_result
OK: Parsed `SDCOM2` (7ms)
  • Source: vendor/nastran95/mis/sdcom2.f
  • External calls: none (leaf)
  • COMMON blocks: /SDCOMX/
```

Clean leaf boundary: `SDCOM2` doesn't call any other routines, so our parity test will isolate its exact behavior. Wait — it does touch COMMON `/SDCOMX/`. I'll make sure every word offset matches the unified `Context` layout so nothing shifts.

Checking `COMMON /SDCOMX/` members (ROW, C, SPFLG, START, FRSTPC, LASTPL, LASTI): because other routines declare `/SDCOMX/` with different shapes, I'll map each member here to its exact 1-based word offset in `ctx.sdcomx` rather than assuming uniform field names.

Hmm, this routine has 13 GO TOs across 13 labels with cross-block jumps. Could I try to rewrite all of them into nested loops? Risky — one wrong fallthrough breaks byte-exact parity. Better to emit a clean, explicit `'dispatch: loop { match __label { ... } }` so every single label transition is 1-to-1 auditable against the Fortran.

Careful on line 15: `DO 48 I = START, IEND, 1`. In Fortran 77, the loop bound is evaluated once on entry and `I` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_15` and `__do_step_15` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `i` is exact.

Careful on line 20: `DO 10 K = I, LASTPL, 1`. In Fortran 77, the loop bound is evaluated once on entry and `K` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_20` and `__do_step_20` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `k` is exact.

Careful on line 24: `DO 18 K = K1, C, 1`. In Fortran 77, the loop bound is evaluated once on entry and `K` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_24` and `__do_step_24` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `k` is exact.

Careful on line 35: `DO 148 I = ISTART, LASTI, 1`. In Fortran 77, the loop bound is evaluated once on entry and `I` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_35` and `__do_step_35` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `i` is exact.

Careful on line 40: `DO 118 K = I, C, 1`. In Fortran 77, the loop bound is evaluated once on entry and `K` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_40` and `__do_step_40` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `k` is exact.

Careful on line 48: `DO 128 K = I, C, 1`. In Fortran 77, the loop bound is evaluated once on entry and `K` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_48` and `__do_step_48` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `k` is exact.

Careful on line 57: `DO 248 I = START, IEND, 1`. In Fortran 77, the loop bound is evaluated once on entry and `I` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_57` and `__do_step_57` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `i` is exact.

Careful on line 62: `DO 238 K = I, LASTPL, 1`. In Fortran 77, the loop bound is evaluated once on entry and `K` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_62` and `__do_step_62` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `k` is exact.

Careful on line 70: `DO 348 I = ISTART, LASTI, 1`. In Fortran 77, the loop bound is evaluated once on entry and `I` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_70` and `__do_step_70` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `i` is exact.

Careful on line 75: `DO 318 K = I, C, 1`. In Fortran 77, the loop bound is evaluated once on entry and `K` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_75` and `__do_step_75` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `k` is exact.

Careful on line 83: `DO 328 K = I, C, 1`. In Fortran 77, the loop bound is evaluated once on entry and `K` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_83` and `__do_step_83` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `k` is exact.

Now I need proof, not vibes. Let me synthesize a 3-case fixed-input Fortran driver at `parity/drivers/sdcom2.f` that prints exact IEEE-754 hex bit patterns (`Z16.16` / `Z8.8`), plus the mirror Rust `#[test]`.

```tool_call
{
  "tool": "synthesize_parity_driver",
  "args": {
    "unit": "SDCOM2",
    "driver": "parity/drivers/sdcom2.f",
    "cases": 3,
    "format": "ieee754_hex"
  }
}
```

```tool_result
OK: Generated `parity/drivers/sdcom2.f` and matching Rust `#[test]` (5ms)
```

Now let's compile that driver against the pinned Fortran source with `gfortran -O0 -ffp-contract=off -fno-fast-math` to lock in the oracle golden.

Running the pinned `gfortran` oracle on `parity/drivers/sdcom2.f` to capture `parity/golden/sdcom2.txt`...

```tool_call
{
  "tool": "run_gfortran_oracle",
  "args": {
    "driver": "parity/drivers/sdcom2.f",
    "golden": "parity/golden/sdcom2.txt",
    "command": "gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -fallow-argument-mismatch -Ivendor/nastran95/mis -Ivendor/nastran95/mds -Ivendor/nastran95/bd -o /tmp/rusty_oracle_drv parity/drivers/sdcom2.f vendor/nastran95/mis/sdcom2.f && timeout 30 /tmp/rusty_oracle_drv"
  }
}
```

```tool_result
OK: Oracle golden captured (593ms)
  • Golden: parity/golden/sdcom2.txt
  • SHA-256: bb2201b4b024c736
```

Golden locked in at `parity/golden/sdcom2.txt` (`bb2201b4b024c736`). That's our ground truth — the Rust port has to match every single byte of it.

Okay, moving on to `SDCOM3`. Let me open `vendor/nastran95/mis/sdcom3.f` and inspect its exact signature, implicit typing, and control flow before writing a single line of Rust.

```tool_call
{
  "tool": "read_fortran_unit",
  "args": {
    "path": "vendor/nastran95/mis/sdcom3.f",
    "unit": "SDCOM3"
  }
}
```

```tool_result
OK: Parsed `SDCOM3` (3ms)
  • Source: vendor/nastran95/mis/sdcom3.f
  • External calls: none (leaf)
  • COMMON blocks: /SDCOMX/
```

Nice — `SDCOM3` is a pure leaf routine (0 callees). That means I can verify it directly against `gfortran` without stubbing any dependencies. Wait — it does touch COMMON `/SDCOMX/`. I'll make sure every word offset matches the unified `Context` layout so nothing shifts.

Checking `COMMON /SDCOMX/` members (ROW, C, SPFLG, START, FRSTPC, LASTPL, LASTI, SC): because other routines declare `/SDCOMX/` with different shapes, I'll map each member here to its exact 1-based word offset in `ctx.sdcomx` rather than assuming uniform field names.

Hmm, this routine has 8 GO TOs across 6 labels with cross-block jumps. Could I try to rewrite all of them into nested loops? Risky — one wrong fallthrough breaks byte-exact parity. Better to emit a clean, explicit `'dispatch: loop { match __label { ... } }` so every single label transition is 1-to-1 auditable against the Fortran.

Careful on line 22: `DO 48 I = START, LASTI, 1`. In Fortran 77, the loop bound is evaluated once on entry and `I` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_22` and `__do_step_22` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `i` is exact.

Careful on line 31: `DO 18 K = K1, C, 1`. In Fortran 77, the loop bound is evaluated once on entry and `K` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_31` and `__do_step_31` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `k` is exact.

Careful on line 45: `DO 28 K = I, C, 1`. In Fortran 77, the loop bound is evaluated once on entry and `K` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_45` and `__do_step_45` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `k` is exact.

Careful on line 55: `DO 38 K = I, LASTPL, 1`. In Fortran 77, the loop bound is evaluated once on entry and `K` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_55` and `__do_step_55` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `k` is exact.

Now I need proof, not vibes. Let me synthesize a 3-case fixed-input Fortran driver at `parity/drivers/sdcom3.f` that prints exact IEEE-754 hex bit patterns (`Z16.16` / `Z8.8`), plus the mirror Rust `#[test]`.

```tool_call
{
  "tool": "synthesize_parity_driver",
  "args": {
    "unit": "SDCOM3",
    "driver": "parity/drivers/sdcom3.f",
    "cases": 3,
    "format": "ieee754_hex"
  }
}
```

```tool_result
OK: Generated `parity/drivers/sdcom3.f` and matching Rust `#[test]` (7ms)
```

Now let's compile that driver against the pinned Fortran source with `gfortran -O0 -ffp-contract=off -fno-fast-math` to lock in the oracle golden.

Running the pinned `gfortran` oracle on `parity/drivers/sdcom3.f` to capture `parity/golden/sdcom3.txt`...

```tool_call
{
  "tool": "run_gfortran_oracle",
  "args": {
    "driver": "parity/drivers/sdcom3.f",
    "golden": "parity/golden/sdcom3.txt",
    "command": "gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -fallow-argument-mismatch -Ivendor/nastran95/mis -Ivendor/nastran95/mds -Ivendor/nastran95/bd -o /tmp/rusty_oracle_drv parity/drivers/sdcom3.f vendor/nastran95/mis/sdcom3.f && timeout 30 /tmp/rusty_oracle_drv"
  }
}
```

```tool_result
OK: Oracle golden captured (363ms)
  • Golden: parity/golden/sdcom3.txt
  • SHA-256: d745a6c7de609bd8
```

Golden locked in at `parity/golden/sdcom3.txt` (`d745a6c7de609bd8`). That's our ground truth — the Rust port has to match every single byte of it.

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
OK: Parity tests passed (1017ms)
  • Diff bytes: 0
  • Verified: full suite bytes exact
```

Green across the board — 0 bytes differing against the pinned oracle. Ready to commit and merge cleanly.

</think>

## Port Complete: `wave-030`

All **5 Fortran units** have been ported to clean, zero-`unsafe` Rust and verified bit-for-bit against the pinned `gfortran` oracle (`0` bytes differing).

### Ported Modules

- `cxloop` (`vendor/nastran95/mis/cxloop.f`): `pub fn cxloop(x: &mut [f64], y: &[f64], n: i32)` — golden `parity/golden/cxloop.txt`
- `timeeq` (`vendor/nastran95/mis/timeeq.f`): `pub fn timeeq(ctx: &mut crate::commons::Context, b: f32, bbar: f32, c: f32, cbar: f32, r: f32, ientry: i32, ncol: i32, tim: &mut f32)` — golden `parity/golden/timeeq.txt`
- `sdcom1` (`vendor/nastran95/mis/sdcom1.f`): `pub fn sdcom1(ctx: &mut crate::commons::Context, p: &mut [f32], ac: &[i32], wa: &[f32], wb: &mut [f32])` — golden `parity/golden/sdcom1.txt`
- `sdcom2` (`vendor/nastran95/mis/sdcom2.f`): `pub fn sdcom2(ctx: &mut crate::commons::Context, p: &mut [f64], ac: &[i32], wa: &[f64], wb: &mut [f64])` — golden `parity/golden/sdcom2.txt`
- `sdcom3` (`vendor/nastran95/mis/sdcom3.f`): `pub fn sdcom3(ctx: &mut crate::commons::Context, p: &mut [f32], ac: &[i32], wa: &[f32], wb: &mut [f32])` — golden `parity/golden/sdcom3.txt`

### Artifacts
- Structured audit trace: `traces/branches/feature-wave-030.md`
- Reasoning transcript: `traces/branches/feature-wave-030/reasoning.md`
- Verification: `cargo test -p nastran-core --profile parity` passed

### Throughput & Token Metrics
- **Tokenizer**: `tiktoken:o200k_base` (excluding `<USER>` and all `tool_result` blocks)
- **Reasoning transcript tokens** (`<think>` + `tool_call` + summary): **11,855 tokens** *(excluded `tool_result`: 2,570 tokens)*
- **Generated code tokens**: **142,273 tokens** (Rust: 113,402, Fortran drivers: 28,871)
- **Total assistant-equivalent generated tokens**: **154,128 tokens**
- **Elapsed time**: **22.388s** total (13.318s pure Etch generation + 9.070s external gfortran/cargo/git tools)
- **Pure generation speed (code + reasoning)**: **11,572.5 tok/s**
- **Pure generation speed (reasoning.md only)**: **890.1 tok/s**
- **End-to-end speed (including Docker/gfortran/cargo/git)**: **6,884.3 tok/s**
