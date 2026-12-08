//! Port of `vendor/nastran95/mis/mpy3p.f` (`SUBROUTINE MPY3P`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

#[allow(unused_mut, unused_variables, unused_assignments, unused_parens, clippy::all)]
/// Port of Fortran `SUBROUTINE MPY3P`.
pub fn mpy3p(ctx: &mut crate::commons::Context, z: &mut [f32], iz: &[i32], dz: &mut [f64]) {
    let mut __eq_0 = etch_f77_rt::WordBuf::new(16);
    let mut i: i32 = 0i32;
    let mut i1: i32 = 0i32;
    let mut i2: i32 = 0i32;
    let mut iac: i32 = 0i32;
    let mut iat: i32 = 0i32;
    let mut ii: i32 = 0i32;
    let mut iii: i32 = 0i32;
    let mut kb2: i32 = 0i32;
    let mut kj: i32 = 0i32;
    let mut kj2: i32 = 0i32;
    let mut l: i32 = 0i32;
    let mut l1: i32 = 0i32;
    let mut ll: i32 = 0i32;
    let mut llp: i32 = 0i32;
    let mut lp: i32 = 0i32;
    let mut __do_end_5: i32 = 0;
    let mut __do_step_5: i32 = 1;
    let mut __do_end_47: i32 = 0;
    let mut __do_step_47: i32 = 1;
    let mut __do_end_56: i32 = 0;
    let mut __do_step_56: i32 = 1;
    let mut __label: i32 = 0;
    'dispatch: loop {
        match __label {
            0 => {
                // *****
                // LOOP FOR ACCUMULATING SUMS.
                // *****
                kj = ctx.mpy3cp.get_i32(29) + ctx.mpy3cp.get_i32(38) - 1;
                kj2 = (ctx.mpy3cp.get_i32(29) - 1)/2 + ctx.mpy3cp.get_i32(38);
                { let __val = ctx.mpy3cp.get_i32(19) + ctx.mpy3tl.get_i32(34)*((ctx.mpy3cp.get_i32(39) - 1)*ctx.mpy3cp.get_i32(3) - 1); ctx.mpy3cp.set_i32(39, __val); }
                if ctx.mpy3tl.get_i32(33) == 2 || ctx.mpy3cp.get_i32(2) == 1 {
                    __label = 100;
                    continue 'dispatch;
                }
                // *****
                // A(T)BA CASE.
                // *****
                lp = ctx.mpy3cp.get_i32(11) - 1;
                l = 1;
                __do_end_5 = ctx.mpy3cp.get_i32(3);
                __do_step_5 = 1;
                if (__do_step_5 > 0 && l <= __do_end_5) || (__do_step_5 < 0 && l >= __do_end_5) {
                    __label = 1000005;
                } else {
                    __label = 2000005;
                }
            }
            1000005 => {
                // CALCULATE FACTOR = B(LK)*A(KJ) TO BE MULTIPLIED TO NON-ZERO TERMS IN
                // LTH COLUMN OF A(T)
                { let __val = ctx.mpy3cp.get_i32(39) + ctx.mpy3tl.get_i32(34); ctx.mpy3cp.set_i32(39, __val); }
                lp = lp + 1;
                if iz[etch_f77_rt::f_idx(lp)] == 0 {
                    __label = 90;
                    continue 'dispatch;
                }
                if ctx.mpy3tl.get_i32(34) == 2 {
                    __label = 10;
                    continue 'dispatch;
                }
                if z[etch_f77_rt::f_idx(ctx.mpy3cp.get_i32(39))] == 0.0 {
                    __label = 90;
                    continue 'dispatch;
                }
                __eq_0.set_f32(1, z[etch_f77_rt::f_idx(ctx.mpy3cp.get_i32(39))]*z[etch_f77_rt::f_idx(kj)]);
                __label = 20;
                continue 'dispatch;
            }
            10 => {
                kb2 = (ctx.mpy3cp.get_i32(39) + 1)/2;
                if dz[etch_f77_rt::f_idx(kb2)] == 0.0e0_f64 {
                    __label = 90;
                    continue 'dispatch;
                }
                __eq_0.set_f64(1, dz[etch_f77_rt::f_idx(kb2)]*dz[etch_f77_rt::f_idx(kj2)]);
                __label = 20;
            }
            20 => {
                i1 = iz[etch_f77_rt::f_idx(lp)];
                if l == ctx.mpy3cp.get_i32(3) {
                    __label = 40;
                    continue 'dispatch;
                }
                // ACCUMULATE SUMS FOR NON-ZERO TERMS IN COLUMN L OF A(T)
                l1 = l + 1;
                llp = lp;
                ll = l1;
                let __do_end_61 = ctx.mpy3cp.get_i32(3);
                let __do_step_61 = 1;
                while (__do_step_61 > 0 && ll <= __do_end_61) || (__do_step_61 < 0 && ll >= __do_end_61) {
                    llp = llp + 1;
                    if iz[etch_f77_rt::f_idx(llp)] != 0 {
                        __label = 50;
                        continue 'dispatch;
                    }
                    ll = ll + __do_step_61;
                }
                __label = 40;
            }
            40 => {
                i2 = ctx.mpy3cp.get_i32(31);
                __label = 60;
                continue 'dispatch;
            }
            50 => {
                i2 = iz[etch_f77_rt::f_idx(llp)] - 1;
                __label = 60;
            }
            60 => {
                iac = ctx.mpy3cp.get_i32(13) + i1 - 2;
                if ctx.mpy3tl.get_i32(34) == 2 {
                    __label = 80;
                    continue 'dispatch;
                }
                // SINGLE PRECISION CASE
                iat = ctx.mpy3cp.get_i32(15) + i1 - 2;
                i = i1;
                let __do_end_72 = i2;
                let __do_step_72 = 1;
                while (__do_step_72 > 0 && i <= __do_end_72) || (__do_step_72 < 0 && i >= __do_end_72) {
                    iac = iac + 1;
                    iat = iat + 1;
                    ii = ctx.mpy3cp.get_i32(17) + iz[etch_f77_rt::f_idx(iac)] - 1;
                    z[etch_f77_rt::f_idx(ii)] = z[etch_f77_rt::f_idx(ii)] + z[etch_f77_rt::f_idx(iat)]*__eq_0.get_f32(1);
                    i = i + __do_step_72;
                }
                __label = 90;
                continue 'dispatch;
            }
            80 => {
                // DOUBLE PRECISION CASE
                iat = (ctx.mpy3cp.get_i32(15) - 3)/2 + i1;
                i = i1;
                let __do_end_80 = i2;
                let __do_step_80 = 1;
                while (__do_step_80 > 0 && i <= __do_end_80) || (__do_step_80 < 0 && i >= __do_end_80) {
                    iac = iac + 1;
                    iat = iat + 1;
                    ii = (ctx.mpy3cp.get_i32(17) - 1)/2 + iz[etch_f77_rt::f_idx(iac)];
                    dz[etch_f77_rt::f_idx(ii)] = dz[etch_f77_rt::f_idx(ii)] + dz[etch_f77_rt::f_idx(iat)]*__eq_0.get_f64(1);
                    i = i + __do_step_80;
                }
                iii = (ctx.mpy3cp.get_i32(17) - 1)/2 + 1;
                __label = 90;
            }
            90 => {
                l = l + __do_step_5;
                if (__do_step_5 > 0 && l <= __do_end_5) || (__do_step_5 < 0 && l >= __do_end_5) {
                    __label = 1000005;
                    continue 'dispatch;
                }
                __label = 2000005;
            }
            2000005 => {
                __label = 999;
                continue 'dispatch;
            }
            100 => {
                // *****
                // BA CASE.
                // *****
                if ctx.mpy3tl.get_i32(34) == 2 {
                    __label = 140;
                    continue 'dispatch;
                }
                // SINGLE PRECISION CASE
                ii = ctx.mpy3cp.get_i32(17) - 1;
                i = 1;
                __do_end_47 = ctx.mpy3cp.get_i32(3);
                __do_step_47 = 1;
                if (__do_step_47 > 0 && i <= __do_end_47) || (__do_step_47 < 0 && i >= __do_end_47) {
                    __label = 1000047;
                } else {
                    __label = 2000047;
                }
            }
            1000047 => {
                ii = ii + 1;
                { let __val = ctx.mpy3cp.get_i32(39) + 1; ctx.mpy3cp.set_i32(39, __val); }
                if z[etch_f77_rt::f_idx(ctx.mpy3cp.get_i32(39))] == 0.0 {
                    __label = 130;
                    continue 'dispatch;
                }
                z[etch_f77_rt::f_idx(ii)] = z[etch_f77_rt::f_idx(ii)] + z[etch_f77_rt::f_idx(ctx.mpy3cp.get_i32(39))]*z[etch_f77_rt::f_idx(kj)];
                __label = 130;
            }
            130 => {
                i = i + __do_step_47;
                if (__do_step_47 > 0 && i <= __do_end_47) || (__do_step_47 < 0 && i >= __do_end_47) {
                    __label = 1000047;
                    continue 'dispatch;
                }
                __label = 2000047;
            }
            2000047 => {
                __label = 999;
                continue 'dispatch;
            }
            140 => {
                // DOUBLE PRECISION CASE
                ii = (ctx.mpy3cp.get_i32(17) - 1)/2;
                { let __val = (ctx.mpy3cp.get_i32(39) + 1)/2; ctx.mpy3cp.set_i32(39, __val); }
                i = 1;
                __do_end_56 = ctx.mpy3cp.get_i32(3);
                __do_step_56 = 1;
                if (__do_step_56 > 0 && i <= __do_end_56) || (__do_step_56 < 0 && i >= __do_end_56) {
                    __label = 1000056;
                } else {
                    __label = 2000056;
                }
            }
            1000056 => {
                ii = ii + 1;
                { let __val = ctx.mpy3cp.get_i32(39) + 1; ctx.mpy3cp.set_i32(39, __val); }
                if dz[etch_f77_rt::f_idx(ctx.mpy3cp.get_i32(39))] == 0.0e0_f64 {
                    __label = 150;
                    continue 'dispatch;
                }
                dz[etch_f77_rt::f_idx(ii)] = dz[etch_f77_rt::f_idx(ii)] + dz[etch_f77_rt::f_idx(ctx.mpy3cp.get_i32(39))]*dz[etch_f77_rt::f_idx(kj2)];
                __label = 150;
            }
            150 => {
                i = i + __do_step_56;
                if (__do_step_56 > 0 && i <= __do_end_56) || (__do_step_56 < 0 && i >= __do_end_56) {
                    __label = 1000056;
                    continue 'dispatch;
                }
                __label = 2000056;
            }
            2000056 => {
                __label = 999;
            }
            999 => {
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
    fn mpy3p_matches_gfortran_oracle_bit_exact() {
        let mut out = String::new();
        // ---- CASE 1 ----
        {
            let mut ctx = crate::commons::Context::new();
            ctx.mpy3cp = etch_f77_rt::WordBuf::new_filled(2048, 1);
            ctx.mpy3cp.set_i32(1, 2);
            ctx.mpy3cp.set_i32(2, 3);
            ctx.mpy3cp.set_i32(3, 4);
            ctx.mpy3cp.set_i32(4, 1);
            ctx.mpy3cp.set_i32(5, 2);
            ctx.mpy3cp.set_i32(6, 3);
            ctx.mpy3cp.set_i32(7, 4);
            ctx.mpy3cp.set_i32(8, 1);
            ctx.mpy3cp.set_i32(9, 2);
            ctx.mpy3cp.set_i32(10, 3);
            ctx.mpy3cp.set_i32(11, 4);
            ctx.mpy3cp.set_i32(12, 1);
            ctx.mpy3cp.set_i32(13, 2);
            ctx.mpy3cp.set_i32(14, 3);
            ctx.mpy3cp.set_i32(15, 4);
            ctx.mpy3cp.set_i32(16, 1);
            ctx.mpy3tl = etch_f77_rt::WordBuf::new_filled(2048, 1);
            ctx.mpy3tl.set_i32(1, 2);
            ctx.mpy3tl.set_i32(2, 3);
            ctx.mpy3tl.set_i32(3, 4);
            ctx.mpy3tl.set_i32(4, 1);
            ctx.mpy3tl.set_i32(5, 2);
            ctx.mpy3tl.set_i32(6, 3);
            ctx.mpy3tl.set_i32(7, 4);
            ctx.mpy3tl.set_i32(8, 1);
            ctx.mpy3tl.set_i32(9, 2);
            ctx.mpy3tl.set_i32(10, 3);
            ctx.mpy3tl.set_i32(11, 4);
            ctx.mpy3tl.set_i32(12, 1);
            ctx.mpy3tl.set_i32(13, 2);
            ctx.mpy3tl.set_i32(14, 3);
            ctx.mpy3tl.set_i32(15, 4);
            ctx.mpy3tl.set_i32(16, 1);
            let mut a_z: Vec<f32> = vec![1.0_f32; 2048];
            a_z[0] = -0.500000_f32;
            a_z[1] = 2.500000_f32;
            a_z[2] = -3.250000_f32;
            a_z[3] = 2.750000_f32;
            a_z[4] = -0.750000_f32;
            a_z[5] = -2.000000_f32;
            a_z[6] = 3.500000_f32;
            a_z[7] = -3.750000_f32;
            a_z[8] = 2.000000_f32;
            a_z[9] = 2.250000_f32;
            a_z[10] = -1.500000_f32;
            a_z[11] = 2.500000_f32;
            a_z[12] = -2.750000_f32;
            a_z[13] = 1.750000_f32;
            a_z[14] = -1.750000_f32;
            a_z[15] = 3.000000_f32;
            a_z[16] = -3.250000_f32;
            a_z[17] = 2.500000_f32;
            a_z[18] = 2.500000_f32;
            a_z[19] = -0.250000_f32;
            a_z[20] = -0.250000_f32;
            a_z[21] = -2.500000_f32;
            a_z[22] = 0.500000_f32;
            a_z[23] = -2.000000_f32;
            a_z[24] = 0.750000_f32;
            a_z[25] = -1.750000_f32;
            a_z[26] = 0.250000_f32;
            a_z[27] = -0.750000_f32;
            a_z[28] = 0.750000_f32;
            a_z[29] = 3.750000_f32;
            a_z[30] = 0.250000_f32;
            a_z[31] = 3.000000_f32;
            let mut a_iz: Vec<i32> = vec![1i32; 2048];
            a_iz[0] = 1i32;
            a_iz[1] = 2i32;
            a_iz[2] = 3i32;
            a_iz[3] = 4i32;
            a_iz[4] = 1i32;
            a_iz[5] = 2i32;
            a_iz[6] = 3i32;
            a_iz[7] = 4i32;
            a_iz[8] = 1i32;
            a_iz[9] = 2i32;
            a_iz[10] = 3i32;
            a_iz[11] = 4i32;
            a_iz[12] = 1i32;
            a_iz[13] = 2i32;
            a_iz[14] = 3i32;
            a_iz[15] = 4i32;
            a_iz[16] = 1i32;
            a_iz[17] = 2i32;
            a_iz[18] = 3i32;
            a_iz[19] = 4i32;
            a_iz[20] = 1i32;
            a_iz[21] = 2i32;
            a_iz[22] = 3i32;
            a_iz[23] = 4i32;
            a_iz[24] = 1i32;
            a_iz[25] = 2i32;
            a_iz[26] = 3i32;
            a_iz[27] = 4i32;
            a_iz[28] = 1i32;
            a_iz[29] = 2i32;
            a_iz[30] = 3i32;
            a_iz[31] = 4i32;
            let mut a_dz: Vec<f64> = vec![1.0_f64; 2048];
            a_dz[0] = 0.750000_f64;
            a_dz[1] = -2.750000_f64;
            a_dz[2] = 3.500000_f64;
            a_dz[3] = 0.750000_f64;
            a_dz[4] = 1.750000_f64;
            a_dz[5] = -0.250000_f64;
            a_dz[6] = -1.750000_f64;
            a_dz[7] = 0.250000_f64;
            a_dz[8] = 2.250000_f64;
            a_dz[9] = -1.250000_f64;
            a_dz[10] = -0.500000_f64;
            a_dz[11] = -3.750000_f64;
            a_dz[12] = -3.000000_f64;
            a_dz[13] = 0.750000_f64;
            a_dz[14] = -0.750000_f64;
            a_dz[15] = -2.500000_f64;
            a_dz[16] = 0.250000_f64;
            a_dz[17] = 3.500000_f64;
            a_dz[18] = 1.000000_f64;
            a_dz[19] = 3.250000_f64;
            a_dz[20] = 3.750000_f64;
            a_dz[21] = 2.000000_f64;
            a_dz[22] = 1.500000_f64;
            a_dz[23] = -0.750000_f64;
            a_dz[24] = 3.750000_f64;
            a_dz[25] = 3.000000_f64;
            a_dz[26] = 0.750000_f64;
            a_dz[27] = 2.250000_f64;
            a_dz[28] = -1.500000_f64;
            a_dz[29] = -0.500000_f64;
            a_dz[30] = -3.000000_f64;
            a_dz[31] = 3.750000_f64;
            mpy3p(&mut ctx, &mut a_z, &a_iz, &mut a_dz);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 1));
            for (idx0, &val) in a_z.iter().enumerate() {
                if val == 0.0_f32 { continue; }
                out.push_str(&format!("       Z({:4})={:08X}\n", idx0 + 1, val.to_bits()));
            }
            for (idx0, &val) in a_dz.iter().enumerate() {
                if val == 0.0_f64 { continue; }
                out.push_str(&format!("      DZ({:4})={:016X}\n", idx0 + 1, val.to_bits()));
            }
            for w in 1..=2048i32 {
                let v = ctx.mpy3cp.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  MPY3CP({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.mpy3tl.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  MPY3TL({:4})={:08X}\n", w, v as u32));
                }
            }
        }
        // ---- CASE 2 ----
        {
            let mut ctx = crate::commons::Context::new();
            ctx.mpy3cp = etch_f77_rt::WordBuf::new_filled(2048, 1);
            ctx.mpy3cp.set_i32(1, 1);
            ctx.mpy3cp.set_i32(2, 2);
            ctx.mpy3cp.set_i32(3, 3);
            ctx.mpy3cp.set_i32(4, 4);
            ctx.mpy3cp.set_i32(5, 1);
            ctx.mpy3cp.set_i32(6, 2);
            ctx.mpy3cp.set_i32(7, 3);
            ctx.mpy3cp.set_i32(8, 4);
            ctx.mpy3cp.set_i32(9, 1);
            ctx.mpy3cp.set_i32(10, 2);
            ctx.mpy3cp.set_i32(11, 3);
            ctx.mpy3cp.set_i32(12, 4);
            ctx.mpy3cp.set_i32(13, 1);
            ctx.mpy3cp.set_i32(14, 2);
            ctx.mpy3cp.set_i32(15, 3);
            ctx.mpy3cp.set_i32(16, 4);
            ctx.mpy3tl = etch_f77_rt::WordBuf::new_filled(2048, 1);
            ctx.mpy3tl.set_i32(1, 1);
            ctx.mpy3tl.set_i32(2, 2);
            ctx.mpy3tl.set_i32(3, 3);
            ctx.mpy3tl.set_i32(4, 4);
            ctx.mpy3tl.set_i32(5, 1);
            ctx.mpy3tl.set_i32(6, 2);
            ctx.mpy3tl.set_i32(7, 3);
            ctx.mpy3tl.set_i32(8, 4);
            ctx.mpy3tl.set_i32(9, 1);
            ctx.mpy3tl.set_i32(10, 2);
            ctx.mpy3tl.set_i32(11, 3);
            ctx.mpy3tl.set_i32(12, 4);
            ctx.mpy3tl.set_i32(13, 1);
            ctx.mpy3tl.set_i32(14, 2);
            ctx.mpy3tl.set_i32(15, 3);
            ctx.mpy3tl.set_i32(16, 4);
            let mut a_z: Vec<f32> = vec![1.0_f32; 2048];
            a_z[0] = -1.000000_f32;
            a_z[1] = -1.500000_f32;
            a_z[2] = 1.750000_f32;
            a_z[3] = 1.250000_f32;
            a_z[4] = 0.750000_f32;
            a_z[5] = -0.250000_f32;
            a_z[6] = 3.750000_f32;
            a_z[7] = 2.000000_f32;
            a_z[8] = 3.500000_f32;
            a_z[9] = 3.750000_f32;
            a_z[10] = 0.250000_f32;
            a_z[11] = -2.750000_f32;
            a_z[12] = 1.750000_f32;
            a_z[13] = -1.500000_f32;
            a_z[14] = 0.750000_f32;
            a_z[15] = -1.500000_f32;
            a_z[16] = 3.500000_f32;
            a_z[17] = -0.250000_f32;
            a_z[18] = 2.250000_f32;
            a_z[19] = -3.250000_f32;
            a_z[20] = 1.000000_f32;
            a_z[21] = -2.250000_f32;
            a_z[22] = -2.250000_f32;
            a_z[23] = 2.750000_f32;
            a_z[24] = 1.750000_f32;
            a_z[25] = 1.000000_f32;
            a_z[26] = 1.500000_f32;
            a_z[27] = -1.000000_f32;
            a_z[28] = -1.250000_f32;
            a_z[29] = 1.250000_f32;
            a_z[30] = -1.750000_f32;
            a_z[31] = -1.500000_f32;
            let mut a_iz: Vec<i32> = vec![1i32; 2048];
            a_iz[0] = 4i32;
            a_iz[1] = 1i32;
            a_iz[2] = 2i32;
            a_iz[3] = 3i32;
            a_iz[4] = 4i32;
            a_iz[5] = 1i32;
            a_iz[6] = 2i32;
            a_iz[7] = 3i32;
            a_iz[8] = 4i32;
            a_iz[9] = 1i32;
            a_iz[10] = 2i32;
            a_iz[11] = 3i32;
            a_iz[12] = 4i32;
            a_iz[13] = 1i32;
            a_iz[14] = 2i32;
            a_iz[15] = 3i32;
            a_iz[16] = 4i32;
            a_iz[17] = 1i32;
            a_iz[18] = 2i32;
            a_iz[19] = 3i32;
            a_iz[20] = 4i32;
            a_iz[21] = 1i32;
            a_iz[22] = 2i32;
            a_iz[23] = 3i32;
            a_iz[24] = 4i32;
            a_iz[25] = 1i32;
            a_iz[26] = 2i32;
            a_iz[27] = 3i32;
            a_iz[28] = 4i32;
            a_iz[29] = 1i32;
            a_iz[30] = 2i32;
            a_iz[31] = 3i32;
            let mut a_dz: Vec<f64> = vec![1.0_f64; 2048];
            a_dz[0] = 0.750000_f64;
            a_dz[1] = -1.500000_f64;
            a_dz[2] = 0.250000_f64;
            a_dz[3] = -3.750000_f64;
            a_dz[4] = 0.500000_f64;
            a_dz[5] = -3.250000_f64;
            a_dz[6] = 3.750000_f64;
            a_dz[7] = -2.750000_f64;
            a_dz[8] = -2.750000_f64;
            a_dz[9] = 0.750000_f64;
            a_dz[10] = -3.000000_f64;
            a_dz[11] = -3.250000_f64;
            a_dz[12] = 0.250000_f64;
            a_dz[13] = -0.750000_f64;
            a_dz[14] = 3.000000_f64;
            a_dz[15] = 2.750000_f64;
            a_dz[16] = 1.250000_f64;
            a_dz[17] = -1.000000_f64;
            a_dz[18] = -3.750000_f64;
            a_dz[19] = -2.500000_f64;
            a_dz[20] = -1.500000_f64;
            a_dz[21] = 0.750000_f64;
            a_dz[22] = -3.000000_f64;
            a_dz[23] = -1.250000_f64;
            a_dz[24] = -1.250000_f64;
            a_dz[25] = 1.250000_f64;
            a_dz[26] = 1.000000_f64;
            a_dz[27] = 1.000000_f64;
            a_dz[28] = 0.750000_f64;
            a_dz[29] = 2.500000_f64;
            a_dz[30] = 0.750000_f64;
            a_dz[31] = -1.750000_f64;
            mpy3p(&mut ctx, &mut a_z, &a_iz, &mut a_dz);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 2));
            for (idx0, &val) in a_z.iter().enumerate() {
                if val == 0.0_f32 { continue; }
                out.push_str(&format!("       Z({:4})={:08X}\n", idx0 + 1, val.to_bits()));
            }
            for (idx0, &val) in a_dz.iter().enumerate() {
                if val == 0.0_f64 { continue; }
                out.push_str(&format!("      DZ({:4})={:016X}\n", idx0 + 1, val.to_bits()));
            }
            for w in 1..=2048i32 {
                let v = ctx.mpy3cp.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  MPY3CP({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.mpy3tl.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  MPY3TL({:4})={:08X}\n", w, v as u32));
                }
            }
        }
        // ---- CASE 3 ----
        {
            let mut ctx = crate::commons::Context::new();
            ctx.mpy3cp = etch_f77_rt::WordBuf::new_filled(2048, 1);
            ctx.mpy3cp.set_i32(1, 4);
            ctx.mpy3cp.set_i32(2, 1);
            ctx.mpy3cp.set_i32(3, 2);
            ctx.mpy3cp.set_i32(4, 3);
            ctx.mpy3cp.set_i32(5, 4);
            ctx.mpy3cp.set_i32(6, 1);
            ctx.mpy3cp.set_i32(7, 2);
            ctx.mpy3cp.set_i32(8, 3);
            ctx.mpy3cp.set_i32(9, 4);
            ctx.mpy3cp.set_i32(10, 1);
            ctx.mpy3cp.set_i32(11, 2);
            ctx.mpy3cp.set_i32(12, 3);
            ctx.mpy3cp.set_i32(13, 4);
            ctx.mpy3cp.set_i32(14, 1);
            ctx.mpy3cp.set_i32(15, 2);
            ctx.mpy3cp.set_i32(16, 3);
            ctx.mpy3tl = etch_f77_rt::WordBuf::new_filled(2048, 1);
            ctx.mpy3tl.set_i32(1, 4);
            ctx.mpy3tl.set_i32(2, 1);
            ctx.mpy3tl.set_i32(3, 2);
            ctx.mpy3tl.set_i32(4, 3);
            ctx.mpy3tl.set_i32(5, 4);
            ctx.mpy3tl.set_i32(6, 1);
            ctx.mpy3tl.set_i32(7, 2);
            ctx.mpy3tl.set_i32(8, 3);
            ctx.mpy3tl.set_i32(9, 4);
            ctx.mpy3tl.set_i32(10, 1);
            ctx.mpy3tl.set_i32(11, 2);
            ctx.mpy3tl.set_i32(12, 3);
            ctx.mpy3tl.set_i32(13, 4);
            ctx.mpy3tl.set_i32(14, 1);
            ctx.mpy3tl.set_i32(15, 2);
            ctx.mpy3tl.set_i32(16, 3);
            let mut a_z: Vec<f32> = vec![1.0_f32; 2048];
            a_z[0] = -1.250000_f32;
            a_z[1] = -2.750000_f32;
            a_z[2] = -3.000000_f32;
            a_z[3] = 1.250000_f32;
            a_z[4] = 2.500000_f32;
            a_z[5] = 0.250000_f32;
            a_z[6] = 1.000000_f32;
            a_z[7] = 0.500000_f32;
            a_z[8] = -2.500000_f32;
            a_z[9] = 0.750000_f32;
            a_z[10] = 1.250000_f32;
            a_z[11] = -0.250000_f32;
            a_z[12] = -0.250000_f32;
            a_z[13] = -1.750000_f32;
            a_z[14] = -0.250000_f32;
            a_z[15] = -0.750000_f32;
            a_z[16] = 3.250000_f32;
            a_z[17] = -1.000000_f32;
            a_z[18] = 0.250000_f32;
            a_z[19] = -2.500000_f32;
            a_z[20] = 0.750000_f32;
            a_z[21] = -1.500000_f32;
            a_z[22] = 3.000000_f32;
            a_z[23] = 0.500000_f32;
            a_z[24] = -3.500000_f32;
            a_z[25] = -3.000000_f32;
            a_z[26] = -0.250000_f32;
            a_z[27] = -3.250000_f32;
            a_z[28] = 1.500000_f32;
            a_z[29] = 1.500000_f32;
            a_z[30] = 3.250000_f32;
            a_z[31] = 1.500000_f32;
            let mut a_iz: Vec<i32> = vec![1i32; 2048];
            a_iz[0] = 3i32;
            a_iz[1] = 4i32;
            a_iz[2] = 1i32;
            a_iz[3] = 2i32;
            a_iz[4] = 3i32;
            a_iz[5] = 4i32;
            a_iz[6] = 1i32;
            a_iz[7] = 2i32;
            a_iz[8] = 3i32;
            a_iz[9] = 4i32;
            a_iz[10] = 1i32;
            a_iz[11] = 2i32;
            a_iz[12] = 3i32;
            a_iz[13] = 4i32;
            a_iz[14] = 1i32;
            a_iz[15] = 2i32;
            a_iz[16] = 3i32;
            a_iz[17] = 4i32;
            a_iz[18] = 1i32;
            a_iz[19] = 2i32;
            a_iz[20] = 3i32;
            a_iz[21] = 4i32;
            a_iz[22] = 1i32;
            a_iz[23] = 2i32;
            a_iz[24] = 3i32;
            a_iz[25] = 4i32;
            a_iz[26] = 1i32;
            a_iz[27] = 2i32;
            a_iz[28] = 3i32;
            a_iz[29] = 4i32;
            a_iz[30] = 1i32;
            a_iz[31] = 2i32;
            let mut a_dz: Vec<f64> = vec![1.0_f64; 2048];
            a_dz[0] = -3.750000_f64;
            a_dz[1] = 1.000000_f64;
            a_dz[2] = 1.750000_f64;
            a_dz[3] = -1.000000_f64;
            a_dz[4] = 1.750000_f64;
            a_dz[5] = 2.500000_f64;
            a_dz[6] = 3.500000_f64;
            a_dz[7] = -0.250000_f64;
            a_dz[8] = -3.000000_f64;
            a_dz[9] = -1.250000_f64;
            a_dz[10] = -0.500000_f64;
            a_dz[11] = 2.750000_f64;
            a_dz[12] = -0.750000_f64;
            a_dz[13] = -2.000000_f64;
            a_dz[14] = 2.250000_f64;
            a_dz[15] = 1.500000_f64;
            a_dz[16] = -1.750000_f64;
            a_dz[17] = -3.750000_f64;
            a_dz[18] = -2.250000_f64;
            a_dz[19] = 0.250000_f64;
            a_dz[20] = 3.500000_f64;
            a_dz[21] = 0.500000_f64;
            a_dz[22] = 2.250000_f64;
            a_dz[23] = 1.000000_f64;
            a_dz[24] = -3.000000_f64;
            a_dz[25] = -3.250000_f64;
            a_dz[26] = 1.500000_f64;
            a_dz[27] = 3.750000_f64;
            a_dz[28] = 1.750000_f64;
            a_dz[29] = -1.750000_f64;
            a_dz[30] = -2.500000_f64;
            a_dz[31] = 2.000000_f64;
            mpy3p(&mut ctx, &mut a_z, &a_iz, &mut a_dz);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 3));
            for (idx0, &val) in a_z.iter().enumerate() {
                if val == 0.0_f32 { continue; }
                out.push_str(&format!("       Z({:4})={:08X}\n", idx0 + 1, val.to_bits()));
            }
            for (idx0, &val) in a_dz.iter().enumerate() {
                if val == 0.0_f64 { continue; }
                out.push_str(&format!("      DZ({:4})={:016X}\n", idx0 + 1, val.to_bits()));
            }
            for w in 1..=2048i32 {
                let v = ctx.mpy3cp.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  MPY3CP({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.mpy3tl.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  MPY3TL({:4})={:08X}\n", w, v as u32));
                }
            }
        }
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/mpy3p.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
