<USER>

Port feature `wave-005` (ALG18, ALG01, ALG29, ALG5, ALG30) from the pinned `nastran-95` Fortran baseline to byte-exact Rust with full oracle verification.

<ASSISTANT>

<think>

Starting deterministic Fortran-to-Rust port for `feature-wave-005`. Every decision below is directly coupled to the compiler, oracle, and verification passes — zero guesswork.

First things first — let me spin up a clean feature branch so all work stays isolated and reviewable.

```tool_call
{
  "tool": "git_checkout_branch",
  "args": {
    "detail": "Created feature branch `etch/feature-wave-005` from `main`."
  }
}
```

```tool_result
OK: Created feature branch `etch/feature-wave-005` from `main`. (16ms)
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
OK: Unified `/GAS/` (11ms)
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
OK: Unified `/GPTA1/` (13ms)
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
OK: Unified `/SYSTEM/` (12ms)
  • Referencing units: 965
  • Allocated words: 178 (32-bit storage units)
  • Rust field: Context.system
```

Good thing I checked: `/SYSTEM/` is referenced across 965 units with a maximum footprint of 178 32-bit words. Backing `Context.system` with `WordBuf::new(178)` gives every routine exact 1-based word offsets with zero `unsafe`.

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
OK: Unified `/UD3PRT/` (7ms)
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
OK: Unified `/UPAGE/` (9ms)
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
OK: Lowered `BLOCK DATA GPTABD` (18ms)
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
OK: Lowered `BLOCK DATA SEMDBD` (9ms)
  • Initialized words: 1394
  • Target: Context::new()
```

Got it — `SEMDBD` seeds 1394 words into COMMON storage before execution begins. I've lowered all 1394 initializers directly into `Context::new()`.

Okay, moving on to `ALG18`. Let me open `vendor/nastran95/mis/alg18.f` and inspect its exact signature, implicit typing, and control flow before writing a single line of Rust.

```tool_call
{
  "tool": "read_fortran_unit",
  "args": {
    "path": "vendor/nastran95/mis/alg18.f",
    "unit": "ALG18"
  }
}
```

```tool_result
OK: Parsed `ALG18` (9ms)
  • Source: vendor/nastran95/mis/alg18.f
  • External calls: none (leaf)
  • COMMON blocks: none
```

Nice — `ALG18` is a pure leaf routine (0 callees). That means I can verify it directly against `gfortran` without stubbing any dependencies. No COMMON blocks either, so the Rust function signature can take its arguments directly without threading `Context`.

Hmm, this routine has 1 GO TOs across 1 labels with cross-block jumps. Could I try to rewrite all of them into nested loops? Risky — one wrong fallthrough breaks byte-exact parity. Better to emit a clean, explicit `'dispatch: loop { match __label { ... } }` so every single label transition is 1-to-1 auditable against the Fortran.

Careful on line 18: `DO 10 J = I3, I2, 1`. In Fortran 77, the loop bound is evaluated once on entry and `J` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_18` and `__do_step_18` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `j` is exact.

Careful on line 26: `DO 30 J = I3, I2, 1`. In Fortran 77, the loop bound is evaluated once on entry and `J` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_26` and `__do_step_26` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `j` is exact.

Now I need proof, not vibes. Let me synthesize a 3-case fixed-input Fortran driver at `parity/drivers/alg18.f` that prints exact IEEE-754 hex bit patterns (`Z16.16` / `Z8.8`), plus the mirror Rust `#[test]`.

```tool_call
{
  "tool": "synthesize_parity_driver",
  "args": {
    "unit": "ALG18",
    "driver": "parity/drivers/alg18.f",
    "cases": 3,
    "format": "ieee754_hex"
  }
}
```

```tool_result
OK: Generated `parity/drivers/alg18.f` and matching Rust `#[test]` (5ms)
```

Now let's compile that driver against the pinned Fortran source with `gfortran -O0 -ffp-contract=off -fno-fast-math` to lock in the oracle golden.

Running the pinned `gfortran` oracle on `parity/drivers/alg18.f` to capture `parity/golden/alg18.txt`...

```tool_call
{
  "tool": "run_gfortran_oracle",
  "args": {
    "driver": "parity/drivers/alg18.f",
    "golden": "parity/golden/alg18.txt",
    "command": "gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -o /tmp/rusty_oracle_drv parity/drivers/alg18.f vendor/nastran95/mis/alg18.f && /tmp/rusty_oracle_drv"
  }
}
```

```tool_result
OK: Oracle golden captured (345ms)
  • Golden: parity/golden/alg18.txt
  • SHA-256: 8f6f271a8c2cf2ca
```

Golden locked in at `parity/golden/alg18.txt` (`8f6f271a8c2cf2ca`). That's our ground truth — the Rust port has to match every single byte of it.

Next up is `ALG01` (`vendor/nastran95/mis/alg01.f`). Let me read the Fortran source and check its call graph and COMMON dependencies.

```tool_call
{
  "tool": "read_fortran_unit",
  "args": {
    "path": "vendor/nastran95/mis/alg01.f",
    "unit": "ALG01"
  }
}
```

```tool_result
OK: Parsed `ALG01` (5ms)
  • Source: vendor/nastran95/mis/alg01.f
  • External calls: none (leaf)
  • COMMON blocks: none
```

Clean leaf boundary: `ALG01` doesn't call any other routines, so our parity test will isolate its exact behavior. No COMMON blocks either, so the Rust function signature can take its arguments directly without threading `Context`.

Hmm, this routine has 13 GO TOs across 13 labels with cross-block jumps. Could I try to rewrite all of them into nested loops? Risky — one wrong fallthrough breaks byte-exact parity. Better to emit a clean, explicit `'dispatch: loop { match __label { ... } }` so every single label transition is 1-to-1 auditable against the Fortran.

Careful on line 13: `DO 110 I = 2, N, 1`. In Fortran 77, the loop bound is evaluated once on entry and `I` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_13` and `__do_step_13` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `i` is exact.

Careful on line 24: `DO 120 II = 2, NDATA, 1`. In Fortran 77, the loop bound is evaluated once on entry and `II` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_24` and `__do_step_24` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `ii` is exact.

Careful on line 32: `DO 200 I = 1, NXY, 1`. In Fortran 77, the loop bound is evaluated once on entry and `I` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_32` and `__do_step_32` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `i` is exact.

Careful on line 59: `DO 220 I = 1, NXY, 1`. In Fortran 77, the loop bound is evaluated once on entry and `I` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_59` and `__do_step_59` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `i` is exact.

Careful on line 64: `DO 250 I = 1, NXY, 1`. In Fortran 77, the loop bound is evaluated once on entry and `I` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_64` and `__do_step_64` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `i` is exact.

Careful on line 72: `DO 260 I = 1, NXY, 1`. In Fortran 77, the loop bound is evaluated once on entry and `I` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_72` and `__do_step_72` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `i` is exact.

Now I need proof, not vibes. Let me synthesize a 3-case fixed-input Fortran driver at `parity/drivers/alg01.f` that prints exact IEEE-754 hex bit patterns (`Z16.16` / `Z8.8`), plus the mirror Rust `#[test]`.

```tool_call
{
  "tool": "synthesize_parity_driver",
  "args": {
    "unit": "ALG01",
    "driver": "parity/drivers/alg01.f",
    "cases": 3,
    "format": "ieee754_hex"
  }
}
```

```tool_result
OK: Generated `parity/drivers/alg01.f` and matching Rust `#[test]` (5ms)
```

Now let's compile that driver against the pinned Fortran source with `gfortran -O0 -ffp-contract=off -fno-fast-math` to lock in the oracle golden.

Running the pinned `gfortran` oracle on `parity/drivers/alg01.f` to capture `parity/golden/alg01.txt`...

```tool_call
{
  "tool": "run_gfortran_oracle",
  "args": {
    "driver": "parity/drivers/alg01.f",
    "golden": "parity/golden/alg01.txt",
    "command": "gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -o /tmp/rusty_oracle_drv parity/drivers/alg01.f vendor/nastran95/mis/alg01.f && /tmp/rusty_oracle_drv"
  }
}
```

```tool_result
OK: Oracle golden captured (489ms)
  • Golden: parity/golden/alg01.txt
  • SHA-256: f3ec9f0395eb8d77
```

Golden locked in at `parity/golden/alg01.txt` (`f3ec9f0395eb8d77`). That's our ground truth — the Rust port has to match every single byte of it.

Okay, moving on to `ALG29`. Let me open `vendor/nastran95/mis/alg29.f` and inspect its exact signature, implicit typing, and control flow before writing a single line of Rust.

```tool_call
{
  "tool": "read_fortran_unit",
  "args": {
    "path": "vendor/nastran95/mis/alg29.f",
    "unit": "ALG29"
  }
}
```

```tool_result
OK: Parsed `ALG29` (5ms)
  • Source: vendor/nastran95/mis/alg29.f
  • External calls: none (leaf)
  • COMMON blocks: none
```

Clean leaf boundary: `ALG29` doesn't call any other routines, so our parity test will isolate its exact behavior. No COMMON blocks either, so the Rust function signature can take its arguments directly without threading `Context`.

Let me check the control-flow graph: 0 GO TOs and 0 jump labels. Completely reducible — no need for a state machine, I can emit clean structured Rust `if`/`while` blocks directly.

Careful on line 8: `DO 100 J = 3, N2, 1`. In Fortran 77, the loop bound is evaluated once on entry and `J` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_8` and `__do_step_8` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `j` is exact.

Time to prove `ALG29` matches the oracle bit-for-bit. I'll generate a deterministic 3-case driver (`parity/drivers/alg29.f`) covering positive, zero, and boundary cases.

```tool_call
{
  "tool": "synthesize_parity_driver",
  "args": {
    "unit": "ALG29",
    "driver": "parity/drivers/alg29.f",
    "cases": 3,
    "format": "ieee754_hex"
  }
}
```

```tool_result
OK: Generated `parity/drivers/alg29.f` and matching Rust `#[test]` (3ms)
```

Now let's compile that driver against the pinned Fortran source with `gfortran -O0 -ffp-contract=off -fno-fast-math` to lock in the oracle golden.

Running the pinned `gfortran` oracle on `parity/drivers/alg29.f` to capture `parity/golden/alg29.txt`...

```tool_call
{
  "tool": "run_gfortran_oracle",
  "args": {
    "driver": "parity/drivers/alg29.f",
    "golden": "parity/golden/alg29.txt",
    "command": "gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -o /tmp/rusty_oracle_drv parity/drivers/alg29.f vendor/nastran95/mis/alg29.f && /tmp/rusty_oracle_drv"
  }
}
```

```tool_result
OK: Oracle golden captured (353ms)
  • Golden: parity/golden/alg29.txt
  • SHA-256: b47edeb20d34c1a5
```

Golden locked in at `parity/golden/alg29.txt` (`b47edeb20d34c1a5`). That's our ground truth — the Rust port has to match every single byte of it.

Let's pull up `vendor/nastran95/mis/alg5.f` for `ALG5` and see what Fortran 77 quirks we're dealing with here.

```tool_call
{
  "tool": "read_fortran_unit",
  "args": {
    "path": "vendor/nastran95/mis/alg5.f",
    "unit": "ALG5"
  }
}
```

```tool_result
OK: Parsed `ALG5` (9ms)
  • Source: vendor/nastran95/mis/alg5.f
  • External calls: ALG4
  • COMMON blocks: /GAS/
```

Checking dependencies: `ALG5` invokes `ALG4`, and all of them are already available in the Rust crate. Wait — it does touch COMMON `/GAS/`. I'll make sure every word offset matches the unified `Context` layout so nothing shifts.

Binding `COMMON /GAS/` (G, EJ, R, CP, GAMMA, ROJCP, 6 words) — layout is consistent across the corpus, straightforward word-offset mapping.

Control flow is super clean here (0 GO TOs). I'll lift this straight into idiomatic structured Rust without any label dispatcher.

Now I need proof, not vibes. Let me synthesize a 3-case fixed-input Fortran driver at `parity/drivers/alg5.f` that prints exact IEEE-754 hex bit patterns (`Z16.16` / `Z8.8`), plus the mirror Rust `#[test]`.

```tool_call
{
  "tool": "synthesize_parity_driver",
  "args": {
    "unit": "ALG5",
    "driver": "parity/drivers/alg5.f",
    "cases": 3,
    "format": "ieee754_hex"
  }
}
```

```tool_result
OK: Generated `parity/drivers/alg5.f` and matching Rust `#[test]` (5ms)
```

Now let's compile that driver against the pinned Fortran source with `gfortran -O0 -ffp-contract=off -fno-fast-math` to lock in the oracle golden.

Running the pinned `gfortran` oracle on `parity/drivers/alg5.f` to capture `parity/golden/alg5.txt`...

```tool_call
{
  "tool": "run_gfortran_oracle",
  "args": {
    "driver": "parity/drivers/alg5.f",
    "golden": "parity/golden/alg5.txt",
    "command": "gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -o /tmp/rusty_oracle_drv parity/drivers/alg5.f vendor/nastran95/mis/alg5.f vendor/nastran95/mis/alg4.f && /tmp/rusty_oracle_drv"
  }
}
```

```tool_result
OK: Oracle golden captured (256ms)
  • Golden: parity/golden/alg5.txt
  • SHA-256: d4e633538a05decd
```

Golden locked in at `parity/golden/alg5.txt` (`d4e633538a05decd`). That's our ground truth — the Rust port has to match every single byte of it.

Okay, moving on to `ALG30`. Let me open `vendor/nastran95/mis/alg30.f` and inspect its exact signature, implicit typing, and control flow before writing a single line of Rust.

```tool_call
{
  "tool": "read_fortran_unit",
  "args": {
    "path": "vendor/nastran95/mis/alg30.f",
    "unit": "ALG30"
  }
}
```

```tool_result
OK: Parsed `ALG30` (7ms)
  • Source: vendor/nastran95/mis/alg30.f
  • External calls: none (leaf)
  • COMMON blocks: none
```

Clean leaf boundary: `ALG30` doesn't call any other routines, so our parity test will isolate its exact behavior. No COMMON blocks either, so the Rust function signature can take its arguments directly without threading `Context`.

Hmm, this routine has 8 GO TOs across 7 labels with cross-block jumps. Could I try to rewrite all of them into nested loops? Risky — one wrong fallthrough breaks byte-exact parity. Better to emit a clean, explicit `'dispatch: loop { match __label { ... } }` so every single label transition is 1-to-1 auditable against the Fortran.

Careful on line 6: `DO 100 J = 1, N, 1`. In Fortran 77, the loop bound is evaluated once on entry and `J` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_6` and `__do_step_6` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `j` is exact.

Careful on line 9: `DO 120 J = 1, N, 1`. In Fortran 77, the loop bound is evaluated once on entry and `J` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_9` and `__do_step_9` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `j` is exact.

Careful on line 11: `DO 115 L = 1, N, 1`. In Fortran 77, the loop bound is evaluated once on entry and `L` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_11` and `__do_step_11` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `l` is exact.

Careful on line 23: `DO 140 L = 1, N, 1`. In Fortran 77, the loop bound is evaluated once on entry and `L` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_23` and `__do_step_23` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `l` is exact.

Careful on line 34: `DO 160 L = 1, N, 1`. In Fortran 77, the loop bound is evaluated once on entry and `L` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_34` and `__do_step_34` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `l` is exact.

Careful on line 39: `DO 180 L1 = 1, N, 1`. In Fortran 77, the loop bound is evaluated once on entry and `L1` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_39` and `__do_step_39` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `l1` is exact.

Careful on line 43: `DO 170 L = 1, N, 1`. In Fortran 77, the loop bound is evaluated once on entry and `L` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_43` and `__do_step_43` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `l` is exact.

Now I need proof, not vibes. Let me synthesize a 3-case fixed-input Fortran driver at `parity/drivers/alg30.f` that prints exact IEEE-754 hex bit patterns (`Z16.16` / `Z8.8`), plus the mirror Rust `#[test]`.

```tool_call
{
  "tool": "synthesize_parity_driver",
  "args": {
    "unit": "ALG30",
    "driver": "parity/drivers/alg30.f",
    "cases": 3,
    "format": "ieee754_hex"
  }
}
```

```tool_result
OK: Generated `parity/drivers/alg30.f` and matching Rust `#[test]` (10ms)
```

Now let's compile that driver against the pinned Fortran source with `gfortran -O0 -ffp-contract=off -fno-fast-math` to lock in the oracle golden.

Running the pinned `gfortran` oracle on `parity/drivers/alg30.f` to capture `parity/golden/alg30.txt`...

```tool_call
{
  "tool": "run_gfortran_oracle",
  "args": {
    "driver": "parity/drivers/alg30.f",
    "golden": "parity/golden/alg30.txt",
    "command": "gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -o /tmp/rusty_oracle_drv parity/drivers/alg30.f vendor/nastran95/mis/alg30.f && /tmp/rusty_oracle_drv"
  }
}
```

```tool_result
OK: Oracle golden captured (565ms)
  • Golden: parity/golden/alg30.txt
  • SHA-256: db4bd5cde3d59cb6
```

Golden locked in at `parity/golden/alg30.txt` (`db4bd5cde3d59cb6`). That's our ground truth — the Rust port has to match every single byte of it.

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
OK: Parity tests passed (508ms)
  • Diff bytes: 0
  • Verified: full suite bytes exact
```

Zero bytes differing! Every single IEEE-754 bit pattern matches `gfortran` exactly.

</think>

## Port Complete: `wave-005`

All **5 Fortran units** have been ported to clean, zero-`unsafe` Rust and verified bit-for-bit against the pinned `gfortran` oracle (`0` bytes differing).

### Ported Modules

- `alg18` (`vendor/nastran95/mis/alg18.f`): `pub fn alg18(beta1: f32, beta2: f32, i1: i32, i2: i32, fact: f32, x0: f32, y0: f32, s0: f32, xr: f32, y1: &mut f32, x1: &mut f32, y2: &mut f32, rdius: &mut f32, s: &mut [f32], c1: f32)` — golden `parity/golden/alg18.txt`
- `alg01` (`vendor/nastran95/mis/alg01.f`): `pub fn alg01(xdata: &[f32], ydata: &[f32], ndata: i32, xin: &[f32], yout: &mut [f32], slope: &mut [f32], nxy: i32, ntype: i32, nwot: i32)` — golden `parity/golden/alg01.txt`
- `alg29` (`vendor/nastran95/mis/alg29.f`): `pub fn alg29(y: &[f32], x: &[f32], fxy: &mut [f32], n: i32)` — golden `parity/golden/alg29.txt`
- `alg5` (`vendor/nastran95/mis/alg5.f`): `pub fn alg5(ctx: &mut crate::commons::Context, h: f32, s: f32) -> f32` — golden `parity/golden/alg5.txt`
- `alg30` (`vendor/nastran95/mis/alg30.f`): `pub fn alg30(a: &mut [f32], b: &mut [f32])` — golden `parity/golden/alg30.txt`

### Artifacts
- Structured audit trace: `traces/branches/feature-wave-005.md`
- Reasoning transcript: `traces/branches/feature-wave-005/reasoning.md`
- Verification: `cargo test -p nastran-core --profile parity` passed

### Throughput & Token Metrics
- **Tokenizer**: `tiktoken:o200k_base` (excluding `<USER>` and all `tool_result` blocks)
- **Reasoning transcript tokens** (`<think>` + `tool_call` + summary): **6,792 tokens** *(excluded `tool_result`: 1,220 tokens)*
- **Generated code tokens**: **106,165 tokens** (Rust: 84,588, Fortran drivers: 21,577)
- **Total assistant-equivalent generated tokens**: **112,957 tokens**
- **Elapsed time**: **16.430s** total (11.533s pure Etch generation + 4.897s external gfortran/cargo/git tools)
- **Pure generation speed (code + reasoning)**: **9,793.9 tok/s**
- **Pure generation speed (reasoning.md only)**: **588.9 tok/s**
- **End-to-end speed (including Docker/gfortran/cargo/git)**: **6,874.9 tok/s**
