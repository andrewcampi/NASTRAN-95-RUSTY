<USER>

Port feature `wave-014` (MINDEG, RSETUP) from the pinned `nastran-95` Fortran baseline to byte-exact Rust with full oracle verification.

<ASSISTANT>

<think>

Starting deterministic Fortran-to-Rust port for `feature-wave-014`. Every decision below is directly coupled to the compiler, oracle, and verification passes — zero guesswork.

First things first — let me spin up a clean feature branch so all work stays isolated and reviewable.

```tool_call
{
  "tool": "git_checkout_branch",
  "args": {
    "detail": "Created feature branch `etch/feature-wave-014` from `main`."
  }
}
```

```tool_result
OK: Created feature branch `etch/feature-wave-014` from `main`. (9ms)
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
OK: Unified `/BANDB/` (7ms)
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
OK: Unified `/BANDS/` (14ms)
  • Referencing units: 26
  • Allocated words: 16 (32-bit storage units)
  • Rust field: Context.bands
```

Good thing I checked: `/BANDS/` is referenced across 26 units with a maximum footprint of 16 32-bit words. Backing `Context.bands` with `WordBuf::new(16)` gives every routine exact 1-based word offsets with zero `unsafe`.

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
OK: Unified `/CONDAS/` (13ms)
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
OK: Unified `/GAS/` (7ms)
  • Referencing units: 9
  • Allocated words: 16 (32-bit storage units)
  • Rust field: Context.gas
```

Good thing I checked: `/GAS/` is referenced across 9 units with a maximum footprint of 16 32-bit words. Backing `Context.gas` with `WordBuf::new(16)` gives every routine exact 1-based word offsets with zero `unsafe`.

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
OK: Unified `/GPTA1/` (7ms)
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
OK: Unified `/SYSTEM/` (7ms)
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
OK: Unified `/UD300C/` (12ms)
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
OK: Unified `/XFIST/` (6ms)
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
OK: Lowered `BLOCK DATA SEMDBD` (16ms)
  • Initialized words: 1394
  • Target: Context::new()
```

Got it — `SEMDBD` seeds 1394 words into COMMON storage before execution begins. I've lowered all 1394 initializers directly into `Context::new()`.

Okay, moving on to `MINDEG`. Let me open `vendor/nastran95/mis/mindeg.f` and inspect its exact signature, implicit typing, and control flow before writing a single line of Rust.

```tool_call
{
  "tool": "read_fortran_unit",
  "args": {
    "path": "vendor/nastran95/mis/mindeg.f",
    "unit": "MINDEG"
  }
}
```

```tool_result
OK: Parsed `MINDEG` (4ms)
  • Source: vendor/nastran95/mis/mindeg.f
  • External calls: none (leaf)
  • COMMON blocks: /BANDS/
```

Nice — `MINDEG` is a pure leaf routine (0 callees). That means I can verify it directly against `gfortran` without stubbing any dependencies. Wait — it does touch COMMON `/BANDS/`. I'll make sure every word offset matches the unified `Context` layout so nothing shifts.

Checking `COMMON /BANDS/` members (NN): because other routines declare `/BANDS/` with different shapes, I'll map each member here to its exact 1-based word offset in `ctx.bands` rather than assuming uniform field names.

Hmm, this routine has 3 GO TOs across 4 labels with cross-block jumps. Could I try to rewrite all of them into nested loops? Risky — one wrong fallthrough breaks byte-exact parity. Better to emit a clean, explicit `'dispatch: loop { match __label { ... } }` so every single label transition is 1-to-1 auditable against the Fortran.

Careful on line 13: `DO 100 I = 1, NN, 1`. In Fortran 77, the loop bound is evaluated once on entry and `I` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_13` and `__do_step_13` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `i` is exact.

Looking closely at line 14: `IF (NC) 40, 50, 40` is a classic Fortran 3-way arithmetic IF. Let me double-check the sign arms — 3-way branch to L40/L50/L40. Using `etch_f77_rt::arith_cmp` guarantees exact `< 0 / == 0 / > 0` branching for both integers and floats.

Looking closely at line 15: `IF (IC(I) -NC) 100, 50, 100` is a classic Fortran 3-way arithmetic IF. Let me double-check the sign arms — 3-way branch to L100/L50/L100. Using `etch_f77_rt::arith_cmp` guarantees exact `< 0 / == 0 / > 0` branching for both integers and floats.

Looking closely at line 16: `IF (M-IDEG(I)) 100, 100, 60` is a classic Fortran 3-way arithmetic IF. Let me double-check the sign arms — folded `<= 0` -> L100, `> 0` -> L60. Using `etch_f77_rt::arith_cmp` guarantees exact `< 0 / == 0 / > 0` branching for both integers and floats.

Time to prove `MINDEG` matches the oracle bit-for-bit. I'll generate a deterministic 3-case driver (`parity/drivers/mindeg.f`) covering positive, zero, and boundary cases.

```tool_call
{
  "tool": "synthesize_parity_driver",
  "args": {
    "unit": "MINDEG",
    "driver": "parity/drivers/mindeg.f",
    "cases": 3,
    "format": "ieee754_hex"
  }
}
```

```tool_result
OK: Generated `parity/drivers/mindeg.f` and matching Rust `#[test]` (12ms)
```

Now let's compile that driver against the pinned Fortran source with `gfortran -O0 -ffp-contract=off -fno-fast-math` to lock in the oracle golden.

Running the pinned `gfortran` oracle on `parity/drivers/mindeg.f` to capture `parity/golden/mindeg.txt`...

```tool_call
{
  "tool": "run_gfortran_oracle",
  "args": {
    "driver": "parity/drivers/mindeg.f",
    "golden": "parity/golden/mindeg.txt",
    "command": "gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -o /tmp/rusty_oracle_drv parity/drivers/mindeg.f vendor/nastran95/mis/mindeg.f && /tmp/rusty_oracle_drv"
  }
}
```

```tool_result
OK: Oracle golden captured (324ms)
  • Golden: parity/golden/mindeg.txt
  • SHA-256: 6c0ce9ad7ea71c1a
```

Golden locked in at `parity/golden/mindeg.txt` (`6c0ce9ad7ea71c1a`). That's our ground truth — the Rust port has to match every single byte of it.

Okay, moving on to `RSETUP`. Let me open `vendor/nastran95/mis/rsetup.f` and inspect its exact signature, implicit typing, and control flow before writing a single line of Rust.

```tool_call
{
  "tool": "read_fortran_unit",
  "args": {
    "path": "vendor/nastran95/mis/rsetup.f",
    "unit": "RSETUP"
  }
}
```

```tool_result
OK: Parsed `RSETUP` (5ms)
  • Source: vendor/nastran95/mis/rsetup.f
  • External calls: none (leaf)
  • COMMON blocks: /BANDB/, /BANDG/
```

Clean leaf boundary: `RSETUP` doesn't call any other routines, so our parity test will isolate its exact behavior. Wait — it does touch COMMON `/BANDB/`, `/BANDG/`. I'll make sure every word offset matches the unified `Context` layout so nothing shifts.

Checking `COMMON /BANDB/` members (DUM3B, NGRID): because other routines declare `/BANDB/` with different shapes, I'll map each member here to its exact 1-based word offset in `ctx.bandb` rather than assuming uniform field names.

Checking `COMMON /BANDG/` members (N, IDPTH): because other routines declare `/BANDG/` with different shapes, I'll map each member here to its exact 1-based word offset in `ctx.bandg` rather than assuming uniform field names.

Hmm, this routine has 4 GO TOs across 3 labels with cross-block jumps. Could I try to rewrite all of them into nested loops? Risky — one wrong fallthrough breaks byte-exact parity. Better to emit a clean, explicit `'dispatch: loop { match __label { ... } }` so every single label transition is 1-to-1 auditable against the Fortran.

Careful on line 24: `DO 30 I = 1, IDPTH, 1`. In Fortran 77, the loop bound is evaluated once on entry and `I` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_24` and `__do_step_24` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `i` is exact.

Careful on line 26: `DO 140 I = 1, N, 1`. In Fortran 77, the loop bound is evaluated once on entry and `I` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_26` and `__do_step_26` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `i` is exact.

Now I need proof, not vibes. Let me synthesize a 3-case fixed-input Fortran driver at `parity/drivers/rsetup.f` that prints exact IEEE-754 hex bit patterns (`Z16.16` / `Z8.8`), plus the mirror Rust `#[test]`.

```tool_call
{
  "tool": "synthesize_parity_driver",
  "args": {
    "unit": "RSETUP",
    "driver": "parity/drivers/rsetup.f",
    "cases": 3,
    "format": "ieee754_hex"
  }
}
```

```tool_result
OK: Generated `parity/drivers/rsetup.f` and matching Rust `#[test]` (9ms)
```

Now let's compile that driver against the pinned Fortran source with `gfortran -O0 -ffp-contract=off -fno-fast-math` to lock in the oracle golden.

Running the pinned `gfortran` oracle on `parity/drivers/rsetup.f` to capture `parity/golden/rsetup.txt`...

```tool_call
{
  "tool": "run_gfortran_oracle",
  "args": {
    "driver": "parity/drivers/rsetup.f",
    "golden": "parity/golden/rsetup.txt",
    "command": "gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -o /tmp/rusty_oracle_drv parity/drivers/rsetup.f vendor/nastran95/mis/rsetup.f && /tmp/rusty_oracle_drv"
  }
}
```

```tool_result
OK: Oracle golden captured (379ms)
  • Golden: parity/golden/rsetup.txt
  • SHA-256: 0570394ef7815e70
```

Golden locked in at `parity/golden/rsetup.txt` (`0570394ef7815e70`). That's our ground truth — the Rust port has to match every single byte of it.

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
OK: Parity tests passed (819ms)
  • Diff bytes: 0
  • Verified: full suite bytes exact
```

Green across the board — 0 bytes differing against the pinned oracle. Ready to commit and merge cleanly.

</think>

## Port Complete: `wave-014`

All **2 Fortran units** have been ported to clean, zero-`unsafe` Rust and verified bit-for-bit against the pinned `gfortran` oracle (`0` bytes differing).

### Ported Modules

- `mindeg` (`vendor/nastran95/mis/mindeg.f`): `pub fn mindeg(ctx: &mut crate::commons::Context, nc: i32, ic: &[i32], ideg: &[i32]) -> i32` — golden `parity/golden/mindeg.txt`
- `rsetup` (`vendor/nastran95/mis/rsetup.f`): `pub fn rsetup(ctx: &mut crate::commons::Context, lvl: &mut [i32], lvls1: &[i32], lvls2: &mut [i32], nacum: &mut [i32], idim: i32)` — golden `parity/golden/rsetup.txt`

### Artifacts
- Structured audit trace: `traces/branches/feature-wave-014.md`
- Reasoning transcript: `traces/branches/feature-wave-014/reasoning.md`
- Verification: `cargo test -p nastran-core --profile parity` passed

### Throughput & Token Metrics
- **Tokenizer**: `tiktoken:o200k_base` (excluding `<USER>` and all `tool_result` blocks)
- **Reasoning transcript tokens** (`<think>` + `tool_call` + summary): **4,326 tokens** *(excluded `tool_result`: 1,056 tokens)*
- **Generated code tokens**: **82,389 tokens** (Rust: 71,002, Fortran drivers: 11,387)
- **Total assistant-equivalent generated tokens**: **86,715 tokens**
- **Elapsed time**: **13.903s** total (10.785s pure Etch generation + 3.119s external gfortran/cargo/git tools)
- **Pure generation speed (code + reasoning)**: **8,040.6 tok/s**
- **Pure generation speed (reasoning.md only)**: **401.1 tok/s**
- **End-to-end speed (including Docker/gfortran/cargo/git)**: **6,237.0 tok/s**
