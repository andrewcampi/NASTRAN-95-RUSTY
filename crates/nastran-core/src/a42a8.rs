//! Port of `vendor/nastran95/mis/a42a8.f` (`SUBROUTINE A42A8`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

#[allow(unused_mut, unused_variables, unused_assignments, unused_parens, clippy::all)]
fn a42a8_impl(__entry: i32, ctx: &mut crate::commons::Context, a: &mut f32, b: f32, c: &mut [f32], kc: &mut etch_f77_rt::FStr, ka: &mut etch_f77_rt::FStr, notuse: i32, kb: &etch_f77_rt::FStr) {
    let mut d: etch_f77_rt::FStr = etch_f77_rt::FStr::new(8);
    let mut __label: i32 = __entry;
    'dispatch: loop {
        match __label {
            0 => {
                {
                    let mut __io_args: Vec<etch_f77_rt::FmtArg> = Vec::new();
                    etch_f77_rt::push_fmt_arg(&mut __io_args, &((*a)));
                    etch_f77_rt::push_fmt_arg(&mut __io_args, &(b));
                    let __rec = etch_f77_rt::format_record("2A4", &__io_args);
                    d.assign_str(&__rec);
                }
                if ctx.system.get_i32(41) < 8 {
                    {
                        let __line_opt: Option<String> = Some((d).as_latin1_string());
                        if let Some(__line) = __line_opt {
                            let __fields = etch_f77_rt::split_formatted_fields("2A4", &__line);
                            let mut __fi: usize = 0;
                            let __tok = __fields.get(__fi).map(|s| s.as_str()).unwrap_or("");
                            __fi += 1;
                            c[etch_f77_rt::f_idx(1)] = etch_f77_rt::parse_f_a4_f32(__tok);
                            let __tok = __fields.get(__fi).map(|s| s.as_str()).unwrap_or("");
                            __fi += 1;
                            c[etch_f77_rt::f_idx(2)] = etch_f77_rt::parse_f_a4_f32(__tok);
                        } else {
                        }
                    }
                }
                if ctx.system.get_i32(41) >= 8 {
                    {
                        let __line_opt: Option<String> = Some((d).as_latin1_string());
                        if let Some(__line) = __line_opt {
                            let __fields = etch_f77_rt::split_formatted_fields(" A8", &__line);
                            let mut __fi: usize = 0;
                            let __tok = __fields.get(__fi).map(|s| s.as_str()).unwrap_or("");
                            __fi += 1;
                            c[etch_f77_rt::f_idx(1)] = etch_f77_rt::parse_f_a4_f32(__tok);
                        } else {
                        }
                    }
                }
                return;
            }
            3000000 => {
                // ======================
                // MERGES TWO A4 BCD WORDS (A AND B) TO ONE A8 CHARACTER WORD (KC)
                {
                    let mut __io_args: Vec<etch_f77_rt::FmtArg> = Vec::new();
                    etch_f77_rt::push_fmt_arg(&mut __io_args, &((*a)));
                    etch_f77_rt::push_fmt_arg(&mut __io_args, &(b));
                    let __rec = etch_f77_rt::format_record("2A4", &__io_args);
                    kc.assign_str(&__rec);
                }
                return;
            }
            3000001 => {
                // ===========================
                // CONVERTS ONE A4 BCD WORD (A) TO ONE A4 CHARACTER WORD (KA)
                {
                    let mut __io_args: Vec<etch_f77_rt::FmtArg> = Vec::new();
                    etch_f77_rt::push_fmt_arg(&mut __io_args, &((*a)));
                    let __rec = etch_f77_rt::format_record("A4", &__io_args);
                    ka.assign_str(&__rec);
                }
                return;
            }
            3000002 => {
                // ===========================
                // CONVERTS ONE A8 BCD WORD (C) TO ONE A4 CHARACTER WORD (KC)
                if ctx.system.get_i32(41) < 8 {
                    {
                        let mut __io_args: Vec<etch_f77_rt::FmtArg> = Vec::new();
                        etch_f77_rt::push_fmt_arg(&mut __io_args, &(c[etch_f77_rt::f_idx(1)]));
                        etch_f77_rt::push_fmt_arg(&mut __io_args, &(c[etch_f77_rt::f_idx(2)]));
                        let __rec = etch_f77_rt::format_record("2A4", &__io_args);
                        kc.assign_str(&__rec);
                    }
                }
                if ctx.system.get_i32(41) >= 8 {
                    {
                        let mut __io_args: Vec<etch_f77_rt::FmtArg> = Vec::new();
                        etch_f77_rt::push_fmt_arg(&mut __io_args, &(c[etch_f77_rt::f_idx(1)]));
                        let __rec = etch_f77_rt::format_record(" A8", &__io_args);
                        kc.assign_str(&__rec);
                    }
                }
                return;
            }
            3000003 => {
                // ========================
                // MERGES TWO A4 CHARACTER WORDS (KA AND KB) TO ONE A8 CHARACTER
                // WORD (KC)
                // NOTE - SOME MACHINES, SUCH AS UNIVAC, HANDLE BCD WORD AND
                // CHARACTER WORD QUIT DIFFERENTLY
                {
                    let mut __io_args: Vec<etch_f77_rt::FmtArg> = Vec::new();
                    etch_f77_rt::push_fmt_arg(&mut __io_args, &(ka));
                    etch_f77_rt::push_fmt_arg(&mut __io_args, &(kb));
                    let __rec = etch_f77_rt::format_record("2A4", &__io_args);
                    kc.assign_str(&__rec);
                }
                return;
            }
            3000004 => {
                // =======================
                // MERGES TWO A4 CHARACTER WORDS (KA AND KB) TO ONE A8 BCD WORD (C)
                {
                    let mut __io_args: Vec<etch_f77_rt::FmtArg> = Vec::new();
                    etch_f77_rt::push_fmt_arg(&mut __io_args, &(ka));
                    etch_f77_rt::push_fmt_arg(&mut __io_args, &(kb));
                    let __rec = etch_f77_rt::format_record("2A4", &__io_args);
                    d.assign_str(&__rec);
                }
                if ctx.system.get_i32(41) < 8 {
                    {
                        let __line_opt: Option<String> = Some((d).as_latin1_string());
                        if let Some(__line) = __line_opt {
                            let __fields = etch_f77_rt::split_formatted_fields("2A4", &__line);
                            let mut __fi: usize = 0;
                            let __tok = __fields.get(__fi).map(|s| s.as_str()).unwrap_or("");
                            __fi += 1;
                            c[etch_f77_rt::f_idx(1)] = etch_f77_rt::parse_f_a4_f32(__tok);
                            let __tok = __fields.get(__fi).map(|s| s.as_str()).unwrap_or("");
                            __fi += 1;
                            c[etch_f77_rt::f_idx(2)] = etch_f77_rt::parse_f_a4_f32(__tok);
                        } else {
                        }
                    }
                }
                if ctx.system.get_i32(41) >= 8 {
                    {
                        let __line_opt: Option<String> = Some((d).as_latin1_string());
                        if let Some(__line) = __line_opt {
                            let __fields = etch_f77_rt::split_formatted_fields(" A8", &__line);
                            let mut __fi: usize = 0;
                            let __tok = __fields.get(__fi).map(|s| s.as_str()).unwrap_or("");
                            __fi += 1;
                            c[etch_f77_rt::f_idx(1)] = etch_f77_rt::parse_f_a4_f32(__tok);
                        } else {
                        }
                    }
                }
                return;
            }
            3000005 => {
                // ===========================
                // CONVERTS ONE A4 CHARACTER WORD (KA) TO ONE A4 BCD WORD (A)
                {
                    let __line_opt: Option<String> = Some((ka).as_latin1_string());
                    if let Some(__line) = __line_opt {
                        let __fields = etch_f77_rt::split_formatted_fields("A4", &__line);
                        let mut __fi: usize = 0;
                        let __tok = __fields.get(__fi).map(|s| s.as_str()).unwrap_or("");
                        __fi += 1;
                        (*a) = etch_f77_rt::parse_f_a4_f32(__tok);
                    } else {
                    }
                }
                return;
            }
            3000006 => {
                // ===========================
                // CONVERTS ONE A8 CHARACTER WORD (KC) TO ONE A8 BCD WORD (C)
                if ctx.system.get_i32(41) < 8 {
                    {
                        let __line_opt: Option<String> = Some((kc).as_latin1_string());
                        if let Some(__line) = __line_opt {
                            let __fields = etch_f77_rt::split_formatted_fields("2A4", &__line);
                            let mut __fi: usize = 0;
                            let __tok = __fields.get(__fi).map(|s| s.as_str()).unwrap_or("");
                            __fi += 1;
                            c[etch_f77_rt::f_idx(1)] = etch_f77_rt::parse_f_a4_f32(__tok);
                            let __tok = __fields.get(__fi).map(|s| s.as_str()).unwrap_or("");
                            __fi += 1;
                            c[etch_f77_rt::f_idx(2)] = etch_f77_rt::parse_f_a4_f32(__tok);
                        } else {
                        }
                    }
                }
                if ctx.system.get_i32(41) >= 8 {
                    {
                        let __line_opt: Option<String> = Some((kc).as_latin1_string());
                        if let Some(__line) = __line_opt {
                            let __fields = etch_f77_rt::split_formatted_fields(" A8", &__line);
                            let mut __fi: usize = 0;
                            let __tok = __fields.get(__fi).map(|s| s.as_str()).unwrap_or("");
                            __fi += 1;
                            c[etch_f77_rt::f_idx(1)] = etch_f77_rt::parse_f_a4_f32(__tok);
                        } else {
                        }
                    }
                }
                return;
            }
            _ => break,
        }
    }
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_parens, clippy::all)]
/// Port of Fortran `SUBROUTINE A42A8`.
pub fn a42a8(ctx: &mut crate::commons::Context, a: &mut f32, b: f32, c: &mut [f32]) {
    let mut _unused_kc: etch_f77_rt::FStr = etch_f77_rt::FStr::new(8);
    let mut _unused_ka: etch_f77_rt::FStr = etch_f77_rt::FStr::new(4);
    let mut _unused_kb: etch_f77_rt::FStr = etch_f77_rt::FStr::new(4);
    a42a8_impl(0, ctx, a, b, c, &mut _unused_kc, &mut _unused_ka, 0i32, &_unused_kb)
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_parens, clippy::all)]
/// Port of Fortran `ENTRY A42K8` (inside `A42A8`).
pub fn a42k8(ctx: &mut crate::commons::Context, a: &mut f32, b: f32, kc: &mut etch_f77_rt::FStr) {
    let mut _unused_c: [f32; 1] = [0.0f32; 1];
    let mut _unused_ka: etch_f77_rt::FStr = etch_f77_rt::FStr::new(4);
    let mut _unused_kb: etch_f77_rt::FStr = etch_f77_rt::FStr::new(4);
    a42a8_impl(3000000, ctx, a, b, &mut _unused_c, kc, &mut _unused_ka, 0i32, &_unused_kb)
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_parens, clippy::all)]
/// Port of Fortran `ENTRY A42K4` (inside `A42A8`).
pub fn a42k4(ctx: &mut crate::commons::Context, a: &mut f32, ka: &mut etch_f77_rt::FStr, notuse: i32) {
    let mut _unused_c: [f32; 1] = [0.0f32; 1];
    let mut _unused_kc: etch_f77_rt::FStr = etch_f77_rt::FStr::new(8);
    let mut _unused_kb: etch_f77_rt::FStr = etch_f77_rt::FStr::new(4);
    a42a8_impl(3000001, ctx, a, 0.0f32, &mut _unused_c, &mut _unused_kc, ka, notuse, &_unused_kb)
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_parens, clippy::all)]
/// Port of Fortran `ENTRY A82K8` (inside `A42A8`).
pub fn a82k8(ctx: &mut crate::commons::Context, c: &mut [f32], kc: &mut etch_f77_rt::FStr, notuse: i32) {
    let mut _unused_a: f32 = 0.0f32;
    let mut _unused_ka: etch_f77_rt::FStr = etch_f77_rt::FStr::new(4);
    let mut _unused_kb: etch_f77_rt::FStr = etch_f77_rt::FStr::new(4);
    a42a8_impl(3000002, ctx, &mut _unused_a, 0.0f32, c, kc, &mut _unused_ka, notuse, &_unused_kb)
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_parens, clippy::all)]
/// Port of Fortran `ENTRY K42K8` (inside `A42A8`).
pub fn k42k8(ctx: &mut crate::commons::Context, ka: &mut etch_f77_rt::FStr, kb: &etch_f77_rt::FStr, kc: &mut etch_f77_rt::FStr) {
    let mut _unused_a: f32 = 0.0f32;
    let mut _unused_c: [f32; 1] = [0.0f32; 1];
    a42a8_impl(3000003, ctx, &mut _unused_a, 0.0f32, &mut _unused_c, kc, ka, 0i32, kb)
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_parens, clippy::all)]
/// Port of Fortran `ENTRY K42A8` (inside `A42A8`).
pub fn k42a8(ctx: &mut crate::commons::Context, ka: &mut etch_f77_rt::FStr, kb: &etch_f77_rt::FStr, c: &mut [f32]) {
    let mut _unused_a: f32 = 0.0f32;
    let mut _unused_kc: etch_f77_rt::FStr = etch_f77_rt::FStr::new(8);
    a42a8_impl(3000004, ctx, &mut _unused_a, 0.0f32, c, &mut _unused_kc, ka, 0i32, kb)
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_parens, clippy::all)]
/// Port of Fortran `ENTRY K42A4` (inside `A42A8`).
pub fn k42a4(ctx: &mut crate::commons::Context, ka: &mut etch_f77_rt::FStr, a: &mut f32, notuse: i32) {
    let mut _unused_c: [f32; 1] = [0.0f32; 1];
    let mut _unused_kc: etch_f77_rt::FStr = etch_f77_rt::FStr::new(8);
    let mut _unused_kb: etch_f77_rt::FStr = etch_f77_rt::FStr::new(4);
    a42a8_impl(3000005, ctx, a, 0.0f32, &mut _unused_c, &mut _unused_kc, ka, notuse, &_unused_kb)
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_parens, clippy::all)]
/// Port of Fortran `ENTRY K82A8` (inside `A42A8`).
pub fn k82a8(ctx: &mut crate::commons::Context, kc: &mut etch_f77_rt::FStr, c: &mut [f32], notuse: i32) {
    let mut _unused_a: f32 = 0.0f32;
    let mut _unused_ka: etch_f77_rt::FStr = etch_f77_rt::FStr::new(4);
    let mut _unused_kb: etch_f77_rt::FStr = etch_f77_rt::FStr::new(4);
    a42a8_impl(3000006, ctx, &mut _unused_a, 0.0f32, c, kc, &mut _unused_ka, notuse, &_unused_kb)
}

#[cfg(test)]
#[allow(unused_mut)]
mod rusty_parity_tests {
    use super::*;

    #[test]
    fn a42a8_matches_gfortran_oracle_bit_exact() {
        let mut out = String::new();
        // ---- CASE 1 ----
        {
            let mut ctx = crate::commons::Context::new();
            ctx.system = etch_f77_rt::WordBuf::new(2048);
            ctx.system.set_i32(2, 6);
            ctx.system.set_i32(46, 30030011);
            ctx.system.set_i32(47, 40060022);
            ctx.system.set_i32(48, 50090030);
            ctx.system.set_i32(49, 20120041);
            ctx.system.set_i32(50, 30150002);
            ctx.system.set_i32(51, 40180010);
            ctx.system.set_i32(52, 50210021);
            ctx.system.set_i32(53, 20240032);
            ctx.system.set_i32(54, 30270040);
            let mut a_a: f32 = -0.750000_f32;
            let mut a_b: f32 = -2.500000_f32;
            let mut a_c: Vec<f32> = vec![0.0f32; 2048];
            a_c[0] = 2.000000_f32;
            a_c[1] = -3.000000_f32;
            a_c[2] = 2.500000_f32;
            a_c[3] = -1.000000_f32;
            a_c[4] = 0.750000_f32;
            a_c[5] = -1.500000_f32;
            a_c[6] = -3.250000_f32;
            a_c[7] = -3.000000_f32;
            a_c[8] = 1.000000_f32;
            a_c[9] = 1.250000_f32;
            a_c[10] = -3.500000_f32;
            a_c[11] = 0.250000_f32;
            a_c[12] = -1.750000_f32;
            a_c[13] = 3.750000_f32;
            a_c[14] = 3.750000_f32;
            a_c[15] = 2.250000_f32;
            a_c[16] = 1.500000_f32;
            a_c[17] = -2.500000_f32;
            a_c[18] = -3.250000_f32;
            a_c[19] = -2.750000_f32;
            a_c[20] = -0.500000_f32;
            a_c[21] = -3.500000_f32;
            a_c[22] = 0.500000_f32;
            a_c[23] = 0.500000_f32;
            a_c[24] = -0.250000_f32;
            a_c[25] = 3.750000_f32;
            a_c[26] = -0.750000_f32;
            a_c[27] = 1.750000_f32;
            a_c[28] = 2.250000_f32;
            a_c[29] = -1.250000_f32;
            a_c[30] = -2.000000_f32;
            a_c[31] = -1.500000_f32;
            a42a8(&mut ctx, &mut a_a, a_b, &mut a_c);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 1));
            out.push_str(&format!("       A({:4})={:08X}\n", 1, a_a.to_bits()));
            for (idx0, &val) in a_c.iter().enumerate() {
                if val == 0.0_f32 { continue; }
                out.push_str(&format!("       C({:4})={:08X}\n", idx0 + 1, val.to_bits()));
            }
            for w in 1..=2048i32 {
                let v = ctx.system.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  SYSTEM({:4})={:08X}\n", w, v as u32));
                }
            }
        }
        // ---- CASE 2 ----
        {
            let mut ctx = crate::commons::Context::new();
            ctx.system = etch_f77_rt::WordBuf::new(2048);
            ctx.system.set_i32(2, 6);
            ctx.system.set_i32(46, 40030021);
            ctx.system.set_i32(47, 50060032);
            ctx.system.set_i32(48, 20090040);
            ctx.system.set_i32(49, 30120001);
            ctx.system.set_i32(50, 40150012);
            ctx.system.set_i32(51, 50180020);
            ctx.system.set_i32(52, 20210031);
            ctx.system.set_i32(53, 30240042);
            ctx.system.set_i32(54, 40270000);
            let mut a_a: f32 = 3.500000_f32;
            let mut a_b: f32 = 2.000000_f32;
            let mut a_c: Vec<f32> = vec![0.0f32; 2048];
            a_c[0] = 0.000000_f32;
            a_c[1] = 0.000000_f32;
            a_c[2] = 0.000000_f32;
            a_c[3] = 1.250000_f32;
            a_c[4] = -1.250000_f32;
            a_c[5] = 2.000000_f32;
            a_c[6] = 3.750000_f32;
            a_c[7] = -3.500000_f32;
            a_c[8] = -0.500000_f32;
            a_c[9] = 0.750000_f32;
            a_c[10] = 0.000000_f32;
            a_c[11] = 3.750000_f32;
            a_c[12] = 0.250000_f32;
            a_c[13] = -1.000000_f32;
            a_c[14] = 2.500000_f32;
            a_c[15] = -1.500000_f32;
            a_c[16] = 0.500000_f32;
            a_c[17] = -1.000000_f32;
            a_c[18] = -2.500000_f32;
            a_c[19] = 3.250000_f32;
            a_c[20] = -3.250000_f32;
            a_c[21] = 1.000000_f32;
            a_c[22] = 3.000000_f32;
            a_c[23] = -2.750000_f32;
            a_c[24] = 0.000000_f32;
            a_c[25] = -2.000000_f32;
            a_c[26] = 1.500000_f32;
            a_c[27] = -2.250000_f32;
            a_c[28] = 1.250000_f32;
            a_c[29] = 1.000000_f32;
            a_c[30] = -1.000000_f32;
            a_c[31] = 1.000000_f32;
            a42a8(&mut ctx, &mut a_a, a_b, &mut a_c);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 2));
            out.push_str(&format!("       A({:4})={:08X}\n", 1, a_a.to_bits()));
            for (idx0, &val) in a_c.iter().enumerate() {
                if val == 0.0_f32 { continue; }
                out.push_str(&format!("       C({:4})={:08X}\n", idx0 + 1, val.to_bits()));
            }
            for w in 1..=2048i32 {
                let v = ctx.system.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  SYSTEM({:4})={:08X}\n", w, v as u32));
                }
            }
        }
        // ---- CASE 3 ----
        {
            let mut ctx = crate::commons::Context::new();
            ctx.system = etch_f77_rt::WordBuf::new(2048);
            ctx.system.set_i32(2, 6);
            ctx.system.set_i32(46, 50030031);
            ctx.system.set_i32(47, 20060042);
            ctx.system.set_i32(48, 30090000);
            ctx.system.set_i32(49, 40120011);
            ctx.system.set_i32(50, 50150022);
            ctx.system.set_i32(51, 20180030);
            ctx.system.set_i32(52, 30210041);
            ctx.system.set_i32(53, 40240002);
            ctx.system.set_i32(54, 50270010);
            let mut a_a: f32 = 2.750000_f32;
            let mut a_b: f32 = 3.000000_f32;
            let mut a_c: Vec<f32> = vec![0.0f32; 2048];
            a_c[0] = -1.750000_f32;
            a_c[1] = 0.750000_f32;
            a_c[2] = -1.500000_f32;
            a_c[3] = 1.750000_f32;
            a_c[4] = 2.500000_f32;
            a_c[5] = 1.750000_f32;
            a_c[6] = -2.500000_f32;
            a_c[7] = -2.500000_f32;
            a_c[8] = 3.000000_f32;
            a_c[9] = -3.250000_f32;
            a_c[10] = 0.750000_f32;
            a_c[11] = -1.500000_f32;
            a_c[12] = 2.750000_f32;
            a_c[13] = 3.250000_f32;
            a_c[14] = 3.000000_f32;
            a_c[15] = 0.750000_f32;
            a_c[16] = -0.250000_f32;
            a_c[17] = -3.500000_f32;
            a_c[18] = -2.750000_f32;
            a_c[19] = 3.750000_f32;
            a_c[20] = -3.000000_f32;
            a_c[21] = 2.250000_f32;
            a_c[22] = -0.750000_f32;
            a_c[23] = -0.750000_f32;
            a_c[24] = 2.500000_f32;
            a_c[25] = 1.000000_f32;
            a_c[26] = -2.250000_f32;
            a_c[27] = 2.000000_f32;
            a_c[28] = 1.000000_f32;
            a_c[29] = -0.250000_f32;
            a_c[30] = -3.000000_f32;
            a_c[31] = -3.000000_f32;
            a42a8(&mut ctx, &mut a_a, a_b, &mut a_c);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 3));
            out.push_str(&format!("       A({:4})={:08X}\n", 1, a_a.to_bits()));
            for (idx0, &val) in a_c.iter().enumerate() {
                if val == 0.0_f32 { continue; }
                out.push_str(&format!("       C({:4})={:08X}\n", idx0 + 1, val.to_bits()));
            }
            for w in 1..=2048i32 {
                let v = ctx.system.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  SYSTEM({:4})={:08X}\n", w, v as u32));
                }
            }
        }
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/a42a8.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
