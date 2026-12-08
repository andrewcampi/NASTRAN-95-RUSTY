//! Port of `vendor/nastran95/mis/cfnor1.f` (`SUBROUTINE CFNOR1`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

#[allow(unused_mut, unused_variables, unused_assignments, unused_parens, clippy::all)]
/// Port of Fortran `SUBROUTINE CFNOR1`.
pub fn cfnor1(ctx: &mut crate::commons::Context, right: &mut [f32], left: &mut [f32], size2: i32, option: i32, ri: &mut [f32]) {
    let mut i: i32 = 0i32;
    let mut j: i32 = 0i32;
    let mut rj: [f32; 2] = [0.0f32; 2];
    let mut rsqrt: f32 = 0.0f32;
    let mut skip: bool = false;
    let mut theta2: f32 = 0.0f32;
    let mut __label: i32 = 0;
    'dispatch: loop {
        match __label {
            0 => {
                skip = false;
                __label = 5;
            }
            5 => {
                // COMPUTE INNER PRODUCT (LEFT*RIGHT)
                ri[etch_f77_rt::f_idx(1)] = 0.0_f32;
                ri[etch_f77_rt::f_idx(2)] = 0.0_f32;
                i = 1;
                let __do_end_41 = size2;
                let __do_step_41 = 2;
                while (__do_step_41 > 0 && i <= __do_end_41) || (__do_step_41 < 0 && i >= __do_end_41) {
                    j = i + 1;
                    ri[etch_f77_rt::f_idx(1)] = ri[etch_f77_rt::f_idx(1)] + left[etch_f77_rt::f_idx(i)]*right[etch_f77_rt::f_idx(i)] - left[etch_f77_rt::f_idx(j)]*right[etch_f77_rt::f_idx(j)];
                    ri[etch_f77_rt::f_idx(2)] = ri[etch_f77_rt::f_idx(2)] + left[etch_f77_rt::f_idx(j)]*right[etch_f77_rt::f_idx(i)] + left[etch_f77_rt::f_idx(i)]*right[etch_f77_rt::f_idx(j)];
                    i = i + __do_step_41;
                }
                if option == 1 {
                    __label = 50;
                    continue 'dispatch;
                }
                if skip {
                    __label = 200;
                    continue 'dispatch;
                }
                // COMPUTE MAGNITUDE OF SQUARE ROOT
                rsqrt = f32::sqrt(f32::sqrt((ri[etch_f77_rt::f_idx(1)]).powi(2)+(ri[etch_f77_rt::f_idx(2)]).powi(2)));
                if rsqrt > 0.0 {
                    __label = 30;
                    continue 'dispatch;
                }
                {
                    let mut __io_args: Vec<etch_f77_rt::FmtArg> = Vec::new();
                    etch_f77_rt::push_fmt_arg(&mut __io_args, &(ctx.xmssg.get_str(7, 25)));
                    let __unit: i32 = ctx.system.get_i32(2);
                    ctx.io.write_formatted(__unit, "A25,' 3162', //5X,'ATTEMPT TO NORMALIZE NULL VECTOR. ',       'NO ACTION TAKEN.'//", &__io_args);
                }
                __label = 50;
                continue 'dispatch;
            }
            30 => {
                // COMPUTE MODULUS OF SQUARE ROOT
                theta2 = 0.5_f32*f32::atan2(ri[etch_f77_rt::f_idx(2)], ri[etch_f77_rt::f_idx(1)]);
                // COMPUTE REAL AND IMAGINARY PARTS OF SQUARE ROOT OF INNER PRODUCT
                ri[etch_f77_rt::f_idx(1)] = rsqrt*f32::cos(theta2);
                ri[etch_f77_rt::f_idx(2)] = rsqrt*f32::sin(theta2);
                if option == 2 {
                    __label = 50;
                    continue 'dispatch;
                }
                rj[etch_f77_rt::f_idx(1)] = ri[etch_f77_rt::f_idx(1)];
                rj[etch_f77_rt::f_idx(2)] = ri[etch_f77_rt::f_idx(2)];
                // INVERT THE ABOVE COMPLEX NUMBER (THETA2 IS DUMMY)
                theta2 = 1.0_f32/((ri[etch_f77_rt::f_idx(1)]).powi(2)+(ri[etch_f77_rt::f_idx(2)]).powi(2));
                ri[etch_f77_rt::f_idx(1)] = ri[etch_f77_rt::f_idx(1)]*theta2;
                ri[etch_f77_rt::f_idx(2)] = -ri[etch_f77_rt::f_idx(2)]*theta2;
                i = 1;
                let __do_end_77 = size2;
                let __do_step_77 = 2;
                while (__do_step_77 > 0 && i <= __do_end_77) || (__do_step_77 < 0 && i >= __do_end_77) {
                    j = i + 1;
                    theta2 = right[etch_f77_rt::f_idx(i)];
                    right[etch_f77_rt::f_idx(i)] = ri[etch_f77_rt::f_idx(1)]*right[etch_f77_rt::f_idx(i)] - ri[etch_f77_rt::f_idx(2)]*right[etch_f77_rt::f_idx(j)];
                    right[etch_f77_rt::f_idx(j)] = ri[etch_f77_rt::f_idx(2)]*theta2 + ri[etch_f77_rt::f_idx(1)]*right[etch_f77_rt::f_idx(j)];
                    theta2 = left[etch_f77_rt::f_idx(i)];
                    left[etch_f77_rt::f_idx(i)] = ri[etch_f77_rt::f_idx(1)]*left[etch_f77_rt::f_idx(i)] - ri[etch_f77_rt::f_idx(2)]*left[etch_f77_rt::f_idx(j)];
                    left[etch_f77_rt::f_idx(j)] = ri[etch_f77_rt::f_idx(2)]*theta2 + ri[etch_f77_rt::f_idx(1)]*left[etch_f77_rt::f_idx(j)];
                    i = i + __do_step_77;
                }
                // ----------- SPECIAL PRINT ----------------------------------------
                if ! ctx.feerxc.get_bool(22) {
                    __label = 45;
                    continue 'dispatch;
                }
                skip = true;
                __label = 5;
                continue 'dispatch;
            }
            200 => {
                theta2 = f32::sqrt((ri[etch_f77_rt::f_idx(1)]).powi(2) + (ri[etch_f77_rt::f_idx(2)]).powi(2));
                {
                    let mut __io_args: Vec<etch_f77_rt::FmtArg> = Vec::new();
                    etch_f77_rt::push_fmt_arg(&mut __io_args, &(theta2));
                    for __el in ri.iter().take(2) {
                        etch_f77_rt::push_fmt_arg(&mut __io_args, __el);
                    }
                    let __unit: i32 = ctx.system.get_i32(2);
                    ctx.io.write_formatted(__unit, "3H --,32(4H----), /,7H CFNOR1,6X,       16HOUTPUT MAGNITUDE,E16.8,8X,2E16.8, /,3H --,32(4H----)", &__io_args);
                }
                {
                    let mut __io_args: Vec<etch_f77_rt::FmtArg> = Vec::new();
                    i = 1;
                    let __ido_end_0 = size2;
                    let __ido_step_0 = 1;
                    while (__ido_step_0 > 0 && i <= __ido_end_0) || (__ido_step_0 < 0 && i >= __ido_end_0) {
                        etch_f77_rt::push_fmt_arg(&mut __io_args, &(right[etch_f77_rt::f_idx(i)]));
                        i = i + __ido_step_0;
                    }
                    let __unit: i32 = ctx.system.get_i32(2);
                    ctx.io.write_formatted(__unit, "(1H ,4E25.16)", &__io_args);
                }
                {
                    let mut __io_args: Vec<etch_f77_rt::FmtArg> = Vec::new();
                    let __unit: i32 = ctx.system.get_i32(2);
                    ctx.io.write_formatted(__unit, "3H --,32(4H----)", &__io_args);
                }
                {
                    let mut __io_args: Vec<etch_f77_rt::FmtArg> = Vec::new();
                    i = 1;
                    let __ido_end_0 = size2;
                    let __ido_step_0 = 1;
                    while (__ido_step_0 > 0 && i <= __ido_end_0) || (__ido_step_0 < 0 && i >= __ido_end_0) {
                        etch_f77_rt::push_fmt_arg(&mut __io_args, &(left[etch_f77_rt::f_idx(i)]));
                        i = i + __ido_step_0;
                    }
                    let __unit: i32 = ctx.system.get_i32(2);
                    ctx.io.write_formatted(__unit, "(1H ,4E25.16)", &__io_args);
                }
                {
                    let mut __io_args: Vec<etch_f77_rt::FmtArg> = Vec::new();
                    let __unit: i32 = ctx.system.get_i32(2);
                    ctx.io.write_formatted(__unit, "3H --,32(4H----)", &__io_args);
                }
                __label = 45;
            }
            45 => {
                // ------------------------------------------------------------------
                ri[etch_f77_rt::f_idx(1)] = rj[etch_f77_rt::f_idx(1)];
                ri[etch_f77_rt::f_idx(2)] = rj[etch_f77_rt::f_idx(2)];
                __label = 50;
            }
            50 => {
                return;
            }
            _ => break,
        }
    }
}

#[cfg(test)]
#[allow(unused_mut)]
mod rusty_parity_tests {
    use super::*;

    #[test]
    fn cfnor1_matches_gfortran_oracle_bit_exact() {
        let mut out = String::new();
        // ---- CASE 1 ----
        {
            let mut ctx = crate::commons::Context::new();
            ctx.feerxc = etch_f77_rt::WordBuf::new_filled(2048, 1);
            ctx.feerxc.set_i32(1, 2);
            ctx.feerxc.set_i32(2, 3);
            ctx.feerxc.set_i32(3, 4);
            ctx.feerxc.set_i32(4, 1);
            ctx.feerxc.set_i32(5, 2);
            ctx.feerxc.set_i32(6, 3);
            ctx.feerxc.set_i32(7, 4);
            ctx.feerxc.set_i32(8, 1);
            ctx.feerxc.set_i32(9, 2);
            ctx.feerxc.set_i32(10, 3);
            ctx.feerxc.set_i32(11, 4);
            ctx.feerxc.set_i32(12, 1);
            ctx.feerxc.set_i32(13, 2);
            ctx.feerxc.set_i32(14, 3);
            ctx.feerxc.set_i32(15, 4);
            ctx.feerxc.set_i32(16, 1);
            ctx.system = etch_f77_rt::WordBuf::new_filled(2048, 1);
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
            ctx.xmssg = etch_f77_rt::WordBuf::new_filled(2048, 1);
            ctx.xmssg.set_i32(1, 2);
            ctx.xmssg.set_i32(2, 3);
            ctx.xmssg.set_i32(3, 4);
            ctx.xmssg.set_i32(4, 1);
            ctx.xmssg.set_i32(5, 2);
            ctx.xmssg.set_i32(6, 3);
            ctx.xmssg.set_i32(7, 4);
            ctx.xmssg.set_i32(8, 1);
            ctx.xmssg.set_i32(9, 2);
            ctx.xmssg.set_i32(10, 3);
            ctx.xmssg.set_i32(11, 4);
            ctx.xmssg.set_i32(12, 1);
            ctx.xmssg.set_i32(13, 2);
            ctx.xmssg.set_i32(14, 3);
            ctx.xmssg.set_i32(15, 4);
            ctx.xmssg.set_i32(16, 1);
            let mut a_right: Vec<f32> = vec![1.0_f32; 2048];
            a_right[0] = 2.500000_f32;
            a_right[1] = 2.500000_f32;
            a_right[2] = -3.750000_f32;
            a_right[3] = -3.250000_f32;
            a_right[4] = -3.750000_f32;
            a_right[5] = 2.000000_f32;
            a_right[6] = 1.750000_f32;
            a_right[7] = -1.750000_f32;
            a_right[8] = -3.500000_f32;
            a_right[9] = -3.500000_f32;
            a_right[10] = 0.500000_f32;
            a_right[11] = 1.750000_f32;
            a_right[12] = -2.750000_f32;
            a_right[13] = -1.750000_f32;
            a_right[14] = -2.500000_f32;
            a_right[15] = -0.250000_f32;
            a_right[16] = -0.250000_f32;
            a_right[17] = 3.250000_f32;
            a_right[18] = 3.750000_f32;
            a_right[19] = 0.250000_f32;
            a_right[20] = 3.250000_f32;
            a_right[21] = -3.250000_f32;
            a_right[22] = 3.750000_f32;
            a_right[23] = 0.500000_f32;
            a_right[24] = 2.500000_f32;
            a_right[25] = 3.250000_f32;
            a_right[26] = 3.250000_f32;
            a_right[27] = 3.750000_f32;
            a_right[28] = 0.750000_f32;
            a_right[29] = -3.750000_f32;
            a_right[30] = 1.000000_f32;
            a_right[31] = -1.500000_f32;
            let mut a_left: Vec<f32> = vec![1.0_f32; 2048];
            a_left[0] = 2.250000_f32;
            a_left[1] = 0.750000_f32;
            a_left[2] = -3.750000_f32;
            a_left[3] = -0.500000_f32;
            a_left[4] = -3.750000_f32;
            a_left[5] = 1.750000_f32;
            a_left[6] = -2.250000_f32;
            a_left[7] = -3.500000_f32;
            a_left[8] = 3.750000_f32;
            a_left[9] = 1.000000_f32;
            a_left[10] = -2.500000_f32;
            a_left[11] = 3.000000_f32;
            a_left[12] = 3.250000_f32;
            a_left[13] = 2.000000_f32;
            a_left[14] = -1.000000_f32;
            a_left[15] = 0.250000_f32;
            a_left[16] = 3.250000_f32;
            a_left[17] = 2.000000_f32;
            a_left[18] = 2.750000_f32;
            a_left[19] = 3.000000_f32;
            a_left[20] = 1.500000_f32;
            a_left[21] = 3.000000_f32;
            a_left[22] = -2.000000_f32;
            a_left[23] = 0.750000_f32;
            a_left[24] = 0.500000_f32;
            a_left[25] = 1.000000_f32;
            a_left[26] = 1.250000_f32;
            a_left[27] = 1.750000_f32;
            a_left[28] = -2.500000_f32;
            a_left[29] = -1.750000_f32;
            a_left[30] = -1.500000_f32;
            a_left[31] = 0.750000_f32;
            let mut a_size2: i32 = 1i32;
            let mut a_option: i32 = 4i32;
            let mut a_ri: Vec<f32> = vec![1.0_f32; 2048];
            a_ri[0] = -2.000000_f32;
            a_ri[1] = 2.250000_f32;
            a_ri[2] = -2.000000_f32;
            a_ri[3] = 2.250000_f32;
            a_ri[4] = -2.250000_f32;
            a_ri[5] = 3.500000_f32;
            a_ri[6] = -3.750000_f32;
            a_ri[7] = 3.500000_f32;
            a_ri[8] = 0.750000_f32;
            a_ri[9] = 3.250000_f32;
            a_ri[10] = -1.750000_f32;
            a_ri[11] = -0.250000_f32;
            a_ri[12] = -0.750000_f32;
            a_ri[13] = 1.000000_f32;
            a_ri[14] = -1.500000_f32;
            a_ri[15] = -3.000000_f32;
            a_ri[16] = 2.750000_f32;
            a_ri[17] = 2.750000_f32;
            a_ri[18] = 0.500000_f32;
            a_ri[19] = -3.750000_f32;
            a_ri[20] = -0.250000_f32;
            a_ri[21] = 3.000000_f32;
            a_ri[22] = -2.500000_f32;
            a_ri[23] = 2.500000_f32;
            a_ri[24] = 0.750000_f32;
            a_ri[25] = 2.750000_f32;
            a_ri[26] = -0.250000_f32;
            a_ri[27] = -2.750000_f32;
            a_ri[28] = -3.750000_f32;
            a_ri[29] = 1.000000_f32;
            a_ri[30] = 2.500000_f32;
            a_ri[31] = -3.000000_f32;
            cfnor1(&mut ctx, &mut a_right, &mut a_left, a_size2, a_option, &mut a_ri);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 1));
            for (idx0, &val) in a_right.iter().enumerate() {
                if val == 0.0_f32 { continue; }
                out.push_str(&format!("   RIGHT({:4})={:08X}\n", idx0 + 1, val.to_bits()));
            }
            for (idx0, &val) in a_left.iter().enumerate() {
                if val == 0.0_f32 { continue; }
                out.push_str(&format!("    LEFT({:4})={:08X}\n", idx0 + 1, val.to_bits()));
            }
            for (idx0, &val) in a_ri.iter().enumerate() {
                if val == 0.0_f32 { continue; }
                out.push_str(&format!("      RI({:4})={:08X}\n", idx0 + 1, val.to_bits()));
            }
            for w in 1..=2048i32 {
                let v = ctx.feerxc.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  FEERXC({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.system.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  SYSTEM({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.xmssg.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("   XMSSG({:4})={:08X}\n", w, v as u32));
                }
            }
        }
        // ---- CASE 2 ----
        {
            let mut ctx = crate::commons::Context::new();
            ctx.feerxc = etch_f77_rt::WordBuf::new_filled(2048, 1);
            ctx.feerxc.set_i32(1, 1);
            ctx.feerxc.set_i32(2, 2);
            ctx.feerxc.set_i32(3, 3);
            ctx.feerxc.set_i32(4, 4);
            ctx.feerxc.set_i32(5, 1);
            ctx.feerxc.set_i32(6, 2);
            ctx.feerxc.set_i32(7, 3);
            ctx.feerxc.set_i32(8, 4);
            ctx.feerxc.set_i32(9, 1);
            ctx.feerxc.set_i32(10, 2);
            ctx.feerxc.set_i32(11, 3);
            ctx.feerxc.set_i32(12, 4);
            ctx.feerxc.set_i32(13, 1);
            ctx.feerxc.set_i32(14, 2);
            ctx.feerxc.set_i32(15, 3);
            ctx.feerxc.set_i32(16, 4);
            ctx.system = etch_f77_rt::WordBuf::new_filled(2048, 1);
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
            ctx.xmssg = etch_f77_rt::WordBuf::new_filled(2048, 1);
            ctx.xmssg.set_i32(1, 1);
            ctx.xmssg.set_i32(2, 2);
            ctx.xmssg.set_i32(3, 3);
            ctx.xmssg.set_i32(4, 4);
            ctx.xmssg.set_i32(5, 1);
            ctx.xmssg.set_i32(6, 2);
            ctx.xmssg.set_i32(7, 3);
            ctx.xmssg.set_i32(8, 4);
            ctx.xmssg.set_i32(9, 1);
            ctx.xmssg.set_i32(10, 2);
            ctx.xmssg.set_i32(11, 3);
            ctx.xmssg.set_i32(12, 4);
            ctx.xmssg.set_i32(13, 1);
            ctx.xmssg.set_i32(14, 2);
            ctx.xmssg.set_i32(15, 3);
            ctx.xmssg.set_i32(16, 4);
            let mut a_right: Vec<f32> = vec![1.0_f32; 2048];
            a_right[0] = -1.500000_f32;
            a_right[1] = -0.500000_f32;
            a_right[2] = 0.750000_f32;
            a_right[3] = 0.750000_f32;
            a_right[4] = 3.750000_f32;
            a_right[5] = 3.500000_f32;
            a_right[6] = 2.000000_f32;
            a_right[7] = 2.750000_f32;
            a_right[8] = -1.250000_f32;
            a_right[9] = 0.250000_f32;
            a_right[10] = -2.500000_f32;
            a_right[11] = -1.750000_f32;
            a_right[12] = 3.000000_f32;
            a_right[13] = -0.750000_f32;
            a_right[14] = -2.250000_f32;
            a_right[15] = -2.000000_f32;
            a_right[16] = 2.000000_f32;
            a_right[17] = -0.500000_f32;
            a_right[18] = -1.500000_f32;
            a_right[19] = -3.500000_f32;
            a_right[20] = 0.750000_f32;
            a_right[21] = -2.750000_f32;
            a_right[22] = 2.250000_f32;
            a_right[23] = 0.250000_f32;
            a_right[24] = 1.250000_f32;
            a_right[25] = 3.250000_f32;
            a_right[26] = -0.750000_f32;
            a_right[27] = 3.000000_f32;
            a_right[28] = 0.750000_f32;
            a_right[29] = -1.500000_f32;
            a_right[30] = 3.250000_f32;
            a_right[31] = 2.500000_f32;
            let mut a_left: Vec<f32> = vec![1.0_f32; 2048];
            a_left[0] = 0.750000_f32;
            a_left[1] = 2.000000_f32;
            a_left[2] = -1.750000_f32;
            a_left[3] = 3.250000_f32;
            a_left[4] = 0.750000_f32;
            a_left[5] = 2.250000_f32;
            a_left[6] = -1.250000_f32;
            a_left[7] = 3.750000_f32;
            a_left[8] = 3.750000_f32;
            a_left[9] = -0.250000_f32;
            a_left[10] = -1.750000_f32;
            a_left[11] = -1.250000_f32;
            a_left[12] = 2.250000_f32;
            a_left[13] = -3.250000_f32;
            a_left[14] = 0.750000_f32;
            a_left[15] = -1.500000_f32;
            a_left[16] = -1.750000_f32;
            a_left[17] = -3.000000_f32;
            a_left[18] = 3.250000_f32;
            a_left[19] = -2.000000_f32;
            a_left[20] = -2.000000_f32;
            a_left[21] = 3.250000_f32;
            a_left[22] = -2.250000_f32;
            a_left[23] = -1.750000_f32;
            a_left[24] = -0.500000_f32;
            a_left[25] = -2.250000_f32;
            a_left[26] = 1.000000_f32;
            a_left[27] = -0.750000_f32;
            a_left[28] = 0.250000_f32;
            a_left[29] = 3.000000_f32;
            a_left[30] = -0.500000_f32;
            a_left[31] = -3.500000_f32;
            let mut a_size2: i32 = 1i32;
            let mut a_option: i32 = 1i32;
            let mut a_ri: Vec<f32> = vec![1.0_f32; 2048];
            a_ri[0] = 3.000000_f32;
            a_ri[1] = -3.250000_f32;
            a_ri[2] = 2.250000_f32;
            a_ri[3] = -1.250000_f32;
            a_ri[4] = 1.000000_f32;
            a_ri[5] = -2.250000_f32;
            a_ri[6] = -3.500000_f32;
            a_ri[7] = 0.500000_f32;
            a_ri[8] = 2.500000_f32;
            a_ri[9] = 2.750000_f32;
            a_ri[10] = 1.000000_f32;
            a_ri[11] = 3.250000_f32;
            a_ri[12] = 2.000000_f32;
            a_ri[13] = -3.750000_f32;
            a_ri[14] = 2.000000_f32;
            a_ri[15] = 3.250000_f32;
            a_ri[16] = -1.750000_f32;
            a_ri[17] = 2.000000_f32;
            a_ri[18] = 0.500000_f32;
            a_ri[19] = 3.750000_f32;
            a_ri[20] = 2.000000_f32;
            a_ri[21] = 3.750000_f32;
            a_ri[22] = -3.750000_f32;
            a_ri[23] = 2.000000_f32;
            a_ri[24] = 0.250000_f32;
            a_ri[25] = 1.000000_f32;
            a_ri[26] = 3.000000_f32;
            a_ri[27] = 0.250000_f32;
            a_ri[28] = -3.500000_f32;
            a_ri[29] = -2.750000_f32;
            a_ri[30] = 3.000000_f32;
            a_ri[31] = -3.000000_f32;
            cfnor1(&mut ctx, &mut a_right, &mut a_left, a_size2, a_option, &mut a_ri);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 2));
            for (idx0, &val) in a_right.iter().enumerate() {
                if val == 0.0_f32 { continue; }
                out.push_str(&format!("   RIGHT({:4})={:08X}\n", idx0 + 1, val.to_bits()));
            }
            for (idx0, &val) in a_left.iter().enumerate() {
                if val == 0.0_f32 { continue; }
                out.push_str(&format!("    LEFT({:4})={:08X}\n", idx0 + 1, val.to_bits()));
            }
            for (idx0, &val) in a_ri.iter().enumerate() {
                if val == 0.0_f32 { continue; }
                out.push_str(&format!("      RI({:4})={:08X}\n", idx0 + 1, val.to_bits()));
            }
            for w in 1..=2048i32 {
                let v = ctx.feerxc.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  FEERXC({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.system.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  SYSTEM({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.xmssg.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("   XMSSG({:4})={:08X}\n", w, v as u32));
                }
            }
        }
        // ---- CASE 3 ----
        {
            let mut ctx = crate::commons::Context::new();
            ctx.feerxc = etch_f77_rt::WordBuf::new_filled(2048, 1);
            ctx.feerxc.set_i32(1, 4);
            ctx.feerxc.set_i32(2, 1);
            ctx.feerxc.set_i32(3, 2);
            ctx.feerxc.set_i32(4, 3);
            ctx.feerxc.set_i32(5, 4);
            ctx.feerxc.set_i32(6, 1);
            ctx.feerxc.set_i32(7, 2);
            ctx.feerxc.set_i32(8, 3);
            ctx.feerxc.set_i32(9, 4);
            ctx.feerxc.set_i32(10, 1);
            ctx.feerxc.set_i32(11, 2);
            ctx.feerxc.set_i32(12, 3);
            ctx.feerxc.set_i32(13, 4);
            ctx.feerxc.set_i32(14, 1);
            ctx.feerxc.set_i32(15, 2);
            ctx.feerxc.set_i32(16, 3);
            ctx.system = etch_f77_rt::WordBuf::new_filled(2048, 1);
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
            ctx.xmssg = etch_f77_rt::WordBuf::new_filled(2048, 1);
            ctx.xmssg.set_i32(1, 4);
            ctx.xmssg.set_i32(2, 1);
            ctx.xmssg.set_i32(3, 2);
            ctx.xmssg.set_i32(4, 3);
            ctx.xmssg.set_i32(5, 4);
            ctx.xmssg.set_i32(6, 1);
            ctx.xmssg.set_i32(7, 2);
            ctx.xmssg.set_i32(8, 3);
            ctx.xmssg.set_i32(9, 4);
            ctx.xmssg.set_i32(10, 1);
            ctx.xmssg.set_i32(11, 2);
            ctx.xmssg.set_i32(12, 3);
            ctx.xmssg.set_i32(13, 4);
            ctx.xmssg.set_i32(14, 1);
            ctx.xmssg.set_i32(15, 2);
            ctx.xmssg.set_i32(16, 3);
            let mut a_right: Vec<f32> = vec![1.0_f32; 2048];
            a_right[0] = -3.250000_f32;
            a_right[1] = 2.250000_f32;
            a_right[2] = -2.500000_f32;
            a_right[3] = -3.250000_f32;
            a_right[4] = -2.000000_f32;
            a_right[5] = -3.500000_f32;
            a_right[6] = -0.750000_f32;
            a_right[7] = -0.500000_f32;
            a_right[8] = -1.750000_f32;
            a_right[9] = 2.250000_f32;
            a_right[10] = 3.750000_f32;
            a_right[11] = 0.750000_f32;
            a_right[12] = -1.250000_f32;
            a_right[13] = 0.500000_f32;
            a_right[14] = -1.000000_f32;
            a_right[15] = -2.500000_f32;
            a_right[16] = 2.750000_f32;
            a_right[17] = 1.500000_f32;
            a_right[18] = 1.500000_f32;
            a_right[19] = -0.750000_f32;
            a_right[20] = 1.500000_f32;
            a_right[21] = -0.750000_f32;
            a_right[22] = 1.250000_f32;
            a_right[23] = -2.500000_f32;
            a_right[24] = 2.000000_f32;
            a_right[25] = 2.500000_f32;
            a_right[26] = -2.000000_f32;
            a_right[27] = -2.250000_f32;
            a_right[28] = 2.500000_f32;
            a_right[29] = 3.250000_f32;
            a_right[30] = -3.250000_f32;
            a_right[31] = -1.750000_f32;
            let mut a_left: Vec<f32> = vec![1.0_f32; 2048];
            a_left[0] = -0.250000_f32;
            a_left[1] = -2.750000_f32;
            a_left[2] = -3.000000_f32;
            a_left[3] = 3.500000_f32;
            a_left[4] = 0.750000_f32;
            a_left[5] = -0.750000_f32;
            a_left[6] = -0.750000_f32;
            a_left[7] = 2.000000_f32;
            a_left[8] = -2.000000_f32;
            a_left[9] = 0.250000_f32;
            a_left[10] = -3.500000_f32;
            a_left[11] = -3.750000_f32;
            a_left[12] = -1.250000_f32;
            a_left[13] = -0.500000_f32;
            a_left[14] = 2.000000_f32;
            a_left[15] = -2.000000_f32;
            a_left[16] = -0.750000_f32;
            a_left[17] = 0.250000_f32;
            a_left[18] = 3.750000_f32;
            a_left[19] = 1.250000_f32;
            a_left[20] = -2.750000_f32;
            a_left[21] = -2.000000_f32;
            a_left[22] = -0.500000_f32;
            a_left[23] = 1.500000_f32;
            a_left[24] = -0.250000_f32;
            a_left[25] = 0.250000_f32;
            a_left[26] = -0.750000_f32;
            a_left[27] = 3.250000_f32;
            a_left[28] = -2.750000_f32;
            a_left[29] = -1.000000_f32;
            a_left[30] = 0.500000_f32;
            a_left[31] = 3.000000_f32;
            let mut a_size2: i32 = 4i32;
            let mut a_option: i32 = 1i32;
            let mut a_ri: Vec<f32> = vec![1.0_f32; 2048];
            a_ri[0] = 3.500000_f32;
            a_ri[1] = -2.250000_f32;
            a_ri[2] = -3.500000_f32;
            a_ri[3] = 2.250000_f32;
            a_ri[4] = -1.250000_f32;
            a_ri[5] = 1.500000_f32;
            a_ri[6] = -2.000000_f32;
            a_ri[7] = -1.000000_f32;
            a_ri[8] = 2.250000_f32;
            a_ri[9] = -0.250000_f32;
            a_ri[10] = -3.250000_f32;
            a_ri[11] = -3.750000_f32;
            a_ri[12] = -1.000000_f32;
            a_ri[13] = 2.750000_f32;
            a_ri[14] = -1.250000_f32;
            a_ri[15] = -3.000000_f32;
            a_ri[16] = 1.250000_f32;
            a_ri[17] = -3.750000_f32;
            a_ri[18] = 2.000000_f32;
            a_ri[19] = -3.500000_f32;
            a_ri[20] = -3.250000_f32;
            a_ri[21] = -3.250000_f32;
            a_ri[22] = -3.000000_f32;
            a_ri[23] = 3.000000_f32;
            a_ri[24] = -0.500000_f32;
            a_ri[25] = 3.000000_f32;
            a_ri[26] = -0.750000_f32;
            a_ri[27] = 2.250000_f32;
            a_ri[28] = -1.750000_f32;
            a_ri[29] = -3.750000_f32;
            a_ri[30] = -2.500000_f32;
            a_ri[31] = 3.750000_f32;
            cfnor1(&mut ctx, &mut a_right, &mut a_left, a_size2, a_option, &mut a_ri);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 3));
            for (idx0, &val) in a_right.iter().enumerate() {
                if val == 0.0_f32 { continue; }
                out.push_str(&format!("   RIGHT({:4})={:08X}\n", idx0 + 1, val.to_bits()));
            }
            for (idx0, &val) in a_left.iter().enumerate() {
                if val == 0.0_f32 { continue; }
                out.push_str(&format!("    LEFT({:4})={:08X}\n", idx0 + 1, val.to_bits()));
            }
            for (idx0, &val) in a_ri.iter().enumerate() {
                if val == 0.0_f32 { continue; }
                out.push_str(&format!("      RI({:4})={:08X}\n", idx0 + 1, val.to_bits()));
            }
            for w in 1..=2048i32 {
                let v = ctx.feerxc.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  FEERXC({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.system.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  SYSTEM({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.xmssg.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("   XMSSG({:4})={:08X}\n", w, v as u32));
                }
            }
        }
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/cfnor1.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
