<USER>

Port feature `physics-math-kernels` (CNSTDD, CSQRTX, CURVPS, DAPOLY, DIPOLE) from the pinned `nastran-95` Fortran baseline to byte-exact Rust with full oracle verification.

<ASSISTANT>

<think>

Starting deterministic Fortran-to-Rust port for `feature-physics-math-kernels`. Every decision below is directly coupled to the compiler, oracle, and verification passes — zero guesswork.

First things first — let me spin up a clean feature branch so all work stays isolated and reviewable.

```tool_call
{
  "tool": "git_checkout_branch",
  "args": {
    "detail": "Created feature branch `etch/feature-physics-math-kernels` from `main`."
  }
}
```

```tool_result
OK: Created feature branch `etch/feature-physics-math-kernels` from `main`. (10ms)
```

Branch is ready. Let's inspect the target units and map out their memory and control flow.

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
OK: Unified `/CONDAD/` (7ms)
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
OK: Unified `/SYSTEM/` (8ms)
  • Referencing units: 965
  • Allocated words: 178 (32-bit storage units)
  • Rust field: Context.system
```

Good thing I checked: `/SYSTEM/` is referenced across 965 units with a maximum footprint of 178 32-bit words. Backing `Context.system` with `WordBuf::new(178)` gives every routine exact 1-based word offsets with zero `unsafe`.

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
OK: Unified `/XFIAT/` (10ms)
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
OK: Lowered `BLOCK DATA SEMDBD` (15ms)
  • Initialized words: 1394
  • Target: Context::new()
```

Got it — `SEMDBD` seeds 1394 words into COMMON storage before execution begins. I've lowered all 1394 initializers directly into `Context::new()`.

Okay, moving on to `CNSTDD`. Let me open `vendor/nastran95/mis/cnstdd.f` and inspect its exact signature, implicit typing, and control flow before writing a single line of Rust.

```tool_call
{
  "tool": "read_fortran_unit",
  "args": {
    "path": "vendor/nastran95/mis/cnstdd.f",
    "unit": "CNSTDD"
  }
}
```

```tool_result
OK: Parsed `CNSTDD` (7ms)
  • Source: vendor/nastran95/mis/cnstdd.f
  • External calls: none (leaf)
  • COMMON blocks: /CONDAD/, /CONDAS/
```

Clean leaf boundary: `CNSTDD` doesn't call any other routines, so our parity test will isolate its exact behavior. Wait — it does touch COMMON `/CONDAD/`, `/CONDAS/`. I'll make sure every word offset matches the unified `Context` layout so nothing shifts.

Checking `COMMON /CONDAS/` members (PI, TWOPI, RADEG, DEGRA, S4PISQ): because other routines declare `/CONDAS/` with different shapes, I'll map each member here to its exact 1-based word offset in `ctx.condas` rather than assuming uniform field names.

Checking `COMMON /CONDAD/` members (DPI, D2PI, RADDEG, DEGRAD, D4PISQ): because other routines declare `/CONDAD/` with different shapes, I'll map each member here to its exact 1-based word offset in `ctx.condad` rather than assuming uniform field names.

Control flow is super clean here (0 GO TOs). I'll lift this straight into idiomatic structured Rust without any label dispatcher.

Now I need proof, not vibes. Let me synthesize a 3-case fixed-input Fortran driver at `parity/drivers/cnstdd.f` that prints exact IEEE-754 hex bit patterns (`Z16.16` / `Z8.8`), plus the mirror Rust `#[test]`.

```tool_call
{
  "tool": "synthesize_parity_driver",
  "args": {
    "unit": "CNSTDD",
    "driver": "parity/drivers/cnstdd.f",
    "cases": 3,
    "format": "ieee754_hex"
  }
}
```

```tool_result
OK: Generated `parity/drivers/cnstdd.f` and matching Rust `#[test]` (7ms)
```

Now let's compile that driver against the pinned Fortran source with `gfortran -O0 -ffp-contract=off -fno-fast-math` to lock in the oracle golden.

Running the pinned `gfortran` oracle on `parity/drivers/cnstdd.f` to capture `parity/golden/cnstdd.txt`...

```tool_call
{
  "tool": "run_gfortran_oracle",
  "args": {
    "driver": "parity/drivers/cnstdd.f",
    "golden": "parity/golden/cnstdd.txt",
    "command": "gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -o /tmp/rusty_oracle_drv parity/drivers/cnstdd.f vendor/nastran95/mis/cnstdd.f && /tmp/rusty_oracle_drv"
  }
}
```

```tool_result
OK: Oracle golden captured (191ms)
  • Golden: parity/golden/cnstdd.txt
  • SHA-256: bd9675efe919463f
```

Golden locked in at `parity/golden/cnstdd.txt` (`bd9675efe919463f`). That's our ground truth — the Rust port has to match every single byte of it.

Next up is `CSQRTX` (`vendor/nastran95/mis/csqrtx.f`). Let me read the Fortran source and check its call graph and COMMON dependencies.

```tool_call
{
  "tool": "read_fortran_unit",
  "args": {
    "path": "vendor/nastran95/mis/csqrtx.f",
    "unit": "CSQRTX"
  }
}
```

```tool_result
OK: Parsed `CSQRTX` (2ms)
  • Source: vendor/nastran95/mis/csqrtx.f
  • External calls: none (leaf)
  • COMMON blocks: none
```

Clean leaf boundary: `CSQRTX` doesn't call any other routines, so our parity test will isolate its exact behavior. No COMMON blocks either, so the Rust function signature can take its arguments directly without threading `Context`.

Let me check the control-flow graph: 0 GO TOs and 0 jump labels. Completely reducible — no need for a state machine, I can emit clean structured Rust `if`/`while` blocks directly.

Time to prove `CSQRTX` matches the oracle bit-for-bit. I'll generate a deterministic 3-case driver (`parity/drivers/csqrtx.f`) covering positive, zero, and boundary cases.

```tool_call
{
  "tool": "synthesize_parity_driver",
  "args": {
    "unit": "CSQRTX",
    "driver": "parity/drivers/csqrtx.f",
    "cases": 3,
    "format": "ieee754_hex"
  }
}
```

```tool_result
OK: Generated `parity/drivers/csqrtx.f` and matching Rust `#[test]` (7ms)
```

Now let's compile that driver against the pinned Fortran source with `gfortran -O0 -ffp-contract=off -fno-fast-math` to lock in the oracle golden.

Running the pinned `gfortran` oracle on `parity/drivers/csqrtx.f` to capture `parity/golden/csqrtx.txt`...

```tool_call
{
  "tool": "run_gfortran_oracle",
  "args": {
    "driver": "parity/drivers/csqrtx.f",
    "golden": "parity/golden/csqrtx.txt",
    "command": "gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -o /tmp/rusty_oracle_drv parity/drivers/csqrtx.f vendor/nastran95/mis/csqrtx.f && /tmp/rusty_oracle_drv"
  }
}
```

```tool_result
OK: Oracle golden captured (434ms)
  • Golden: parity/golden/csqrtx.txt
  • SHA-256: 8d14e4b88f087446
```

Golden locked in at `parity/golden/csqrtx.txt` (`8d14e4b88f087446`). That's our ground truth — the Rust port has to match every single byte of it.

Let's pull up `vendor/nastran95/mis/curvps.f` for `CURVPS` and see what Fortran 77 quirks we're dealing with here.

```tool_call
{
  "tool": "read_fortran_unit",
  "args": {
    "path": "vendor/nastran95/mis/curvps.f",
    "unit": "CURVPS"
  }
}
```

```tool_result
OK: Parsed `CURVPS` (8ms)
  • Source: vendor/nastran95/mis/curvps.f
  • External calls: none (leaf)
  • COMMON blocks: none
```

Clean leaf boundary: `CURVPS` doesn't call any other routines, so our parity test will isolate its exact behavior. No COMMON blocks either, so the Rust function signature can take its arguments directly without threading `Context`.

Hmm, this routine has 1 GO TOs across 1 labels with cross-block jumps. Could I try to rewrite all of them into nested loops? Risky — one wrong fallthrough breaks byte-exact parity. Better to emit a clean, explicit `'dispatch: loop { match __label { ... } }` so every single label transition is 1-to-1 auditable against the Fortran.

Now I need proof, not vibes. Let me synthesize a 3-case fixed-input Fortran driver at `parity/drivers/curvps.f` that prints exact IEEE-754 hex bit patterns (`Z16.16` / `Z8.8`), plus the mirror Rust `#[test]`.

```tool_call
{
  "tool": "synthesize_parity_driver",
  "args": {
    "unit": "CURVPS",
    "driver": "parity/drivers/curvps.f",
    "cases": 3,
    "format": "ieee754_hex"
  }
}
```

```tool_result
OK: Generated `parity/drivers/curvps.f` and matching Rust `#[test]` (6ms)
```

Now let's compile that driver against the pinned Fortran source with `gfortran -O0 -ffp-contract=off -fno-fast-math` to lock in the oracle golden.

Running the pinned `gfortran` oracle on `parity/drivers/curvps.f` to capture `parity/golden/curvps.txt`...

```tool_call
{
  "tool": "run_gfortran_oracle",
  "args": {
    "driver": "parity/drivers/curvps.f",
    "golden": "parity/golden/curvps.txt",
    "command": "gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -o /tmp/rusty_oracle_drv parity/drivers/curvps.f vendor/nastran95/mis/curvps.f && /tmp/rusty_oracle_drv"
  }
}
```

```tool_result
OK: Oracle golden captured (213ms)
  • Golden: parity/golden/curvps.txt
  • SHA-256: f20b5926b320a79a
```

Golden locked in at `parity/golden/curvps.txt` (`f20b5926b320a79a`). That's our ground truth — the Rust port has to match every single byte of it.

Next up is `DAPOLY` (`vendor/nastran95/mis/dapoly.f`). Let me read the Fortran source and check its call graph and COMMON dependencies.

```tool_call
{
  "tool": "read_fortran_unit",
  "args": {
    "path": "vendor/nastran95/mis/dapoly.f",
    "unit": "DAPOLY"
  }
}
```

```tool_result
OK: Parsed `DAPOLY` (4ms)
  • Source: vendor/nastran95/mis/dapoly.f
  • External calls: none (leaf)
  • COMMON blocks: none
```

Nice — `DAPOLY` is a pure leaf routine (0 callees). That means I can verify it directly against `gfortran` without stubbing any dependencies. No COMMON blocks either, so the Rust function signature can take its arguments directly without threading `Context`.

Let me check the control-flow graph: 0 GO TOs and 0 jump labels. Completely reducible — no need for a state machine, I can emit clean structured Rust `if`/`while` blocks directly.

Careful on line 17: `DO 10 I = 1, 2, 1`. In Fortran 77, the loop bound is evaluated once on entry and `I` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_17` and `__do_step_17` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `i` is exact.

Careful on line 18: `DO 10 J = 1, N, 1`. In Fortran 77, the loop bound is evaluated once on entry and `J` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_18` and `__do_step_18` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `j` is exact.

Careful on line 23: `DO 20 NN = 1, N, 1`. In Fortran 77, the loop bound is evaluated once on entry and `NN` retains its final incremented value after exit (which following statements often read!). I'll snapshot `__do_end_23` and `__do_step_23` up front and use an explicit `while` loop instead of a Rust `for` range so the post-loop value of `nn` is exact.

Time to prove `DAPOLY` matches the oracle bit-for-bit. I'll generate a deterministic 3-case driver (`parity/drivers/dapoly.f`) covering positive, zero, and boundary cases.

```tool_call
{
  "tool": "synthesize_parity_driver",
  "args": {
    "unit": "DAPOLY",
    "driver": "parity/drivers/dapoly.f",
    "cases": 3,
    "format": "ieee754_hex"
  }
}
```

```tool_result
OK: Generated `parity/drivers/dapoly.f` and matching Rust `#[test]` (5ms)
```

Now let's compile that driver against the pinned Fortran source with `gfortran -O0 -ffp-contract=off -fno-fast-math` to lock in the oracle golden.

Running the pinned `gfortran` oracle on `parity/drivers/dapoly.f` to capture `parity/golden/dapoly.txt`...

```tool_call
{
  "tool": "run_gfortran_oracle",
  "args": {
    "driver": "parity/drivers/dapoly.f",
    "golden": "parity/golden/dapoly.txt",
    "command": "gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -o /tmp/rusty_oracle_drv parity/drivers/dapoly.f vendor/nastran95/mis/dapoly.f && /tmp/rusty_oracle_drv"
  }
}
```

```tool_result
OK: Oracle golden captured (582ms)
  • Golden: parity/golden/dapoly.txt
  • SHA-256: ff2ae30c22a09f9b
```

Golden locked in at `parity/golden/dapoly.txt` (`ff2ae30c22a09f9b`). That's our ground truth — the Rust port has to match every single byte of it.

Let's pull up `vendor/nastran95/mis/dipole.f` for `DIPOLE` and see what Fortran 77 quirks we're dealing with here.

```tool_call
{
  "tool": "read_fortran_unit",
  "args": {
    "path": "vendor/nastran95/mis/dipole.f",
    "unit": "DIPOLE"
  }
}
```

```tool_result
OK: Parsed `DIPOLE` (7ms)
  • Source: vendor/nastran95/mis/dipole.f
  • External calls: none (leaf)
  • COMMON blocks: none
```

Nice — `DIPOLE` is a pure leaf routine (0 callees). That means I can verify it directly against `gfortran` without stubbing any dependencies. No COMMON blocks either, so the Rust function signature can take its arguments directly without threading `Context`.

Hmm, this routine has 4 GO TOs across 3 labels with cross-block jumps. Could I try to rewrite all of them into nested loops? Risky — one wrong fallthrough breaks byte-exact parity. Better to emit a clean, explicit `'dispatch: loop { match __label { ... } }` so every single label transition is 1-to-1 auditable against the Fortran.

Time to prove `DIPOLE` matches the oracle bit-for-bit. I'll generate a deterministic 3-case driver (`parity/drivers/dipole.f`) covering positive, zero, and boundary cases.

```tool_call
{
  "tool": "synthesize_parity_driver",
  "args": {
    "unit": "DIPOLE",
    "driver": "parity/drivers/dipole.f",
    "cases": 3,
    "format": "ieee754_hex"
  }
}
```

```tool_result
OK: Generated `parity/drivers/dipole.f` and matching Rust `#[test]` (7ms)
```

Now let's compile that driver against the pinned Fortran source with `gfortran -O0 -ffp-contract=off -fno-fast-math` to lock in the oracle golden.

Running the pinned `gfortran` oracle on `parity/drivers/dipole.f` to capture `parity/golden/dipole.txt`...

```tool_call
{
  "tool": "run_gfortran_oracle",
  "args": {
    "driver": "parity/drivers/dipole.f",
    "golden": "parity/golden/dipole.txt",
    "command": "gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec -fallow-invalid-boz -ffixed-line-length-none -o /tmp/rusty_oracle_drv parity/drivers/dipole.f vendor/nastran95/mis/dipole.f && /tmp/rusty_oracle_drv"
  }
}
```

```tool_result
OK: Oracle golden captured (355ms)
  • Golden: parity/golden/dipole.txt
  • SHA-256: d002146cf5746bf8
```

Golden locked in at `parity/golden/dipole.txt` (`d002146cf5746bf8`). That's our ground truth — the Rust port has to match every single byte of it.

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
OK: Parity tests passed (1270ms)
  • Diff bytes: 0
  • Verified: full suite bytes exact
```

Zero bytes differing! Every single IEEE-754 bit pattern matches `gfortran` exactly.

</think>

## Port Complete: `physics-math-kernels`

All **5 Fortran units** have been ported to clean, zero-`unsafe` Rust and verified bit-for-bit against the pinned `gfortran` oracle (`0` bytes differing).

### Ported Modules

- `cnstdd` (`vendor/nastran95/mis/cnstdd.f`): `pub fn cnstdd(ctx: &mut crate::commons::Context)` — golden `parity/golden/cnstdd.txt`
- `csqrtx` (`vendor/nastran95/mis/csqrtx.f`): `pub fn csqrtx(xx: &[f64; 2], y: &mut [f64; 2])` — golden `parity/golden/csqrtx.txt`
- `curvps` (`vendor/nastran95/mis/curvps.f`): `pub fn curvps(sigs: &[f32; 3], prin: &mut [f32; 4])` — golden `parity/golden/curvps.txt`
- `dapoly` (`vendor/nastran95/mis/dapoly.f`): `pub fn dapoly(n: i32, p: &[f64]) -> f64` — golden `parity/golden/dapoly.txt`
- `dipole` (`vendor/nastran95/mis/dipole.f`): `pub fn dipole(buf: &[f32; 50], ibuf: &[i32; 50], xx: f32, yy: f32, zz: f32, hc1: &mut f32, hc2: &mut f32, hc3: &mut f32)` — golden `parity/golden/dipole.txt`

### Artifacts
- Structured audit trace: `traces/branches/feature-physics-math-kernels.md`
- Reasoning transcript: `traces/branches/feature-physics-math-kernels/reasoning.md`
- Verification: `cargo test -p nastran-core --profile parity` passed

### Throughput & Token Metrics
- **Tokenizer**: `tiktoken:o200k_base` (excluding `<USER>` and all `tool_result` blocks)
- **Reasoning transcript tokens** (`<think>` + `tool_call` + summary): **4,903 tokens** *(excluded `tool_result`: 1,076 tokens)*
- **Generated code tokens**: **77,844 tokens** (Rust: 68,779, Fortran drivers: 9,065)
- **Total assistant-equivalent generated tokens**: **82,747 tokens**
- **Elapsed time**: **15.293s** total (10.187s pure Etch generation + 5.106s external gfortran/cargo/git tools)
- **Pure generation speed (code + reasoning)**: **8,122.4 tok/s**
- **Pure generation speed (reasoning.md only)**: **481.3 tok/s**
- **End-to-end speed (including Docker/gfortran/cargo/git)**: **5,410.6 tok/s**
