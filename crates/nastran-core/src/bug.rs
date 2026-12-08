//! Port of `vendor/nastran95/mis/bug.f` (`SUBROUTINE BUG`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

/// `DATA NWPL / 14 /`.
pub const NWPL: i32 = 14i32;
/// `DATA LIMIT / 5000 /`.
pub const LIMIT: i32 = 5000i32;

#[allow(unused_mut, unused_variables, unused_assignments, unused_parens, clippy::all)]
fn bug_impl(__entry: i32, ctx: &mut crate::commons::Context, name: &mut [f32], loc: &mut i32, buf: &mut [f32], nwds: i32) {
    let mut __eq_0 = etch_f77_rt::WordBuf::new(28);
    let mut blank: etch_f77_rt::FStr = etch_f77_rt::FStr::from_str(4, "    ");
    let mut err: etch_f77_rt::FStr = etch_f77_rt::FStr::from_str(8, "(ERR)");
    let mut i: i32 = 0i32;
    let mut j: i32 = 0i32;
    let mut l: i32 = 0i32;
    let mut line: i32 = 0i32;
    let mut xloc: etch_f77_rt::FStr = etch_f77_rt::FStr::from_str(4, "LOC");
    let mut zero: etch_f77_rt::FStr = etch_f77_rt::FStr::from_str(8, " 00 ");
    let mut __label: i32 = __entry;
    'dispatch: loop {
        match __label {
            0 => {
                crate::sswtch::sswtch(ctx, 20, &mut l);
                if l == 0 {
                    return;
                }
                __label = 5;
                continue 'dispatch;
            }
            3000000 => {
                __label = 5;
            }
            5 => {
                // ==============================
                if nwds < 0 {
                    return;
                }
                l = 2;
                i = 0;
                {
                    let __stg_w_2: i32 = 1i32 + (((1) - (1i32))) * 2i32;
                    let mut __stg_2 = __eq_0.get_str(__stg_w_2, 8);
                    let __argv_2 = name[etch_f77_rt::f_idx(2)];
                    crate::a42a8::a42k8(ctx, &mut name[etch_f77_rt::f_idx(1)], __argv_2, &mut __stg_2);
                    __eq_0.set_str_bytes((__stg_w_2 - 1) * 4, 8, &__stg_2);
                }
                {
                    let mut __pun_0: Vec<f32> = vec![f32::from_bits(((*loc)) as u32)];
                    let __stg_w_1: i32 = 1i32 + (((3) - (1i32))) * 1i32;
                    let __stg_n_1: usize = (((29i32 - __stg_w_1).max(1) as usize + 1 - 1) / 1).max(1);
                    let mut __stg_1: Vec<etch_f77_rt::FStr> = (0..__stg_n_1).map(|__j| __eq_0.get_str(__stg_w_1 + (__j as i32) * 1, 4)).collect();
                    let __alt_ret = crate::int2a8::int2k8(ctx, &__pun_0, &mut __stg_1);
                    (*loc) = __pun_0[0].to_bits() as i32;
                    for (__j, __v) in __stg_1.into_iter().enumerate() { __eq_0.set_str_bytes(((__stg_w_1 + (__j as i32) * 1) - 1) * 4, 4, &__v); }
                    match __alt_ret {
                        1 => { __label = 20; continue 'dispatch; }
                        _ => {}
                    }
                }
                { let __boff = ((1 - 1) * 4) + (((4) - 1)) * 4; let __rhs = (__eq_0.get_str_bytes(((1 - 1) * 4) + (((3) - 1)) * 4, 4)).as_ref().clone(); __eq_0.set_str_bytes(__boff, 4, &__rhs); }
                { let __boff = ((1 - 1) * 4) + (((3) - 1)) * 4; let __rhs = (xloc).as_ref().clone(); __eq_0.set_str_bytes(__boff, 4, &__rhs); }
                __label = 10;
            }
            10 => {
                if i >= nwds {
                    __label = 60;
                    continue 'dispatch;
                }
                __label = 15;
            }
            15 => {
                i = i + 1;
                l = l + 1;
                j = { let __argv_1 = (buf[etch_f77_rt::f_idx(i)]).to_bits() as i32; let __fn_ret = crate::numtyp::numtyp(ctx, __argv_1); __fn_ret } + 1;
                match j {
                    1 => { __label = 25; continue 'dispatch; }
                    2 => { __label = 30; continue 'dispatch; }
                    3 => { __label = 35; continue 'dispatch; }
                    4 => { __label = 40; continue 'dispatch; }
                    _ => {}
                }
                __label = 20;
            }
            20 => {
                // ZERO,INT,REAL,BCD
                { let __boff = ((1 - 1) * 4) + (((l) - 1)) * 8; let __rhs = (err).as_ref().clone(); __eq_0.set_str_bytes(__boff, 8, &__rhs); }
                __label = 55;
                continue 'dispatch;
            }
            25 => {
                { let __boff = ((1 - 1) * 4) + (((l) - 1)) * 8; let __rhs = (zero).as_ref().clone(); __eq_0.set_str_bytes(__boff, 8, &__rhs); }
                __label = 55;
                continue 'dispatch;
            }
            30 => {
                {
                    let __stg_w_1: i32 = 1i32 + (((l) - (1i32))) * 2i32;
                    let __stg_n_1: usize = (((29i32 - __stg_w_1).max(1) as usize + 2 - 1) / 2).max(1);
                    let mut __stg_1: Vec<etch_f77_rt::FStr> = (0..__stg_n_1).map(|__j| __eq_0.get_str(__stg_w_1 + (__j as i32) * 2, 8)).collect();
                    let __alt_ret = crate::int2a8::int2k8(ctx, &buf[etch_f77_rt::f_idx(i)..], &mut __stg_1);
                    for (__j, __v) in __stg_1.into_iter().enumerate() { __eq_0.set_str_bytes(((__stg_w_1 + (__j as i32) * 2) - 1) * 4, 8, &__v); }
                    match __alt_ret {
                        1 => { __label = 20; continue 'dispatch; }
                        _ => {}
                    }
                }
                __label = 55;
                continue 'dispatch;
            }
            35 => {
                {
                    let __stg_w_1: i32 = 1i32 + (((l) - (1i32))) * 2i32;
                    let __stg_n_1: usize = (((29i32 - __stg_w_1).max(1) as usize + 2 - 1) / 2).max(1);
                    let mut __stg_1: Vec<etch_f77_rt::FStr> = (0..__stg_n_1).map(|__j| __eq_0.get_str(__stg_w_1 + (__j as i32) * 2, 8)).collect();
                    let __alt_ret = crate::int2a8::fp2k8(ctx, &buf[etch_f77_rt::f_idx(i)..], &mut __stg_1);
                    for (__j, __v) in __stg_1.into_iter().enumerate() { __eq_0.set_str_bytes(((__stg_w_1 + (__j as i32) * 2) - 1) * 4, 8, &__v); }
                    match __alt_ret {
                        1 => { __label = 20; continue 'dispatch; }
                        _ => {}
                    }
                }
                __label = 55;
                continue 'dispatch;
            }
            40 => {
                {
                    let __stg_w_2: i32 = 1i32 + (((l) - (1i32))) * 2i32;
                    let mut __stg_2 = __eq_0.get_str(__stg_w_2, 8);
                    let __argv_2 = buf[etch_f77_rt::f_idx(i+1)];
                    crate::a42a8::a42k8(ctx, &mut buf[etch_f77_rt::f_idx(i)], __argv_2, &mut __stg_2);
                    __eq_0.set_str_bytes((__stg_w_2 - 1) * 4, 8, &__stg_2);
                }
                if { let __argv_1 = (buf[etch_f77_rt::f_idx(i+1)]).to_bits() as i32; let __fn_ret = crate::numtyp::numtyp(ctx, __argv_1); __fn_ret } != 3 {
                    __label = 45;
                    continue 'dispatch;
                }
                i = i + 1;
                __label = 50;
                continue 'dispatch;
            }
            45 => {
                { let __boff = ((1 - 1) * 4) + (((l*2) - 1)) * 4; let __rhs = (blank).as_ref().clone(); __eq_0.set_str_bytes(__boff, 4, &__rhs); }
                __label = 50;
            }
            50 => {
                if i >= nwds {
                    __label = 60;
                    continue 'dispatch;
                }
                __label = 55;
            }
            55 => {
                if l < NWPL {
                    __label = 10;
                    continue 'dispatch;
                }
                __label = 60;
            }
            60 => {
                if l > 0 {
                    {
                        let mut __io_args: Vec<etch_f77_rt::FmtArg> = Vec::new();
                        j = 1;
                        let __ido_end_0 = l;
                        let __ido_step_0 = 1;
                        while (__ido_step_0 > 0 && j <= __ido_end_0) || (__ido_step_0 < 0 && j >= __ido_end_0) {
                            etch_f77_rt::push_fmt_arg(&mut __io_args, &(__eq_0.get_str_bytes(((1 - 1) * 4) + (((j) - 1)) * 8, 8)));
                            j = j + __ido_step_0;
                        }
                        let __unit: i32 = ctx.system.get_i32(2);
                        ctx.io.write_formatted(__unit, "2X,14(A8,1X)", &__io_args);
                    }
                }
                line = line + 1;
                if line > LIMIT {
                    __label = 70;
                    continue 'dispatch;
                }
                l = 0;
                if i < nwds {
                    __label = 15;
                    continue 'dispatch;
                }
                return;
            }
            70 => {
                {
                    let mut __io_args: Vec<etch_f77_rt::FmtArg> = Vec::new();
                    etch_f77_rt::push_fmt_arg(&mut __io_args, &(LIMIT));
                    let __unit: i32 = ctx.system.get_i32(2);
                    ctx.io.write_formatted(__unit, "/2X,'PRINT LINES IN BUG EXCEEDS LIMIT OF',I6", &__io_args);
                }
                return;
            }
            _ => break,
        }
    }
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_parens, clippy::all)]
/// Port of Fortran `SUBROUTINE BUG`.
pub fn bug(ctx: &mut crate::commons::Context, name: &mut [f32], loc: &mut i32, buf: &mut [f32], nwds: i32) {
    bug_impl(0, ctx, name, loc, buf, nwds)
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_parens, clippy::all)]
/// Port of Fortran `ENTRY BUG1` (inside `BUG`).
pub fn bug1(ctx: &mut crate::commons::Context, name: &mut [f32], loc: &mut i32, buf: &mut [f32], nwds: i32) {
    bug_impl(3000000, ctx, name, loc, buf, nwds)
}

#[cfg(test)]
#[allow(unused_mut)]
mod rusty_parity_tests {
    use super::*;

    #[test]
    fn bug_matches_gfortran_oracle_bit_exact() {
        let mut out = String::new();
        // ---- CASE 1 ----
        {
            let mut ctx = crate::commons::Context::new();
            ctx.system = etch_f77_rt::WordBuf::new_filled(2048, 0);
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
            let mut a_name: Vec<f32> = vec![0.0f32; 2048];
            a_name[0] = -3.000000_f32;
            a_name[1] = 3.750000_f32;
            a_name[2] = 1.750000_f32;
            a_name[3] = 0.750000_f32;
            a_name[4] = 1.500000_f32;
            a_name[5] = 3.500000_f32;
            a_name[6] = -0.500000_f32;
            a_name[7] = 0.500000_f32;
            a_name[8] = 0.750000_f32;
            a_name[9] = -0.250000_f32;
            a_name[10] = -2.750000_f32;
            a_name[11] = 3.000000_f32;
            a_name[12] = -1.500000_f32;
            a_name[13] = -3.000000_f32;
            a_name[14] = 1.750000_f32;
            a_name[15] = -1.000000_f32;
            a_name[16] = -0.750000_f32;
            a_name[17] = 2.750000_f32;
            a_name[18] = 0.750000_f32;
            a_name[19] = -0.500000_f32;
            a_name[20] = -3.750000_f32;
            a_name[21] = -2.500000_f32;
            a_name[22] = 2.000000_f32;
            a_name[23] = 1.000000_f32;
            a_name[24] = 0.750000_f32;
            a_name[25] = 2.000000_f32;
            a_name[26] = -0.500000_f32;
            a_name[27] = -3.500000_f32;
            a_name[28] = -1.750000_f32;
            a_name[29] = 3.500000_f32;
            a_name[30] = -3.000000_f32;
            a_name[31] = 1.750000_f32;
            let mut a_loc: i32 = 2i32;
            let mut a_buf: Vec<f32> = vec![0.0f32; 2048];
            a_buf[0] = -1.000000_f32;
            a_buf[1] = 2.500000_f32;
            a_buf[2] = 1.000000_f32;
            a_buf[3] = -2.750000_f32;
            a_buf[4] = -1.500000_f32;
            a_buf[5] = -2.500000_f32;
            a_buf[6] = 1.250000_f32;
            a_buf[7] = -3.250000_f32;
            a_buf[8] = 1.250000_f32;
            a_buf[9] = -3.750000_f32;
            a_buf[10] = -0.750000_f32;
            a_buf[11] = 1.500000_f32;
            a_buf[12] = -3.750000_f32;
            a_buf[13] = 2.500000_f32;
            a_buf[14] = 1.250000_f32;
            a_buf[15] = 0.250000_f32;
            a_buf[16] = 0.500000_f32;
            a_buf[17] = 2.750000_f32;
            a_buf[18] = -3.250000_f32;
            a_buf[19] = 3.500000_f32;
            a_buf[20] = 1.750000_f32;
            a_buf[21] = 0.500000_f32;
            a_buf[22] = 2.000000_f32;
            a_buf[23] = -3.000000_f32;
            a_buf[24] = -1.500000_f32;
            a_buf[25] = 1.000000_f32;
            a_buf[26] = 0.500000_f32;
            a_buf[27] = 3.000000_f32;
            a_buf[28] = 1.750000_f32;
            a_buf[29] = -2.250000_f32;
            a_buf[30] = -3.250000_f32;
            a_buf[31] = 1.750000_f32;
            let mut a_nwds: i32 = 2i32;
            bug(&mut ctx, &mut a_name, &mut a_loc, &mut a_buf, a_nwds);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 1));
            for (idx0, &val) in a_name.iter().enumerate() {
                if val == 0.0_f32 { continue; }
                out.push_str(&format!("    NAME({:4})={:08X}\n", idx0 + 1, val.to_bits()));
            }
            out.push_str(&format!("     LOC({:4})={:08X}\n", 1, a_loc as u32));
            for (idx0, &val) in a_buf.iter().enumerate() {
                if val == 0.0_f32 { continue; }
                out.push_str(&format!("     BUF({:4})={:08X}\n", idx0 + 1, val.to_bits()));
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
            ctx.system = etch_f77_rt::WordBuf::new_filled(2048, 0);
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
            let mut a_name: Vec<f32> = vec![0.0f32; 2048];
            a_name[0] = 0.000000_f32;
            a_name[1] = 0.000000_f32;
            a_name[2] = 0.000000_f32;
            a_name[3] = -0.250000_f32;
            a_name[4] = 3.500000_f32;
            a_name[5] = -1.750000_f32;
            a_name[6] = 1.750000_f32;
            a_name[7] = 1.500000_f32;
            a_name[8] = 0.250000_f32;
            a_name[9] = -3.500000_f32;
            a_name[10] = -3.500000_f32;
            a_name[11] = -2.750000_f32;
            a_name[12] = -0.250000_f32;
            a_name[13] = -1.250000_f32;
            a_name[14] = -3.000000_f32;
            a_name[15] = -2.250000_f32;
            a_name[16] = 3.000000_f32;
            a_name[17] = 3.750000_f32;
            a_name[18] = 0.000000_f32;
            a_name[19] = 3.250000_f32;
            a_name[20] = -0.750000_f32;
            a_name[21] = -0.750000_f32;
            a_name[22] = -2.500000_f32;
            a_name[23] = 3.250000_f32;
            a_name[24] = -1.000000_f32;
            a_name[25] = 0.500000_f32;
            a_name[26] = 3.750000_f32;
            a_name[27] = -3.500000_f32;
            a_name[28] = -0.750000_f32;
            a_name[29] = -0.250000_f32;
            a_name[30] = 2.500000_f32;
            a_name[31] = -2.750000_f32;
            let mut a_loc: i32 = 1i32;
            let mut a_buf: Vec<f32> = vec![0.0f32; 2048];
            a_buf[0] = 0.000000_f32;
            a_buf[1] = 0.000000_f32;
            a_buf[2] = 0.000000_f32;
            a_buf[3] = 0.500000_f32;
            a_buf[4] = -2.000000_f32;
            a_buf[5] = 2.500000_f32;
            a_buf[6] = -2.250000_f32;
            a_buf[7] = 1.000000_f32;
            a_buf[8] = -0.750000_f32;
            a_buf[9] = -2.750000_f32;
            a_buf[10] = -0.750000_f32;
            a_buf[11] = 0.250000_f32;
            a_buf[12] = -2.000000_f32;
            a_buf[13] = 1.750000_f32;
            a_buf[14] = -3.000000_f32;
            a_buf[15] = 1.000000_f32;
            a_buf[16] = -0.750000_f32;
            a_buf[17] = -1.250000_f32;
            a_buf[18] = -3.000000_f32;
            a_buf[19] = -3.250000_f32;
            a_buf[20] = 0.500000_f32;
            a_buf[21] = 3.250000_f32;
            a_buf[22] = 3.500000_f32;
            a_buf[23] = -2.250000_f32;
            a_buf[24] = 3.500000_f32;
            a_buf[25] = -0.250000_f32;
            a_buf[26] = -1.750000_f32;
            a_buf[27] = 1.500000_f32;
            a_buf[28] = -0.250000_f32;
            a_buf[29] = 1.750000_f32;
            a_buf[30] = 2.250000_f32;
            a_buf[31] = -3.000000_f32;
            let mut a_nwds: i32 = 1i32;
            bug(&mut ctx, &mut a_name, &mut a_loc, &mut a_buf, a_nwds);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 2));
            for (idx0, &val) in a_name.iter().enumerate() {
                if val == 0.0_f32 { continue; }
                out.push_str(&format!("    NAME({:4})={:08X}\n", idx0 + 1, val.to_bits()));
            }
            out.push_str(&format!("     LOC({:4})={:08X}\n", 1, a_loc as u32));
            for (idx0, &val) in a_buf.iter().enumerate() {
                if val == 0.0_f32 { continue; }
                out.push_str(&format!("     BUF({:4})={:08X}\n", idx0 + 1, val.to_bits()));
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
            ctx.system = etch_f77_rt::WordBuf::new_filled(2048, 0);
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
            let mut a_name: Vec<f32> = vec![0.0f32; 2048];
            a_name[0] = -3.750000_f32;
            a_name[1] = 2.750000_f32;
            a_name[2] = -2.250000_f32;
            a_name[3] = -2.000000_f32;
            a_name[4] = 0.750000_f32;
            a_name[5] = -1.250000_f32;
            a_name[6] = -0.250000_f32;
            a_name[7] = 0.750000_f32;
            a_name[8] = -2.750000_f32;
            a_name[9] = 1.750000_f32;
            a_name[10] = 0.750000_f32;
            a_name[11] = -3.000000_f32;
            a_name[12] = -3.250000_f32;
            a_name[13] = -3.750000_f32;
            a_name[14] = 0.750000_f32;
            a_name[15] = -0.250000_f32;
            a_name[16] = -1.000000_f32;
            a_name[17] = -3.000000_f32;
            a_name[18] = -1.500000_f32;
            a_name[19] = 2.250000_f32;
            a_name[20] = -1.750000_f32;
            a_name[21] = 2.000000_f32;
            a_name[22] = 0.250000_f32;
            a_name[23] = 0.750000_f32;
            a_name[24] = -1.000000_f32;
            a_name[25] = -3.500000_f32;
            a_name[26] = -2.250000_f32;
            a_name[27] = -1.750000_f32;
            a_name[28] = 2.000000_f32;
            a_name[29] = 3.750000_f32;
            a_name[30] = -3.750000_f32;
            a_name[31] = 1.250000_f32;
            let mut a_loc: i32 = 3i32;
            let mut a_buf: Vec<f32> = vec![0.0f32; 2048];
            a_buf[0] = 1.250000_f32;
            a_buf[1] = 1.750000_f32;
            a_buf[2] = -1.000000_f32;
            a_buf[3] = -3.500000_f32;
            a_buf[4] = 0.500000_f32;
            a_buf[5] = 3.750000_f32;
            a_buf[6] = 1.500000_f32;
            a_buf[7] = 1.500000_f32;
            a_buf[8] = -1.750000_f32;
            a_buf[9] = -3.000000_f32;
            a_buf[10] = 3.500000_f32;
            a_buf[11] = -2.500000_f32;
            a_buf[12] = -0.500000_f32;
            a_buf[13] = -1.250000_f32;
            a_buf[14] = 3.500000_f32;
            a_buf[15] = 3.500000_f32;
            a_buf[16] = 3.750000_f32;
            a_buf[17] = -0.750000_f32;
            a_buf[18] = 2.250000_f32;
            a_buf[19] = -2.750000_f32;
            a_buf[20] = 0.250000_f32;
            a_buf[21] = -2.250000_f32;
            a_buf[22] = -0.250000_f32;
            a_buf[23] = -3.250000_f32;
            a_buf[24] = -0.250000_f32;
            a_buf[25] = 2.000000_f32;
            a_buf[26] = -2.750000_f32;
            a_buf[27] = 0.500000_f32;
            a_buf[28] = -3.500000_f32;
            a_buf[29] = -1.750000_f32;
            a_buf[30] = -2.250000_f32;
            a_buf[31] = -1.250000_f32;
            let mut a_nwds: i32 = 1i32;
            bug(&mut ctx, &mut a_name, &mut a_loc, &mut a_buf, a_nwds);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 3));
            for (idx0, &val) in a_name.iter().enumerate() {
                if val == 0.0_f32 { continue; }
                out.push_str(&format!("    NAME({:4})={:08X}\n", idx0 + 1, val.to_bits()));
            }
            out.push_str(&format!("     LOC({:4})={:08X}\n", 1, a_loc as u32));
            for (idx0, &val) in a_buf.iter().enumerate() {
                if val == 0.0_f32 { continue; }
                out.push_str(&format!("     BUF({:4})={:08X}\n", idx0 + 1, val.to_bits()));
            }
            for w in 1..=2048i32 {
                let v = ctx.system.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  SYSTEM({:4})={:08X}\n", w, v as u32));
                }
            }
        }
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/bug.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
