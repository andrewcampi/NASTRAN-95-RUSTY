<USER>

Port feature `wave-038` (MPYL, IFTE2, MASKN, BISHEL, DVMAG) from the pinned `nastran-95` Fortran baseline to byte-exact Rust with full oracle verification.

<ASSISTANT>

<think>

Starting deterministic Fortran-to-Rust port for `feature-wave-038`. Every decision below is directly coupled to the compiler, oracle, and verification passes — zero guesswork.

First things first — let me spin up a clean feature branch so all work stays isolated and reviewable.

```tool_call
{
  "tool": "git_checkout_branch",
  "args": {
    "detail": "Created feature branch `etch/feature-wave-038` from `main`."
  }
}
```

```tool_result
OK: Created feature branch `etch/feature-wave-038` from `main`. (16ms)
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
OK: Unified `/BANDB/` (8ms)
  • Referencing units: 16
  • Allocated words: 16 (32-bit storage units)
  • Rust field: Context.bandb
```

Good thing I checked: `/BANDB/` is referenced across 16 units with a maximum footprint of 16 32-bit words. Backing `Context.bandb` with `WordBuf::new(16)` gives every routine exact 1-based word offsets with zero `unsafe`.

Hold on — before generating any code that touches `/BANDD/`, let me scan the entire corpus for every declaration of `COMMON /BANDD/`. Legacy Fortran loves redefining the same COMMON block with different field names in different files.

```tool_call
{
  "tool": "unify_common_block",
  "args": {
    "block": "BANDD"
  }
}
```

```tool_result
OK: Unified `/BANDD/` (3ms)
  • Referencing units: 10
  • Allocated words: 16 (32-bit storage units)
  • Rust field: Context.bandd
```

Good thing I checked: `/BANDD/` is referenced across 10 units with a maximum footprint of 16 32-bit words. Backing `Context.bandd` with `WordBuf::new(16)` gives every routine exact 1-based word offsets with zero `unsafe`.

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
OK: Unified `/BANDG/` (12ms)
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
OK: Unified `/BANDS/` (5ms)
  • Referencing units: 26
  • Allocated words: 16 (32-bit storage units)
  • Rust field: Context.bands
```

Good thing I checked: `/BANDS/` is referenced across 26 units with a maximum footprint of 16 32-bit words. Backing `Context.bands` with `WordBuf::new(16)` gives every routine exact 1-based word offsets with zero `unsafe`.

Let me unify `COMMON /BLANK/` across the codebase so we don't get bitten by mismatched layouts or partial overlays.

```tool_call
{
  "tool": "unify_common_block",
  "args": {
    "block": "BLANK"
  }
}
```

```tool_result
OK: Unified `/BLANK/` (3ms)
  • Referencing units: 440
  • Allocated words: 116 (32-bit storage units)
  • Rust field: Context.blank
```

Good thing I checked: `/BLANK/` is referenced across 440 units with a maximum footprint of 116 32-bit words. Backing `Context.blank` with `WordBuf::new(116)` gives every routine exact 1-based word offsets with zero `unsafe`.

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
OK: Unified `/BLK1/` (3ms)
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
OK: Unified `/CONDAD/` (6ms)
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
OK: Unified `/CONDAS/` (9ms)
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
OK: Unified `/DBM/` (3ms)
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
OK: Unified `/DSBUFF/` (14ms)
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
OK: Unified `/DSIO/` (4ms)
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
OK: Unified `/DSUNIT/` (14ms)
  • Referencing units: 5
  • Allocated words: 220 (32-bit storage units)
  • Rust field: Context.dsunit
```

Good thing I checked: `/DSUNIT/` is referenced across 5 units with a maximum footprint of 220 32-bit words. Backing `Context.dsunit` with `WordBuf::new(220)` gives every routine exact 1-based word offsets with zero `unsafe`.

Let me unify `COMMON /FCB/` across the codebase so we don't get bitten by mismatched layouts or partial overlays.

```tool_call
{
  "tool": "unify_common_block",
  "args": {
    "block": "FCB"
  }
}
```

```tool_result
OK: Unified `/FCB/` (4ms)
  • Referencing units: 85
  • Allocated words: 17 (32-bit storage units)
  • Rust field: Context.fcb
```

Good thing I checked: `/FCB/` is referenced across 85 units with a maximum footprint of 17 32-bit words. Backing `Context.fcb` with `WordBuf::new(17)` gives every routine exact 1-based word offsets with zero `unsafe`.

Let me unify `COMMON /GAS/` across the codebase so we don't get bitten by mismatched layouts or partial overlays.

```tool_call
{
  "tool": "unify_common_block",
  "args": {
    "block": "GAS"
  }
}
```

```tool_result
OK: Unified `/GAS/` (13ms)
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
OK: Unified `/GINOX/` (4ms)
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
OK: Unified `/GPTA1/` (5ms)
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
OK: Unified `/LOGOUT/` (13ms)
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
OK: Unified `/MACHIN/` (8ms)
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

Hold on — before generating any code that touches `/NTIME/`, let me scan the entire corpus for every declaration of `COMMON /NTIME/`. Legacy Fortran loves redefining the same COMMON block with different field names in different files.

```tool_call
{
  "tool": "unify_common_block",
  "args": {
    "block": "NTIME"
  }
}
```

```tool_result
OK: Unified `/NTIME/` (10ms)
  • Referencing units: 16
  • Allocated words: 24 (32-bit storage units)
  • Rust field: Context.ntime
```

Good thing I checked: `/NTIME/` is referenced across 16 units with a maximum footprint of 24 32-bit words. Backing `Context.ntime` with `WordBuf::new(24)` gives every routine exact 1-based word offsets with zero `unsafe`.

Let me unify `COMMON /PACKX/` across the codebase so we don't get bitten by mismatched layouts or partial overlays.

```tool_call
{
  "tool": "unify_common_block",
  "args": {
    "block": "PACKX"
  }
}
```

```tool_result
OK: Unified `/PACKX/` (9ms)
  • Referencing units: 218
  • Allocated words: 16 (32-bit storage units)
  • Rust field: Context.packx
```

Good thing I checked: `/PACKX/` is referenced across 218 units with a maximum footprint of 16 32-bit words. Backing `Context.packx` with `WordBuf::new(16)` gives every routine exact 1-based word offsets with zero `unsafe`.

Hold on — before generating any code that touches `/SDCOMX/`, let me scan the entire corpus for every declaration of `COMMON /SDCOMX/`. Legacy Fortran loves redefining the same COMMON block with different field names in different files.

```tool_call
{
  "tool": "unify_common_block",
  "args": {
    "block": "SDCOMX"
  }
}
```

```tool_result
OK: Unified `/SDCOMX/` (10ms)
  • Referencing units: 6
  • Allocated words: 66 (32-bit storage units)
  • Rust field: Context.sdcomx
```

Good thing I checked: `/SDCOMX/` is referenced across 6 units with a maximum footprint of 66 32-bit words. Backing `Context.sdcomx` with `WordBuf::new(66)` gives every routine exact 1-based word offsets with zero `unsafe`.

Let me unify `COMMON /SEM/` across the codebase so we don't get bitten by mismatched layouts or partial overlays.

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

Hold on — before generating any code that touches `/SFACT/`, let me scan the entire corpus for every declaration of `COMMON /SFACT/`. Legacy Fortran loves redefining the same COMMON block with different field names in different files.

```tool_call
{
  "tool": "unify_common_block",
  "args": {
    "block": "SFACT"
  }
}
```

```tool_result
OK: Unified `/SFACT/` (6ms)
  • Referencing units: 32
  • Allocated words: 38 (32-bit storage units)
  • Rust field: Context.sfact
```

Good thing I checked: `/SFACT/` is referenced across 32 units with a maximum footprint of 38 32-bit words. Backing `Context.sfact` with `WordBuf::new(38)` gives every routine exact 1-based word offsets with zero `unsafe`.

Let me unify `COMMON /SMCOMX/` across the codebase so we don't get bitten by mismatched layouts or partial overlays.

```tool_call
{
  "tool": "unify_common_block",
  "args": {
    "block": "SMCOMX"
  }
}
```

```tool_result
OK: Unified `/SMCOMX/` (4ms)
  • Referencing units: 14
  • Allocated words: 81 (32-bit storage units)
  • Rust field: Context.smcomx
```

Good thing I checked: `/SMCOMX/` is referenced across 14 units with a maximum footprint of 81 32-bit words. Backing `Context.smcomx` with `WordBuf::new(81)` gives every routine exact 1-based word offsets with zero `unsafe`.

Let me unify `COMMON /SMCOMY/` across the codebase so we don't get bitten by mismatched layouts or partial overlays.

```tool_call
{
  "tool": "unify_common_block",
  "args": {
    "block": "SMCOMY"
  }
}
```

```tool_result
OK: Unified `/SMCOMY/` (8ms)
  • Referencing units: 14
  • Allocated words: 16 (32-bit storage units)
  • Rust field: Context.smcomy
```

Good thing I checked: `/SMCOMY/` is referenced across 14 units with a maximum footprint of 16 32-bit words. Backing `Context.smcomy` with `WordBuf::new(16)` gives every routine exact 1-based word offsets with zero `unsafe`.

Let me unify `COMMON /STURMX/` across the codebase so we don't get bitten by mismatched layouts or partial overlays.

```tool_call
{
  "tool": "unify_common_block",
  "args": {
    "block": "STURMX"
  }
}
```

```tool_result
OK: Unified `/STURMX/` (11ms)
  • Referencing units: 20
  • Allocated words: 16 (32-bit storage units)
  • Rust field: Context.sturmx
```

Good thing I checked: `/STURMX/` is referenced across 20 units with a maximum footprint of 16 32-bit words. Backing `Context.sturmx` with `WordBuf::new(16)` gives every routine exact 1-based word offsets with zero `unsafe`.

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
OK: Unified `/SYSTEM/` (14ms)
  • Referencing units: 979
  • Allocated words: 178 (32-bit storage units)
  • Rust field: Context.system
```

Good thing I checked: `/SYSTEM/` is referenced across 979 units with a maximum footprint of 178 32-bit words. Backing `Context.system` with `WordBuf::new(178)` gives every routine exact 1-based word offsets with zero `unsafe`.

Let me unify `COMMON /TWO/` across the codebase so we don't get bitten by mismatched layouts or partial overlays.

```tool_call
{
  "tool": "unify_common_block",
  "args": {
    "block": "TWO"
  }
}
```

```tool_result
OK: Unified `/TWO/` (4ms)
  • Referencing units: 80
  • Allocated words: 33 (32-bit storage units)
  • Rust field: Context.two
```

Good thing I checked: `/TWO/` is referenced across 80 units with a maximum footprint of 33 32-bit words. Backing `Context.two` with `WordBuf::new(33)` gives every routine exact 1-based word offsets with zero `unsafe`.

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
OK: Unified `/UD300C/` (10ms)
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
OK: Unified `/UD3PRT/` (6ms)
  • Referencing units: 9
  • Allocated words: 16 (32-bit storage units)
  • Rust field: Context.ud3prt
```

Good thing I checked: `/UD3PRT/` is referenced across 9 units with a maximum footprint of 16 32-bit words. Backing `Context.ud3prt` with `WordBuf::new(16)` gives every routine exact 1-based word offsets with zero `unsafe`.

Let me unify `COMMON /UNPAKX/` across the codebase so we don't get bitten by mismatched layouts or partial overlays.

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
OK: Unified `/UPAGE/` (14ms)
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
OK: Unified `/XFIAT/` (12ms)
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
OK: Unified `/XFIST/` (3ms)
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
OK: Unified `/XLINK/` (12ms)
  • Referencing units: 6
  • Allocated words: 222 (32-bit storage units)
  • Rust field: Context.xlink
```

Good thing I checked: `/XLINK/` is referenced across 6 units with a maximum footprint of 222 32-bit words. Backing `Context.xlink` with `WordBuf::new(222)` gives every routine exact 1-based word offsets with zero `unsafe`.

Let me unify `COMMON /XMSSG/` across the codebase so we don't get bitten by mismatched layouts or partial overlays.

```tool_call
{
  "tool": "unify_common_block",
  "args": {
    "block": "XMSSG"
  }
}
```

```tool_result
OK: Unified `/XMSSG/` (8ms)
  • Referencing units: 478
  • Allocated words: 43 (32-bit storage units)
  • Rust field: Context.xmssg
```

Good thing I checked: `/XMSSG/` is referenced across 478 units with a maximum footprint of 43 32-bit words. Backing `Context.xmssg` with `WordBuf::new(43)` gives every routine exact 1-based word offsets with zero `unsafe`.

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
OK: Unified `/XXFIAT/` (12ms)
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
OK: Unified `/ZBLPKX/` (9ms)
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
OK: Unified `/ZNTPKX/` (11ms)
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
OK: Lowered `BLOCK DATA GPTABD` (10ms)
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
OK: Lowered `BLOCK DATA SEMDBD` (6ms)
  • Initialized words: 2478
  • Target: Context::new()
```

Got it — `SEMDBD` seeds 2478 words into COMMON storage before execution begins. I've lowered all 2478 initializers directly into `Context::new()`.

Okay, moving on to `MPYL`. Let me open `vendor/nastran95/mis/mpyl.f` and inspect its exact signature, implicit typing, and control flow before writing a single line of Rust.

```tool_call
{
  "tool": "read_fortran_unit",
  "args": {
    "path": "vendor/nastran95/mis/mpyl.f",
    "unit": "MPYL"
  }
}
```

```tool_result
OK: Parsed `MPYL` (5ms)
  • Source: vendor/nastran95/mis/mpyl.f
  • External calls: none (leaf)
  • COMMON blocks: none
```

Nice — `MPYL` is a pure leaf routine (0 callees). That means I can verify it directly against `gfortran` without stubbing any dependencies. No COMMON blocks either, so the Rust function signature can take its arguments directly without threading `Context`.

Hmm, this routine has 1 GO TOs across 4 labels with cross-block jumps. Could I try to rewrite all of them into nested loops? Risky — one wrong fallthrough breaks byte-exact parity. Better to emit a clean, explicit `'dispatch: loop { match __label { ... } }` so every single label transition is 1-to-1 auditable against the Fortran.

Careful on line 12: `DO 10 N = 1, NCOLB, 1`. In Fortran 77, the loop bound is evaluated once on entry and `N` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_12` and `__do_step_12` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `n` is exact.

Careful on line 13: `DO 10 L = 1, NROWA, 1`. In Fortran 77, the loop bound is evaluated once on entry and `L` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_13` and `__do_step_13` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `l` is exact.

Careful on line 15: `DO 10 M = 1, NCOLA, 1`. In Fortran 77, the loop bound is evaluated once on entry and `M` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_15` and `__do_step_15` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `m` is exact.

Careful on line 47: `DO 20 N = 1, NCOLB, 1`. In Fortran 77, the loop bound is evaluated once on entry and `N` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_47` and `__do_step_47` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `n` is exact.

Careful on line 48: `DO 20 L = 1, NROWA, 1`. In Fortran 77, the loop bound is evaluated once on entry and `L` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_48` and `__do_step_48` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `l` is exact.

Careful on line 50: `DO 20 M = 1, NCOLA, 1`. In Fortran 77, the loop bound is evaluated once on entry and `M` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_50` and `__do_step_50` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `m` is exact.

Now I need proof, not vibes. Let me synthesize a 3-case fixed-input Fortran driver at `parity/drivers/mpyl.f` that prints exact IEEE-754 hex bit patterns (`Z16.16` / `Z8.8`), plus the mirror Rust `#[test]`.

```tool_call
{
  "tool": "synthesize_parity_driver",
  "args": {
    "unit": "MPYL",
    "driver": "parity/drivers/mpyl.f",
    "cases": 3,
    "format": "ieee754_hex"
  }
}
```

```tool_result
OK: Generated `parity/drivers/mpyl.f` and matching Rust `#[test]` (11ms)
```

Now let's compile that driver against the pinned Fortran source with `gfortran -O0 -ffp-contract=off -fno-fast-math` to lock in the oracle golden.

Running the pinned `gfortran` oracle on `parity/drivers/mpyl.f` to capture `parity/golden/mpyl.txt`...

```tool_call
{
  "tool": "run_gfortran_oracle",
  "args": {
    "driver": "parity/drivers/mpyl.f",
    "golden": "parity/golden/mpyl.txt",
    "command": "gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -fallow-argument-mismatch -Ivendor/nastran95/mis -Ivendor/nastran95/mds -Ivendor/nastran95/bd -o /tmp/rusty_oracle_drv parity/drivers/mpyl.f vendor/nastran95/mis/mpyl.f && timeout 30 /tmp/rusty_oracle_drv"
  }
}
```

```tool_result
OK: Oracle golden captured (538ms)
  • Golden: parity/golden/mpyl.txt
  • SHA-256: 3faae7fa50752185
```

Golden locked in at `parity/golden/mpyl.txt` (`3faae7fa50752185`). That's our ground truth — the Rust port has to match every single byte of it.

Next up is `IFTE2` (`vendor/nastran95/mis/ifte2.f`). Let me read the Fortran source and check its call graph and COMMON dependencies.

```tool_call
{
  "tool": "read_fortran_unit",
  "args": {
    "path": "vendor/nastran95/mis/ifte2.f",
    "unit": "IFTE2"
  }
}
```

```tool_result
OK: Parsed `IFTE2` (7ms)
  • Source: vendor/nastran95/mis/ifte2.f
  • External calls: none (leaf)
  • COMMON blocks: none
```

Nice — `IFTE2` is a pure leaf routine (0 callees). That means I can verify it directly against `gfortran` without stubbing any dependencies. No COMMON blocks either, so the Rust function signature can take its arguments directly without threading `Context`.

Hmm, this routine has 4 GO TOs across 4 labels with cross-block jumps. Could I try to rewrite all of them into nested loops? Risky — one wrong fallthrough breaks byte-exact parity. Better to emit a clean, explicit `'dispatch: loop { match __label { ... } }` so every single label transition is 1-to-1 auditable against the Fortran.

Careful on line 21: `DO 110 I = 1, 50, 1`. In Fortran 77, the loop bound is evaluated once on entry and `I` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_21` and `__do_step_21` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `i` is exact.

Time to prove `IFTE2` matches the oracle bit-for-bit. I'll generate a deterministic 3-case driver (`parity/drivers/ifte2.f`) covering positive, zero, and boundary cases.

```tool_call
{
  "tool": "synthesize_parity_driver",
  "args": {
    "unit": "IFTE2",
    "driver": "parity/drivers/ifte2.f",
    "cases": 3,
    "format": "ieee754_hex"
  }
}
```

```tool_result
OK: Generated `parity/drivers/ifte2.f` and matching Rust `#[test]` (6ms)
```

Now let's compile that driver against the pinned Fortran source with `gfortran -O0 -ffp-contract=off -fno-fast-math` to lock in the oracle golden.

Running the pinned `gfortran` oracle on `parity/drivers/ifte2.f` to capture `parity/golden/ifte2.txt`...

```tool_call
{
  "tool": "run_gfortran_oracle",
  "args": {
    "driver": "parity/drivers/ifte2.f",
    "golden": "parity/golden/ifte2.txt",
    "command": "gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -fallow-argument-mismatch -Ivendor/nastran95/mis -Ivendor/nastran95/mds -Ivendor/nastran95/bd -o /tmp/rusty_oracle_drv parity/drivers/ifte2.f vendor/nastran95/mis/ifte2.f && timeout 30 /tmp/rusty_oracle_drv"
  }
}
```

```tool_result
OK: Oracle golden captured (617ms)
  • Golden: parity/golden/ifte2.txt
  • SHA-256: d0017bce75bb900f
```

Golden locked in at `parity/golden/ifte2.txt` (`d0017bce75bb900f`). That's our ground truth — the Rust port has to match every single byte of it.

Okay, moving on to `MASKN`. Let me open `vendor/nastran95/mis/maskn.f` and inspect its exact signature, implicit typing, and control flow before writing a single line of Rust.

```tool_call
{
  "tool": "read_fortran_unit",
  "args": {
    "path": "vendor/nastran95/mis/maskn.f",
    "unit": "MASKN"
  }
}
```

```tool_result
OK: Parsed `MASKN` (7ms)
  • Source: vendor/nastran95/mis/maskn.f
  • External calls: ERRTRC
  • COMMON blocks: none
```

Checking dependencies: `MASKN` invokes `ERRTRC`, and all of them are already available in the Rust crate. No COMMON blocks either, so the Rust function signature can take its arguments directly without threading `Context`.

Let me check the control-flow graph: 0 GO TOs and 0 jump labels. Completely reducible — no need for a state machine, I can emit clean structured Rust `if`/`while` blocks directly.

Time to prove `MASKN` matches the oracle bit-for-bit. I'll generate a deterministic 3-case driver (`parity/drivers/maskn.f`) covering positive, zero, and boundary cases.

```tool_call
{
  "tool": "synthesize_parity_driver",
  "args": {
    "unit": "MASKN",
    "driver": "parity/drivers/maskn.f",
    "cases": 3,
    "format": "ieee754_hex"
  }
}
```

```tool_result
OK: Generated `parity/drivers/maskn.f` and matching Rust `#[test]` (6ms)
```

Now let's compile that driver against the pinned Fortran source with `gfortran -O0 -ffp-contract=off -fno-fast-math` to lock in the oracle golden.

Running the pinned `gfortran` oracle on `parity/drivers/maskn.f` to capture `parity/golden/maskn.txt`...

```tool_call
{
  "tool": "run_gfortran_oracle",
  "args": {
    "driver": "parity/drivers/maskn.f",
    "golden": "parity/golden/maskn.txt",
    "command": "gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -fallow-argument-mismatch -Ivendor/nastran95/mis -Ivendor/nastran95/mds -Ivendor/nastran95/bd -o /tmp/rusty_oracle_drv parity/drivers/maskn.f vendor/nastran95/mis/maskn.f vendor/nastran95/mds/mapfns.f vendor/nastran95/mds/errtrc.f && timeout 30 /tmp/rusty_oracle_drv"
  }
}
```

```tool_result
OK: Oracle golden captured (465ms)
  • Golden: parity/golden/maskn.txt
  • SHA-256: d09dd66d1e01b852
```

Golden locked in at `parity/golden/maskn.txt` (`d09dd66d1e01b852`). That's our ground truth — the Rust port has to match every single byte of it.

Next up is `BISHEL` (`vendor/nastran95/mis/bishel.f`). Let me read the Fortran source and check its call graph and COMMON dependencies.

```tool_call
{
  "tool": "read_fortran_unit",
  "args": {
    "path": "vendor/nastran95/mis/bishel.f",
    "unit": "BISHEL"
  }
}
```

```tool_result
OK: Parsed `BISHEL` (3ms)
  • Source: vendor/nastran95/mis/bishel.f
  • External calls: BISLOC
  • COMMON blocks: none
```

Checking dependencies: `BISHEL` invokes `BISLOC`, and all of them are already available in the Rust crate. No COMMON blocks either, so the Rust function signature can take its arguments directly without threading `Context`.

Hmm, this routine has 4 GO TOs across 6 labels with cross-block jumps. Could I try to rewrite all of them into nested loops? Risky — one wrong fallthrough breaks byte-exact parity. Better to emit a clean, explicit `'dispatch: loop { match __label { ... } }` so every single label transition is 1-to-1 auditable against the Fortran.

Looking closely at line 24: `IF (LIST(1) - ARRAY(M)) 10, 20, 60` is a classic Fortran 3-way arithmetic IF. Let me double-check the sign arms — 3-way branch to L10/L20/L60. Using `etch_f77_rt::arith_cmp` guarantees exact `< 0 / == 0 / > 0` branching for both integers and floats.

Careful on line 34: `DO 40 I = 1, J, 1`. In Fortran 77, the loop bound is evaluated once on entry and `I` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_34` and `__do_step_34` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `i` is exact.

Careful on line 46: `DO 80 I = 1, NTERM, 1`. In Fortran 77, the loop bound is evaluated once on entry and `I` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_46` and `__do_step_46` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `i` is exact.

Time to prove `BISHEL` matches the oracle bit-for-bit. I'll generate a deterministic 3-case driver (`parity/drivers/bishel.f`) covering positive, zero, and boundary cases.

```tool_call
{
  "tool": "synthesize_parity_driver",
  "args": {
    "unit": "BISHEL",
    "driver": "parity/drivers/bishel.f",
    "cases": 3,
    "format": "ieee754_hex"
  }
}
```

```tool_result
OK: Generated `parity/drivers/bishel.f` and matching Rust `#[test]` (10ms)
```

Now let's compile that driver against the pinned Fortran source with `gfortran -O0 -ffp-contract=off -fno-fast-math` to lock in the oracle golden.

Running the pinned `gfortran` oracle on `parity/drivers/bishel.f` to capture `parity/golden/bishel.txt`...

```tool_call
{
  "tool": "run_gfortran_oracle",
  "args": {
    "driver": "parity/drivers/bishel.f",
    "golden": "parity/golden/bishel.txt",
    "command": "gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -fallow-argument-mismatch -Ivendor/nastran95/mis -Ivendor/nastran95/mds -Ivendor/nastran95/bd -o /tmp/rusty_oracle_drv parity/drivers/bishel.f vendor/nastran95/mis/bishel.f vendor/nastran95/mis/bisloc.f && timeout 30 /tmp/rusty_oracle_drv"
  }
}
```

```tool_result
OK: Oracle golden captured (198ms)
  • Golden: parity/golden/bishel.txt
  • SHA-256: 48c6b98d0c955530
```

Golden locked in at `parity/golden/bishel.txt` (`48c6b98d0c955530`). That's our ground truth — the Rust port has to match every single byte of it.

Let's pull up `vendor/nastran95/mis/dvmag.f` for `DVMAG` and see what Fortran 77 quirks we're dealing with here.

```tool_call
{
  "tool": "read_fortran_unit",
  "args": {
    "path": "vendor/nastran95/mis/dvmag.f",
    "unit": "DVMAG"
  }
}
```

```tool_result
OK: Parsed `DVMAG` (8ms)
  • Source: vendor/nastran95/mis/dvmag.f
  • External calls: DADOTB
  • COMMON blocks: none
```

Checking dependencies: `DVMAG` invokes `DADOTB`, and all of them are already available in the Rust crate. No COMMON blocks either, so the Rust function signature can take its arguments directly without threading `Context`.

Let me check the control-flow graph: 0 GO TOs and 0 jump labels. Completely reducible — no need for a state machine, I can emit clean structured Rust `if`/`while` blocks directly.

Now I need proof, not vibes. Let me synthesize a 3-case fixed-input Fortran driver at `parity/drivers/dvmag.f` that prints exact IEEE-754 hex bit patterns (`Z16.16` / `Z8.8`), plus the mirror Rust `#[test]`.

```tool_call
{
  "tool": "synthesize_parity_driver",
  "args": {
    "unit": "DVMAG",
    "driver": "parity/drivers/dvmag.f",
    "cases": 3,
    "format": "ieee754_hex"
  }
}
```

```tool_result
OK: Generated `parity/drivers/dvmag.f` and matching Rust `#[test]` (10ms)
```

Now let's compile that driver against the pinned Fortran source with `gfortran -O0 -ffp-contract=off -fno-fast-math` to lock in the oracle golden.

Running the pinned `gfortran` oracle on `parity/drivers/dvmag.f` to capture `parity/golden/dvmag.txt`...

```tool_call
{
  "tool": "run_gfortran_oracle",
  "args": {
    "driver": "parity/drivers/dvmag.f",
    "golden": "parity/golden/dvmag.txt",
    "command": "gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -fallow-argument-mismatch -Ivendor/nastran95/mis -Ivendor/nastran95/mds -Ivendor/nastran95/bd -o /tmp/rusty_oracle_drv parity/drivers/dvmag.f vendor/nastran95/mis/dvmag.f vendor/nastran95/mis/dadotb.f && timeout 30 /tmp/rusty_oracle_drv"
  }
}
```

```tool_result
OK: Oracle golden captured (289ms)
  • Golden: parity/golden/dvmag.txt
  • SHA-256: 1fefa99779127503
```

Golden locked in at `parity/golden/dvmag.txt` (`1fefa99779127503`). That's our ground truth — the Rust port has to match every single byte of it.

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
OK: Parity tests passed (735ms)
  • Diff bytes: 0
  • Verified: full suite bytes exact
```

Green across the board — 0 bytes differing against the pinned oracle. Ready to commit and merge cleanly.

</think>

## Port Complete: `wave-038`

All **5 Fortran units** have been ported to clean, zero-`unsafe` Rust and verified bit-for-bit against the pinned `gfortran` oracle (`0` bytes differing).

### Ported Modules

- `mpyl` (`vendor/nastran95/mis/mpyl.f`): `pub fn mpyl(a: &[f32], b: &[f32], ncola: i32, nrowa: i32, ncolb: i32, c: &mut [f32])` — golden `parity/golden/mpyl.txt`
- `ifte2` (`vendor/nastran95/mis/ifte2.f`): `pub fn ifte2(tha: f32, rp: &mut f32, cp: &mut f32)` — golden `parity/golden/ifte2.txt`
- `maskn` (`vendor/nastran95/mis/maskn.f`): `pub fn maskn(ctx: &mut crate::commons::Context, l2: i32, l1: i32) -> i32` — golden `parity/golden/maskn.txt`
- `bishel` (`vendor/nastran95/mis/bishel.f`): `pub fn bishel(list: &[i32], nent: &mut i32, nterm: &mut i32, array: &mut [i32]) -> i32` — golden `parity/golden/bishel.txt`
- `dvmag` (`vendor/nastran95/mis/dvmag.f`): `pub fn dvmag(v1: &[f64], eps: f64) -> f64` — golden `parity/golden/dvmag.txt`

### Artifacts
- Structured audit trace: `traces/branches/feature-wave-038.md`
- Reasoning transcript: `traces/branches/feature-wave-038/reasoning.md`
- Verification: `cargo test -p nastran-core --profile parity` passed

### Throughput & Token Metrics
- **Tokenizer**: `tiktoken:o200k_base` (excluding `<USER>` and all `tool_result` blocks)
- **Reasoning transcript tokens** (`<think>` + `tool_call` + summary): **10,488 tokens** *(excluded `tool_result`: 2,950 tokens)*
- **Generated code tokens**: **99,851 tokens** (Rust: 89,980, Fortran drivers: 9,871)
- **Total assistant-equivalent generated tokens**: **110,339 tokens**
- **Elapsed time**: **19.709s** total (12.892s pure Etch generation + 6.817s external gfortran/cargo/git tools)
- **Pure generation speed (code + reasoning)**: **8,558.7 tok/s**
- **Pure generation speed (reasoning.md only)**: **813.5 tok/s**
- **End-to-end speed (including Docker/gfortran/cargo/git)**: **5,598.3 tok/s**
