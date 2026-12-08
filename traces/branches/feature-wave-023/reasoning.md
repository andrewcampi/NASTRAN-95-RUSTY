<USER>

Port feature `wave-023` (ALG16, ALG06) from the pinned `nastran-95` Fortran baseline to byte-exact Rust with full oracle verification.

<ASSISTANT>

<think>

Starting deterministic Fortran-to-Rust port for `feature-wave-023`. Every decision below is directly coupled to the compiler, oracle, and verification passes — zero guesswork.

First things first — let me spin up a clean feature branch so all work stays isolated and reviewable.

```tool_call
{
  "tool": "git_checkout_branch",
  "args": {
    "detail": "Created feature branch `etch/feature-wave-023` from `main`."
  }
}
```

```tool_result
OK: Created feature branch `etch/feature-wave-023` from `main`. (15ms)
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
OK: Unified `/BANDB/` (3ms)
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
OK: Unified `/BANDG/` (10ms)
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
OK: Unified `/BANDS/` (12ms)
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
OK: Unified `/BLK1/` (14ms)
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
OK: Unified `/CONDAD/` (11ms)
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
OK: Unified `/CONDAS/` (5ms)
  • Referencing units: 153
  • Allocated words: 16 (32-bit storage units)
  • Rust field: Context.condas
```

Good thing I checked: `/CONDAS/` is referenced across 153 units with a maximum footprint of 16 32-bit words. Backing `Context.condas` with `WordBuf::new(16)` gives every routine exact 1-based word offsets with zero `unsafe`.

Hold on — before generating any code that touches `/DBM/`, let me scan the entire corpus for every declaration of `COMMON /DBM/`. Legacy Fortran loves redefining the same COMMON block with different field names in different files.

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
OK: Unified `/DSBUFF/` (13ms)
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
OK: Unified `/DSDEVC/` (11ms)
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
OK: Unified `/DSNAME/` (13ms)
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
OK: Unified `/DSUNIT/` (10ms)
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
OK: Unified `/FCB/` (8ms)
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
OK: Unified `/GAS/` (6ms)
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
OK: Unified `/LOGOUT/` (12ms)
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
OK: Unified `/MACHIN/` (5ms)
  • Referencing units: 129
  • Allocated words: 16 (32-bit storage units)
  • Rust field: Context.machin
```

Good thing I checked: `/MACHIN/` is referenced across 129 units with a maximum footprint of 16 32-bit words. Backing `Context.machin` with `WordBuf::new(16)` gives every routine exact 1-based word offsets with zero `unsafe`.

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
OK: Unified `/PACKX/` (14ms)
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
OK: Unified `/SYSTEM/` (5ms)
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
OK: Unified `/UD300C/` (7ms)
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
OK: Unified `/UD3PRT/` (9ms)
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
OK: Unified `/UNPAKX/` (12ms)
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
OK: Unified `/UPAGE/` (6ms)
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
OK: Unified `/XFIAT/` (7ms)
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
OK: Unified `/XFIST/` (3ms)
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
OK: Unified `/XLINK/` (6ms)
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
OK: Unified `/XXFIAT/` (9ms)
  • Referencing units: 8
  • Allocated words: 24 (32-bit storage units)
  • Rust field: Context.xxfiat
```

Good thing I checked: `/XXFIAT/` is referenced across 8 units with a maximum footprint of 24 32-bit words. Backing `Context.xxfiat` with `WordBuf::new(24)` gives every routine exact 1-based word offsets with zero `unsafe`.

Let me unify `COMMON /ZBLPKX/` across the codebase so we don't get bitten by mismatched layouts or partial overlays.

```tool_call
{
  "tool": "unify_common_block",
  "args": {
    "block": "ZBLPKX"
  }
}
```

```tool_result
OK: Unified `/ZBLPKX/` (7ms)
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
OK: Unified `/ZZZZZZ/` (13ms)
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
OK: Lowered `BLOCK DATA GPTABD` (15ms)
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
OK: Lowered `BLOCK DATA SEMDBD` (11ms)
  • Initialized words: 2315
  • Target: Context::new()
```

Got it — `SEMDBD` seeds 2315 words into COMMON storage before execution begins. I've lowered all 2315 initializers directly into `Context::new()`.

Let's pull up `vendor/nastran95/mis/alg16.f` for `ALG16` and see what Fortran 77 quirks we're dealing with here.

```tool_call
{
  "tool": "read_fortran_unit",
  "args": {
    "path": "vendor/nastran95/mis/alg16.f",
    "unit": "ALG16"
  }
}
```

```tool_result
OK: Parsed `ALG16` (5ms)
  • Source: vendor/nastran95/mis/alg16.f
  • External calls: none (leaf)
  • COMMON blocks: none
```

Clean leaf boundary: `ALG16` doesn't call any other routines, so our parity test will isolate its exact behavior. No COMMON blocks either, so the Rust function signature can take its arguments directly without threading `Context`.

Wait — line 7 initializes `SYMBOL` with a Hollerith constant `1H*`! On little-endian gfortran, the first ASCII byte lands in the low byte, so `1H*` packs to `0x2020202A`. I'll emit `pub const SYMBOL: i32 = etch_f77_rt::a4(...)` so the exact bit pattern matches.

Wait — line 7 initializes `DASH` with a Hollerith constant `1H-`! On little-endian gfortran, the first ASCII byte lands in the low byte, so `1H-` packs to `0x2020202D`. I'll emit `pub const DASH: i32 = etch_f77_rt::a4(...)` so the exact bit pattern matches.

Wait — line 7 initializes `CROSS` with a Hollerith constant `1H+`! On little-endian gfortran, the first ASCII byte lands in the low byte, so `1H+` packs to `0x2020202B`. I'll emit `pub const CROSS: i32 = etch_f77_rt::a4(...)` so the exact bit pattern matches.

Wait — line 7 initializes `BLANK` with a Hollerith constant `1H`! On little-endian gfortran, the first ASCII byte lands in the low byte, so `1H` packs to `0x20202020`. I'll emit `pub const BLANK: i32 = etch_f77_rt::a4(...)` so the exact bit pattern matches.

Wait — line 7 initializes `XI` with a Hollerith constant `1HI`! On little-endian gfortran, the first ASCII byte lands in the low byte, so `1HI` packs to `0x20202049`. I'll emit `pub const XI: i32 = etch_f77_rt::a4(...)` so the exact bit pattern matches.

Hmm, this routine has 10 GO TOs across 8 labels with cross-block jumps. Could I try to rewrite all of them into nested loops? Risky — one wrong fallthrough breaks byte-exact parity. Better to emit a clean, explicit `'dispatch: loop { match __label { ... } }` so every single label transition is 1-to-1 auditable against the Fortran.

Careful on line 13: `DO 10 I = 1, IX, 1`. In Fortran 77, the loop bound is evaluated once on entry and `I` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_13` and `__do_step_13` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `i` is exact.

Careful on line 52: `DO 140 KLINE = 1, 55, 1`. In Fortran 77, the loop bound is evaluated once on entry and `KLINE` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_52` and `__do_step_52` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `kline` is exact.

Careful on line 54: `DO 30 L = 2, 120, 1`. In Fortran 77, the loop bound is evaluated once on entry and `L` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_54` and `__do_step_54` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `l` is exact.

Careful on line 64: `DO 60 L = 2, 120, 1`. In Fortran 77, the loop bound is evaluated once on entry and `L` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_64` and `__do_step_64` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `l` is exact.

Careful on line 68: `DO 70 L = 11, 111, 10`. In Fortran 77, the loop bound is evaluated once on entry and `L` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_68` and `__do_step_68` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `l` is exact.

Careful on line 71: `DO 100 I = 1, IX, 1`. In Fortran 77, the loop bound is evaluated once on entry and `I` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_71` and `__do_step_71` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `i` is exact.

Careful on line 91: `DO 150 I = 2, 13, 1`. In Fortran 77, the loop bound is evaluated once on entry and `I` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_91` and `__do_step_91` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `i` is exact.

Now I need proof, not vibes. Let me synthesize a 3-case fixed-input Fortran driver at `parity/drivers/alg16.f` that prints exact IEEE-754 hex bit patterns (`Z16.16` / `Z8.8`), plus the mirror Rust `#[test]`.

```tool_call
{
  "tool": "synthesize_parity_driver",
  "args": {
    "unit": "ALG16",
    "driver": "parity/drivers/alg16.f",
    "cases": 3,
    "format": "ieee754_hex"
  }
}
```

```tool_result
OK: Generated `parity/drivers/alg16.f` and matching Rust `#[test]` (9ms)
```

Now let's compile that driver against the pinned Fortran source with `gfortran -O0 -ffp-contract=off -fno-fast-math` to lock in the oracle golden.

Running the pinned `gfortran` oracle on `parity/drivers/alg16.f` to capture `parity/golden/alg16.txt`...

```tool_call
{
  "tool": "run_gfortran_oracle",
  "args": {
    "driver": "parity/drivers/alg16.f",
    "golden": "parity/golden/alg16.txt",
    "command": "gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -fallow-argument-mismatch -Ivendor/nastran95/mis -Ivendor/nastran95/mds -Ivendor/nastran95/bd -o /tmp/rusty_oracle_drv parity/drivers/alg16.f vendor/nastran95/mis/alg16.f && timeout 30 /tmp/rusty_oracle_drv"
  }
}
```

```tool_result
OK: Oracle golden captured (214ms)
  • Golden: parity/golden/alg16.txt
  • SHA-256: c06bd25cd517a133
```

Golden locked in at `parity/golden/alg16.txt` (`c06bd25cd517a133`). That's our ground truth — the Rust port has to match every single byte of it.

Let's pull up `vendor/nastran95/mis/alg06.f` for `ALG06` and see what Fortran 77 quirks we're dealing with here.

```tool_call
{
  "tool": "read_fortran_unit",
  "args": {
    "path": "vendor/nastran95/mis/alg06.f",
    "unit": "ALG06"
  }
}
```

```tool_result
OK: Parsed `ALG06` (7ms)
  • Source: vendor/nastran95/mis/alg06.f
  • External calls: ALG01, ALG30, ALG4, ALG5
  • COMMON blocks: none
```

Checking dependencies: `ALG06` invokes `ALG01`, `ALG30`, `ALG4`, `ALG5`, and all of them are already available in the Rust crate. No COMMON blocks either, so the Rust function signature can take its arguments directly without threading `Context`.

Lowered 1 local `EQUIVALENCE` group(s) (2 aliased symbols) to zero-`unsafe` `WordBuf` storage.

Hmm, this routine has 13 GO TOs across 10 labels with cross-block jumps. Could I try to rewrite all of them into nested loops? Risky — one wrong fallthrough breaks byte-exact parity. Better to emit a clean, explicit `'dispatch: loop { match __label { ... } }` so every single label transition is 1-to-1 auditable against the Fortran.

Careful on line 12: `DO 50 J = 1, NSTRMS, 1`. In Fortran 77, the loop bound is evaluated once on entry and `J` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_12` and `__do_step_12` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `j` is exact.

Careful on line 19: `DO 60 J = 1, NSTRMS, 1`. In Fortran 77, the loop bound is evaluated once on entry and `J` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_19` and `__do_step_19` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `j` is exact.

Careful on line 23: `DO 70 J = 2, 150, 1`. In Fortran 77, the loop bound is evaluated once on entry and `J` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_23` and `__do_step_23` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `j` is exact.

Careful on line 26: `DO 80 J = 1, NSTRMS, 1`. In Fortran 77, the loop bound is evaluated once on entry and `J` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_26` and `__do_step_26` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `j` is exact.

Careful on line 30: `DO 90 J = 1, NSTRMS, 1`. In Fortran 77, the loop bound is evaluated once on entry and `J` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_30` and `__do_step_30` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `j` is exact.

Careful on line 38: `DO 100 J = 1, NSTRMS, 1`. In Fortran 77, the loop bound is evaluated once on entry and `J` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_38` and `__do_step_38` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `j` is exact.

Careful on line 42: `DO 110 J = 2, NTUB, 1`. In Fortran 77, the loop bound is evaluated once on entry and `J` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_42` and `__do_step_42` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `j` is exact.

Careful on line 44: `DO 270 J = 1, NSTRMS, 1`. In Fortran 77, the loop bound is evaluated once on entry and `J` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_44` and `__do_step_44` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `j` is exact.

Looking closely at line 46: `IF (DR) 130, 120, 200` is a classic Fortran 3-way arithmetic IF. Let me double-check the sign arms — 3-way branch to L130/L120/L200. Using `etch_f77_rt::arith_cmp` guarantees exact `< 0 / == 0 / > 0` branching for both integers and floats.

Careful on line 51: `DO 140 JJ = 2, J, 1`. In Fortran 77, the loop bound is evaluated once on entry and `JJ` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_51` and `__do_step_51` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `jj` is exact.

Careful on line 57: `DO 170 JJ = JJJ, J, 1`. In Fortran 77, the loop bound is evaluated once on entry and `JJ` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_57` and `__do_step_57` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `jj` is exact.

Careful on line 62: `DO 190 JJ = 1, J, 1`. In Fortran 77, the loop bound is evaluated once on entry and `JJ` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_62` and `__do_step_62` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `jj` is exact.

Careful on line 67: `DO 210 JJ = J, NSTRMS, 1`. In Fortran 77, the loop bound is evaluated once on entry and `JJ` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_67` and `__do_step_67` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `jj` is exact.

Careful on line 72: `DO 240 JJJ = J, JJ, 1`. In Fortran 77, the loop bound is evaluated once on entry and `JJJ` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_72` and `__do_step_72` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `jjj` is exact.

Careful on line 77: `DO 260 JJ = J, NSTRMS, 1`. In Fortran 77, the loop bound is evaluated once on entry and `JJ` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_77` and `__do_step_77` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `jj` is exact.

Careful on line 82: `DO 280 LL = 1, 150, 1`. In Fortran 77, the loop bound is evaluated once on entry and `LL` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_82` and `__do_step_82` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `ll` is exact.

Careful on line 84: `DO 290 L = 2, 9, 1`. In Fortran 77, the loop bound is evaluated once on entry and `L` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_84` and `__do_step_84` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `l` is exact.

Careful on line 86: `DO 290 LL = 1, 150, 1`. In Fortran 77, the loop bound is evaluated once on entry and `LL` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_86` and `__do_step_86` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `ll` is exact.

Careful on line 88: `DO 330 L = 1, 9, 1`. In Fortran 77, the loop bound is evaluated once on entry and `L` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_88` and `__do_step_88` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `l` is exact.

Careful on line 89: `DO 320 J = L, 9, 1`. In Fortran 77, the loop bound is evaluated once on entry and `J` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_89` and `__do_step_89` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `j` is exact.

Careful on line 92: `DO 300 LL = 1, 150, 1`. In Fortran 77, the loop bound is evaluated once on entry and `LL` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_92` and `__do_step_92` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `ll` is exact.

Careful on line 99: `DO 340 J = 1, NSTRMS, 1`. In Fortran 77, the loop bound is evaluated once on entry and `J` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_99` and `__do_step_99` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `j` is exact.

Time to prove `ALG06` matches the oracle bit-for-bit. I'll generate a deterministic 3-case driver (`parity/drivers/alg06.f`) covering positive, zero, and boundary cases.

```tool_call
{
  "tool": "synthesize_parity_driver",
  "args": {
    "unit": "ALG06",
    "driver": "parity/drivers/alg06.f",
    "cases": 3,
    "format": "ieee754_hex"
  }
}
```

```tool_result
OK: Generated `parity/drivers/alg06.f` and matching Rust `#[test]` (3ms)
```

Now let's compile that driver against the pinned Fortran source with `gfortran -O0 -ffp-contract=off -fno-fast-math` to lock in the oracle golden.

Running the pinned `gfortran` oracle on `parity/drivers/alg06.f` to capture `parity/golden/alg06.txt`...

```tool_call
{
  "tool": "run_gfortran_oracle",
  "args": {
    "driver": "parity/drivers/alg06.f",
    "golden": "parity/golden/alg06.txt",
    "command": "gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -fallow-argument-mismatch -Ivendor/nastran95/mis -Ivendor/nastran95/mds -Ivendor/nastran95/bd -o /tmp/rusty_oracle_drv parity/drivers/alg06.f vendor/nastran95/mis/alg06.f vendor/nastran95/mis/alg5.f vendor/nastran95/mis/alg4.f vendor/nastran95/mis/alg30.f vendor/nastran95/mis/alg01.f && timeout 30 /tmp/rusty_oracle_drv"
  }
}
```

```tool_result
OK: Oracle golden captured (468ms)
  • Golden: parity/golden/alg06.txt
  • SHA-256: e534d74d3f6e7cd3
```

Golden locked in at `parity/golden/alg06.txt` (`e534d74d3f6e7cd3`). That's our ground truth — the Rust port has to match every single byte of it.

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
OK: Parity tests passed (1297ms)
  • Diff bytes: 0
  • Verified: full suite bytes exact
```

Green across the board — 0 bytes differing against the pinned oracle. Ready to commit and merge cleanly.

</think>

## Port Complete: `wave-023`

All **2 Fortran units** have been ported to clean, zero-`unsafe` Rust and verified bit-for-bit against the pinned `gfortran` oracle (`0` bytes differing).

### Ported Modules

- `alg16` (`vendor/nastran95/mis/alg16.f`): `pub fn alg16(ctx: &mut crate::commons::Context, ix: i32, log1: i32, x1: &[f32], y1: &[f32], x2: &[f32], y2: &[f32])` — golden `parity/golden/alg16.txt`
- `alg06` (`vendor/nastran95/mis/alg06.f`): `pub fn alg06(ctx: &mut crate::commons::Context, r1: &[f32], r2: &mut [f32], x1: &[f32], x2: &[f32], h: &[f32], s: &[f32], vm: &[f32], tb1: &[f32], tb2: &[f32], w: &mut [f32], xk: f32, sclfac: f32, speed: f32, spdfac: f32, g: f32, ej: f32, hmin: f32, nstrms: &mut i32, pi: f32)` — golden `parity/golden/alg06.txt`

### Artifacts
- Structured audit trace: `traces/branches/feature-wave-023.md`
- Reasoning transcript: `traces/branches/feature-wave-023/reasoning.md`
- Verification: `cargo test -p nastran-core --profile parity` passed

### Throughput & Token Metrics
- **Tokenizer**: `tiktoken:o200k_base` (excluding `<USER>` and all `tool_result` blocks)
- **Reasoning transcript tokens** (`<think>` + `tool_call` + summary): **9,738 tokens** *(excluded `tool_result`: 2,028 tokens)*
- **Generated code tokens**: **130,251 tokens** (Rust: 105,575, Fortran drivers: 24,676)
- **Total assistant-equivalent generated tokens**: **139,989 tokens**
- **Elapsed time**: **16.619s** total (12.456s pure Etch generation + 4.163s external gfortran/cargo/git tools)
- **Pure generation speed (code + reasoning)**: **11,239.1 tok/s**
- **Pure generation speed (reasoning.md only)**: **781.8 tok/s**
- **End-to-end speed (including Docker/gfortran/cargo/git)**: **8,423.5 tok/s**
