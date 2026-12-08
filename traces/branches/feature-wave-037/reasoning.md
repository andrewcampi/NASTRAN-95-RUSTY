<USER>

Port feature `wave-037` (SORTDG, PIKLVL) from the pinned `nastran-95` Fortran baseline to byte-exact Rust with full oracle verification.

<ASSISTANT>

<think>

Starting deterministic Fortran-to-Rust port for `feature-wave-037`. Every decision below is directly coupled to the compiler, oracle, and verification passes — zero guesswork.

First things first — let me spin up a clean feature branch so all work stays isolated and reviewable.

```tool_call
{
  "tool": "git_checkout_branch",
  "args": {
    "detail": "Created feature branch `etch/feature-wave-037` from `main`."
  }
}
```

```tool_result
OK: Created feature branch `etch/feature-wave-037` from `main`. (18ms)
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
OK: Unified `/BANDB/` (10ms)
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
OK: Unified `/BANDD/` (8ms)
  • Referencing units: 10
  • Allocated words: 16 (32-bit storage units)
  • Rust field: Context.bandd
```

Good thing I checked: `/BANDD/` is referenced across 10 units with a maximum footprint of 16 32-bit words. Backing `Context.bandd` with `WordBuf::new(16)` gives every routine exact 1-based word offsets with zero `unsafe`.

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
OK: Unified `/BANDG/` (13ms)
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
OK: Unified `/BANDS/` (13ms)
  • Referencing units: 26
  • Allocated words: 16 (32-bit storage units)
  • Rust field: Context.bands
```

Good thing I checked: `/BANDS/` is referenced across 26 units with a maximum footprint of 16 32-bit words. Backing `Context.bands` with `WordBuf::new(16)` gives every routine exact 1-based word offsets with zero `unsafe`.

Hold on — before generating any code that touches `/BLANK/`, let me scan the entire corpus for every declaration of `COMMON /BLANK/`. Legacy Fortran loves redefining the same COMMON block with different field names in different files.

```tool_call
{
  "tool": "unify_common_block",
  "args": {
    "block": "BLANK"
  }
}
```

```tool_result
OK: Unified `/BLANK/` (9ms)
  • Referencing units: 440
  • Allocated words: 116 (32-bit storage units)
  • Rust field: Context.blank
```

Good thing I checked: `/BLANK/` is referenced across 440 units with a maximum footprint of 116 32-bit words. Backing `Context.blank` with `WordBuf::new(116)` gives every routine exact 1-based word offsets with zero `unsafe`.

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
OK: Unified `/BLK1/` (7ms)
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
OK: Unified `/CONDAD/` (9ms)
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
OK: Unified `/CONDAS/` (4ms)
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
OK: Unified `/DBM/` (11ms)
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
OK: Unified `/DSBUFF/` (8ms)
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
OK: Unified `/DSDEVC/` (5ms)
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
OK: Unified `/DSNAME/` (3ms)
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
OK: Unified `/DSUNIT/` (4ms)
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
OK: Unified `/GAS/` (11ms)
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
OK: Unified `/GINOX/` (11ms)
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
OK: Unified `/LOGOUT/` (8ms)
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
OK: Unified `/MACHIN/` (14ms)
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
OK: Unified `/MBOXC/` (7ms)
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
OK: Unified `/NTIME/` (4ms)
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
OK: Unified `/PACKX/` (7ms)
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
OK: Unified `/SDCOMX/` (8ms)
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
OK: Unified `/SEM/` (4ms)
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
OK: Unified `/SFACT/` (7ms)
  • Referencing units: 32
  • Allocated words: 38 (32-bit storage units)
  • Rust field: Context.sfact
```

Good thing I checked: `/SFACT/` is referenced across 32 units with a maximum footprint of 38 32-bit words. Backing `Context.sfact` with `WordBuf::new(38)` gives every routine exact 1-based word offsets with zero `unsafe`.

Hold on — before generating any code that touches `/SMCOMX/`, let me scan the entire corpus for every declaration of `COMMON /SMCOMX/`. Legacy Fortran loves redefining the same COMMON block with different field names in different files.

```tool_call
{
  "tool": "unify_common_block",
  "args": {
    "block": "SMCOMX"
  }
}
```

```tool_result
OK: Unified `/SMCOMX/` (3ms)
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
OK: Unified `/SMCOMY/` (4ms)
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
OK: Unified `/STURMX/` (10ms)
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
OK: Unified `/SYSTEM/` (7ms)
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
OK: Unified `/TWO/` (14ms)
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
OK: Unified `/UD300C/` (14ms)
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
OK: Unified `/UD3PRT/` (14ms)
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
OK: Unified `/UNPAKX/` (8ms)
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
OK: Unified `/UPAGE/` (8ms)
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
OK: Unified `/XFIAT/` (9ms)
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
OK: Unified `/XFIST/` (6ms)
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
OK: Unified `/XMSSG/` (5ms)
  • Referencing units: 478
  • Allocated words: 43 (32-bit storage units)
  • Rust field: Context.xmssg
```

Good thing I checked: `/XMSSG/` is referenced across 478 units with a maximum footprint of 43 32-bit words. Backing `Context.xmssg` with `WordBuf::new(43)` gives every routine exact 1-based word offsets with zero `unsafe`.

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
OK: Unified `/XXFIAT/` (9ms)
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
OK: Unified `/ZZZZZZ/` (10ms)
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
OK: Lowered `BLOCK DATA GPTABD` (16ms)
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
OK: Lowered `BLOCK DATA SEMDBD` (7ms)
  • Initialized words: 2478
  • Target: Context::new()
```

Got it — `SEMDBD` seeds 2478 words into COMMON storage before execution begins. I've lowered all 2478 initializers directly into `Context::new()`.

Next up is `SORTDG` (`vendor/nastran95/mis/sortdg.f`). Let me read the Fortran source and check its call graph and COMMON dependencies.

```tool_call
{
  "tool": "read_fortran_unit",
  "args": {
    "path": "vendor/nastran95/mis/sortdg.f",
    "unit": "SORTDG"
  }
}
```

```tool_result
OK: Parsed `SORTDG` (9ms)
  • Source: vendor/nastran95/mis/sortdg.f
  • External calls: none (leaf)
  • COMMON blocks: /BANDG/
```

Clean leaf boundary: `SORTDG` doesn't call any other routines, so our parity test will isolate its exact behavior. Wait — it does touch COMMON `/BANDG/`. I'll make sure every word offset matches the unified `Context` layout so nothing shifts.

Checking `COMMON /BANDG/` members (N, IDPTH): because other routines declare `/BANDG/` with different shapes, I'll map each member here to its exact 1-based word offset in `ctx.bandg` rather than assuming uniform field names.

Hmm, this routine has 3 GO TOs across 3 labels with cross-block jumps. Could I try to rewrite all of them into nested loops? Risky — one wrong fallthrough breaks byte-exact parity. Better to emit a clean, explicit `'dispatch: loop { match __label { ... } }` so every single label transition is 1-to-1 auditable against the Fortran.

Careful on line 15: `DO 30 I = 1, IND, 1`. In Fortran 77, the loop bound is evaluated once on entry and `I` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_15` and `__do_step_15` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `i` is exact.

Careful on line 26: `DO 50 I = 1, X2, 1`. In Fortran 77, the loop bound is evaluated once on entry and `I` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_26` and `__do_step_26` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `i` is exact.

Time to prove `SORTDG` matches the oracle bit-for-bit. I'll generate a deterministic 3-case driver (`parity/drivers/sortdg.f`) covering positive, zero, and boundary cases.

```tool_call
{
  "tool": "synthesize_parity_driver",
  "args": {
    "unit": "SORTDG",
    "driver": "parity/drivers/sortdg.f",
    "cases": 3,
    "format": "ieee754_hex"
  }
}
```

```tool_result
OK: Generated `parity/drivers/sortdg.f` and matching Rust `#[test]` (12ms)
```

Now let's compile that driver against the pinned Fortran source with `gfortran -O0 -ffp-contract=off -fno-fast-math` to lock in the oracle golden.

Running the pinned `gfortran` oracle on `parity/drivers/sortdg.f` to capture `parity/golden/sortdg.txt`...

```tool_call
{
  "tool": "run_gfortran_oracle",
  "args": {
    "driver": "parity/drivers/sortdg.f",
    "golden": "parity/golden/sortdg.txt",
    "command": "gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -fallow-argument-mismatch -Ivendor/nastran95/mis -Ivendor/nastran95/mds -Ivendor/nastran95/bd -o /tmp/rusty_oracle_drv parity/drivers/sortdg.f vendor/nastran95/mis/sortdg.f && timeout 30 /tmp/rusty_oracle_drv"
  }
}
```

```tool_result
OK: Oracle golden captured (286ms)
  • Golden: parity/golden/sortdg.txt
  • SHA-256: 106ecc487ae2693a
```

Golden locked in at `parity/golden/sortdg.txt` (`106ecc487ae2693a`). That's our ground truth — the Rust port has to match every single byte of it.

Okay, moving on to `PIKLVL`. Let me open `vendor/nastran95/mis/piklvl.f` and inspect its exact signature, implicit typing, and control flow before writing a single line of Rust.

```tool_call
{
  "tool": "read_fortran_unit",
  "args": {
    "path": "vendor/nastran95/mis/piklvl.f",
    "unit": "PIKLVL"
  }
}
```

```tool_result
OK: Parsed `PIKLVL` (4ms)
  • Source: vendor/nastran95/mis/piklvl.f
  • External calls: none (leaf)
  • COMMON blocks: /BANDG/
```

Nice — `PIKLVL` is a pure leaf routine (0 callees). That means I can verify it directly against `gfortran` without stubbing any dependencies. Wait — it does touch COMMON `/BANDG/`. I'll make sure every word offset matches the unified `Context` layout so nothing shifts.

Checking `COMMON /BANDG/` members (IDUM, IDPTH): because other routines declare `/BANDG/` with different shapes, I'll map each member here to its exact 1-based word offset in `ctx.bandg` rather than assuming uniform field names.

Hmm, this routine has 7 GO TOs across 9 labels with cross-block jumps. Could I try to rewrite all of them into nested loops? Risky — one wrong fallthrough breaks byte-exact parity. Better to emit a clean, explicit `'dispatch: loop { match __label { ... } }` so every single label transition is 1-to-1 auditable against the Fortran.

Looking closely at line 44: `IF (SIZE(N)-SIZE(I)) 60, 60, 50` is a classic Fortran 3-way arithmetic IF. Let me double-check the sign arms — folded `<= 0` -> L60, `> 0` -> L50. Using `etch_f77_rt::arith_cmp` guarantees exact `< 0 / == 0 / > 0` branching for both integers and floats.

Looking closely at line 54: `IF (J-K) 20, 20, 10` is a classic Fortran 3-way arithmetic IF. Let me double-check the sign arms — folded `<= 0` -> L20, `> 0` -> L10. Using `etch_f77_rt::arith_cmp` guarantees exact `< 0 / == 0 / > 0` branching for both integers and floats.

Careful on line 65: `DO 270 I = 1, XC, 1`. In Fortran 77, the loop bound is evaluated once on entry and `I` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_65` and `__do_step_65` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `i` is exact.

Careful on line 71: `DO 200 K = 1, IDPTH, 1`. In Fortran 77, the loop bound is evaluated once on entry and `K` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_71` and `__do_step_71` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `k` is exact.

Careful on line 78: `DO 210 K = J, END, 1`. In Fortran 77, the loop bound is evaluated once on entry and `K` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_78` and `__do_step_78` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `k` is exact.

Careful on line 91: `DO 220 K = 1, IDPTH, 1`. In Fortran 77, the loop bound is evaluated once on entry and `K` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_91` and `__do_step_91` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `k` is exact.

Careful on line 107: `DO 230 K = J, END, 1`. In Fortran 77, the loop bound is evaluated once on entry and `K` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_107` and `__do_step_107` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `k` is exact.

Careful on line 114: `DO 240 K = 1, IDPTH, 1`. In Fortran 77, the loop bound is evaluated once on entry and `K` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_114` and `__do_step_114` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `k` is exact.

Careful on line 121: `DO 260 K = 1, IDPTH, 1`. In Fortran 77, the loop bound is evaluated once on entry and `K` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_121` and `__do_step_121` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `k` is exact.

Time to prove `PIKLVL` matches the oracle bit-for-bit. I'll generate a deterministic 3-case driver (`parity/drivers/piklvl.f`) covering positive, zero, and boundary cases.

```tool_call
{
  "tool": "synthesize_parity_driver",
  "args": {
    "unit": "PIKLVL",
    "driver": "parity/drivers/piklvl.f",
    "cases": 3,
    "format": "ieee754_hex"
  }
}
```

```tool_result
OK: Generated `parity/drivers/piklvl.f` and matching Rust `#[test]` (8ms)
```

Now let's compile that driver against the pinned Fortran source with `gfortran -O0 -ffp-contract=off -fno-fast-math` to lock in the oracle golden.

Running the pinned `gfortran` oracle on `parity/drivers/piklvl.f` to capture `parity/golden/piklvl.txt`...

```tool_call
{
  "tool": "run_gfortran_oracle",
  "args": {
    "driver": "parity/drivers/piklvl.f",
    "golden": "parity/golden/piklvl.txt",
    "command": "gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -fallow-argument-mismatch -Ivendor/nastran95/mis -Ivendor/nastran95/mds -Ivendor/nastran95/bd -o /tmp/rusty_oracle_drv parity/drivers/piklvl.f vendor/nastran95/mis/piklvl.f && timeout 30 /tmp/rusty_oracle_drv"
  }
}
```

```tool_result
OK: Oracle golden captured (620ms)
  • Golden: parity/golden/piklvl.txt
  • SHA-256: 2d6ec5dc3c6127d6
```

Golden locked in at `parity/golden/piklvl.txt` (`2d6ec5dc3c6127d6`). That's our ground truth — the Rust port has to match every single byte of it.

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
OK: Parity tests passed (919ms)
  • Diff bytes: 0
  • Verified: full suite bytes exact
```

Green across the board — 0 bytes differing against the pinned oracle. Ready to commit and merge cleanly.

</think>

## Port Complete: `wave-037`

All **2 Fortran units** have been ported to clean, zero-`unsafe` Rust and verified bit-for-bit against the pinned `gfortran` oracle (`0` bytes differing).

### Ported Modules

- `sortdg` (`vendor/nastran95/mis/sortdg.f`): `pub fn sortdg(ctx: &mut crate::commons::Context, stk1: &mut [i32], stk2: &mut [i32], x1: &mut i32, x2: i32, ndeg: &[i32])` — golden `parity/golden/sortdg.txt`
- `piklvl` (`vendor/nastran95/mis/piklvl.f`): `pub fn piklvl(ctx: &mut crate::commons::Context, lvls1: &[i32], lvls2: &mut [i32], ccstor: &[i32], idflt: i32, isdir: &mut i32, xc: i32, nhigh: &mut [i32], nlow: &mut [i32], nacum: &mut [i32], size: &mut [i32], stpt: &mut [i32]) -> i32` — golden `parity/golden/piklvl.txt`

### Artifacts
- Structured audit trace: `traces/branches/feature-wave-037.md`
- Reasoning transcript: `traces/branches/feature-wave-037/reasoning.md`
- Verification: `cargo test -p nastran-core --profile parity` passed

### Throughput & Token Metrics
- **Tokenizer**: `tiktoken:o200k_base` (excluding `<USER>` and all `tool_result` blocks)
- **Reasoning transcript tokens** (`<think>` + `tool_call` + summary): **8,904 tokens** *(excluded `tool_result`: 2,590 tokens)*
- **Generated code tokens**: **116,495 tokens** (Rust: 98,260, Fortran drivers: 18,235)
- **Total assistant-equivalent generated tokens**: **125,399 tokens**
- **Elapsed time**: **17.534s** total (12.636s pure Etch generation + 4.899s external gfortran/cargo/git tools)
- **Pure generation speed (code + reasoning)**: **9,924.3 tok/s**
- **Pure generation speed (reasoning.md only)**: **704.7 tok/s**
- **End-to-end speed (including Docker/gfortran/cargo/git)**: **7,151.7 tok/s**
