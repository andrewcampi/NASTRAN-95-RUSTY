//! Port of `vendor/nastran95/mis/sdcom2.f` (`SUBROUTINE SDCOM2`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

/// `DATA EPSI / 1.D-36 /`.
pub const EPSI: f64 = 1.0e-36_f64;

#[allow(unused_mut, unused_variables, unused_assignments, unused_parens, clippy::all)]
/// Port of Fortran `SUBROUTINE SDCOM2`.
pub fn sdcom2(ctx: &mut crate::commons::Context, p: &mut [f64], ac: &[i32], wa: &[f64], wb: &mut [f64]) {
    let mut i: i32 = 0i32;
    let mut iend: i32 = 0i32;
    let mut ijmk: i32 = 0i32;
    let mut ilmk: i32 = 0i32;
    let mut istart: i32 = 0i32;
    let mut j: i32 = 0i32;
    let mut k: i32 = 0i32;
    let mut k1: i32 = 0i32;
    let mut l: i32 = 0i32;
    let mut pi: f64 = 0.0f64;
    let mut __do_end_7: i32 = 0;
    let mut __do_step_7: i32 = 1;
    let mut __do_end_16: i32 = 0;
    let mut __do_step_16: i32 = 1;
    let mut __do_end_27: i32 = 0;
    let mut __do_step_27: i32 = 1;
    let mut __do_end_32: i32 = 0;
    let mut __do_step_32: i32 = 1;
    let mut __do_end_61: i32 = 0;
    let mut __do_step_61: i32 = 1;
    let mut __do_end_66: i32 = 0;
    let mut __do_step_66: i32 = 1;
    let mut __label: i32 = 0;
    'dispatch: loop {
        match __label {
            0 => {
                j = 1;
                l = 1;
                k1 = ctx.sdcomx.get_i32(6) + 1;
                iend = i32::min(ctx.sdcomx.get_i32(6), ctx.sdcomx.get_i32(7));
                istart = i32::max(k1, ctx.sdcomx.get_i32(4));
                if ctx.sdcomx.get_i32(2) == ctx.sdcomx.get_i32(6) {
                    __label = 200;
                    continue 'dispatch;
                }
                if ctx.sdcomx.get_i32(4) > ctx.sdcomx.get_i32(6) {
                    __label = 100;
                    continue 'dispatch;
                }
                i = ctx.sdcomx.get_i32(4);
                __do_end_7 = iend;
                __do_step_7 = 1;
                if (__do_step_7 > 0 && i <= __do_end_7) || (__do_step_7 < 0 && i >= __do_end_7) {
                    __label = 1000007;
                } else {
                    __label = 2000007;
                }
            }
            1000007 => {
                pi = -p[etch_f77_rt::f_idx(i)]/p[etch_f77_rt::f_idx(1)];
                if f64::abs(pi) < EPSI {
                    pi = 0.0e0_f64;
                }
                ijmk = j - i;
                ilmk = l - i;
                k = i;
                let __do_end_20 = ctx.sdcomx.get_i32(6);
                let __do_step_20 = 1;
                while (__do_step_20 > 0 && k <= __do_end_20) || (__do_step_20 < 0 && k >= __do_end_20) {
                    wb[etch_f77_rt::f_idx(k+ijmk)] = pi*p[etch_f77_rt::f_idx(k)] + wa[etch_f77_rt::f_idx(k+ilmk)];
                    k = k + __do_step_20;
                }
                l = ilmk + k1;
                k = k1;
                __do_end_16 = ctx.sdcomx.get_i32(2);
                __do_step_16 = 1;
                if (__do_step_16 > 0 && k <= __do_end_16) || (__do_step_16 < 0 && k >= __do_end_16) {
                    __label = 1000016;
                } else {
                    __label = 2000016;
                }
            }
            1000016 => {
                if ac[etch_f77_rt::f_idx(k)] > 0 {
                    __label = 12;
                    continue 'dispatch;
                }
                wb[etch_f77_rt::f_idx(k+ijmk)] = pi*p[etch_f77_rt::f_idx(k)];
                __label = 18;
                continue 'dispatch;
            }
            12 => {
                wb[etch_f77_rt::f_idx(k+ijmk)] = pi*p[etch_f77_rt::f_idx(k)] + wa[etch_f77_rt::f_idx(l)];
                l = l + 1;
                __label = 18;
            }
            18 => {
                k = k + __do_step_16;
                if (__do_step_16 > 0 && k <= __do_end_16) || (__do_step_16 < 0 && k >= __do_end_16) {
                    __label = 1000016;
                    continue 'dispatch;
                }
                __label = 2000016;
            }
            2000016 => {
                j = ijmk + ctx.sdcomx.get_i32(2) + 1;
                p[etch_f77_rt::f_idx(i)] = pi;
                i = i + __do_step_7;
                if (__do_step_7 > 0 && i <= __do_end_7) || (__do_step_7 < 0 && i >= __do_end_7) {
                    __label = 1000007;
                    continue 'dispatch;
                }
                __label = 2000007;
            }
            2000007 => {
                if ctx.sdcomx.get_i32(6) >= ctx.sdcomx.get_i32(7) {
                    return;
                }
                __label = 100;
            }
            100 => {
                i = istart;
                __do_end_27 = ctx.sdcomx.get_i32(7);
                __do_step_27 = 1;
                if (__do_step_27 > 0 && i <= __do_end_27) || (__do_step_27 < 0 && i >= __do_end_27) {
                    __label = 1000027;
                } else {
                    __label = 2000027;
                }
            }
            1000027 => {
                pi = -p[etch_f77_rt::f_idx(i)]/p[etch_f77_rt::f_idx(1)];
                if f64::abs(pi) < EPSI {
                    pi = 0.0e0_f64;
                }
                ijmk = j - i;
                if ac[etch_f77_rt::f_idx(i)] < 0 {
                    __label = 120;
                    continue 'dispatch;
                }
                k = i;
                __do_end_32 = ctx.sdcomx.get_i32(2);
                __do_step_32 = 1;
                if (__do_step_32 > 0 && k <= __do_end_32) || (__do_step_32 < 0 && k >= __do_end_32) {
                    __label = 1000032;
                } else {
                    __label = 2000032;
                }
            }
            1000032 => {
                if ac[etch_f77_rt::f_idx(k)] > 0 {
                    __label = 112;
                    continue 'dispatch;
                }
                wb[etch_f77_rt::f_idx(k+ijmk)] = pi*p[etch_f77_rt::f_idx(k)];
                __label = 118;
                continue 'dispatch;
            }
            112 => {
                wb[etch_f77_rt::f_idx(k+ijmk)] = pi*p[etch_f77_rt::f_idx(k)] + wa[etch_f77_rt::f_idx(l)];
                l = l + 1;
                __label = 118;
            }
            118 => {
                k = k + __do_step_32;
                if (__do_step_32 > 0 && k <= __do_end_32) || (__do_step_32 < 0 && k >= __do_end_32) {
                    __label = 1000032;
                    continue 'dispatch;
                }
                __label = 2000032;
            }
            2000032 => {
                __label = 140;
                continue 'dispatch;
            }
            120 => {
                k = i;
                let __do_end_48 = ctx.sdcomx.get_i32(2);
                let __do_step_48 = 1;
                while (__do_step_48 > 0 && k <= __do_end_48) || (__do_step_48 < 0 && k >= __do_end_48) {
                    wb[etch_f77_rt::f_idx(k+ijmk)] = pi*p[etch_f77_rt::f_idx(k)];
                    k = k + __do_step_48;
                }
                __label = 140;
            }
            140 => {
                j = ijmk + ctx.sdcomx.get_i32(2) + 1;
                p[etch_f77_rt::f_idx(i)] = pi;
                i = i + __do_step_27;
                if (__do_step_27 > 0 && i <= __do_end_27) || (__do_step_27 < 0 && i >= __do_end_27) {
                    __label = 1000027;
                    continue 'dispatch;
                }
                __label = 2000027;
            }
            2000027 => {
                return;
            }
            200 => {
                if ctx.sdcomx.get_i32(4) > ctx.sdcomx.get_i32(6) {
                    __label = 300;
                    continue 'dispatch;
                }
                i = ctx.sdcomx.get_i32(4);
                let __do_end_57 = iend;
                let __do_step_57 = 1;
                while (__do_step_57 > 0 && i <= __do_end_57) || (__do_step_57 < 0 && i >= __do_end_57) {
                    pi = -p[etch_f77_rt::f_idx(i)]/p[etch_f77_rt::f_idx(1)];
                    if f64::abs(pi) < EPSI {
                        pi = 0.0e0_f64;
                    }
                    ijmk = j - i;
                    ilmk = l - i;
                    k = i;
                    let __do_end_62 = ctx.sdcomx.get_i32(6);
                    let __do_step_62 = 1;
                    while (__do_step_62 > 0 && k <= __do_end_62) || (__do_step_62 < 0 && k >= __do_end_62) {
                        wb[etch_f77_rt::f_idx(k+ijmk)] = pi*p[etch_f77_rt::f_idx(k)] + wa[etch_f77_rt::f_idx(k+ilmk)];
                        k = k + __do_step_62;
                    }
                    j = ijmk + k1;
                    l = ilmk + k1;
                    p[etch_f77_rt::f_idx(i)] = pi;
                    i = i + __do_step_57;
                }
                if ctx.sdcomx.get_i32(6) >= ctx.sdcomx.get_i32(7) {
                    return;
                }
                __label = 300;
            }
            300 => {
                i = istart;
                __do_end_61 = ctx.sdcomx.get_i32(7);
                __do_step_61 = 1;
                if (__do_step_61 > 0 && i <= __do_end_61) || (__do_step_61 < 0 && i >= __do_end_61) {
                    __label = 1000061;
                } else {
                    __label = 2000061;
                }
            }
            1000061 => {
                pi = -p[etch_f77_rt::f_idx(i)]/p[etch_f77_rt::f_idx(1)];
                if f64::abs(pi) < EPSI {
                    pi = 0.0e0_f64;
                }
                ijmk = j - i;
                if ac[etch_f77_rt::f_idx(i)] < 0 {
                    __label = 320;
                    continue 'dispatch;
                }
                k = i;
                __do_end_66 = ctx.sdcomx.get_i32(2);
                __do_step_66 = 1;
                if (__do_step_66 > 0 && k <= __do_end_66) || (__do_step_66 < 0 && k >= __do_end_66) {
                    __label = 1000066;
                } else {
                    __label = 2000066;
                }
            }
            1000066 => {
                if ac[etch_f77_rt::f_idx(k)] > 0 {
                    __label = 312;
                    continue 'dispatch;
                }
                wb[etch_f77_rt::f_idx(k+ijmk)] = pi*p[etch_f77_rt::f_idx(k)];
                __label = 318;
                continue 'dispatch;
            }
            312 => {
                wb[etch_f77_rt::f_idx(k+ijmk)] = pi*p[etch_f77_rt::f_idx(k)] + wa[etch_f77_rt::f_idx(l)];
                l = l + 1;
                __label = 318;
            }
            318 => {
                k = k + __do_step_66;
                if (__do_step_66 > 0 && k <= __do_end_66) || (__do_step_66 < 0 && k >= __do_end_66) {
                    __label = 1000066;
                    continue 'dispatch;
                }
                __label = 2000066;
            }
            2000066 => {
                __label = 340;
                continue 'dispatch;
            }
            320 => {
                k = i;
                let __do_end_83 = ctx.sdcomx.get_i32(2);
                let __do_step_83 = 1;
                while (__do_step_83 > 0 && k <= __do_end_83) || (__do_step_83 < 0 && k >= __do_end_83) {
                    wb[etch_f77_rt::f_idx(k+ijmk)] = pi*p[etch_f77_rt::f_idx(k)];
                    k = k + __do_step_83;
                }
                __label = 340;
            }
            340 => {
                j = ijmk + ctx.sdcomx.get_i32(2) + 1;
                p[etch_f77_rt::f_idx(i)] = pi;
                i = i + __do_step_61;
                if (__do_step_61 > 0 && i <= __do_end_61) || (__do_step_61 < 0 && i >= __do_end_61) {
                    __label = 1000061;
                    continue 'dispatch;
                }
                __label = 2000061;
            }
            2000061 => {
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
    fn sdcom2_matches_gfortran_oracle_bit_exact() {
        let mut out = String::new();
        // ---- CASE 1 ----
        {
            let mut ctx = crate::commons::Context::new();
            ctx.sdcomx = etch_f77_rt::WordBuf::new(2048);
            ctx.sdcomx.set_i32(1, 2);
            ctx.sdcomx.set_i32(2, 3);
            ctx.sdcomx.set_i32(3, 4);
            ctx.sdcomx.set_i32(4, 1);
            ctx.sdcomx.set_i32(5, 2);
            ctx.sdcomx.set_i32(6, 3);
            ctx.sdcomx.set_i32(7, 4);
            ctx.sdcomx.set_i32(8, 1);
            ctx.sdcomx.set_i32(9, 2);
            ctx.sdcomx.set_i32(10, 3);
            ctx.sdcomx.set_i32(11, 4);
            ctx.sdcomx.set_i32(12, 1);
            ctx.sdcomx.set_i32(13, 2);
            ctx.sdcomx.set_i32(14, 3);
            ctx.sdcomx.set_i32(15, 4);
            ctx.sdcomx.set_i32(16, 1);
            let mut a_p: Vec<f64> = vec![0.0f64; 2048];
            a_p[0] = 0.750000_f64;
            a_p[1] = 1.000000_f64;
            a_p[2] = -2.000000_f64;
            a_p[3] = 3.250000_f64;
            a_p[4] = 3.000000_f64;
            a_p[5] = 2.750000_f64;
            a_p[6] = -1.000000_f64;
            a_p[7] = 1.500000_f64;
            a_p[8] = 3.750000_f64;
            a_p[9] = -2.750000_f64;
            a_p[10] = -2.750000_f64;
            a_p[11] = 2.000000_f64;
            a_p[12] = -0.250000_f64;
            a_p[13] = 0.500000_f64;
            a_p[14] = -1.500000_f64;
            a_p[15] = -2.500000_f64;
            a_p[16] = -3.750000_f64;
            a_p[17] = 0.250000_f64;
            a_p[18] = -2.000000_f64;
            a_p[19] = -0.500000_f64;
            a_p[20] = 0.500000_f64;
            a_p[21] = -0.750000_f64;
            a_p[22] = -3.000000_f64;
            a_p[23] = -3.000000_f64;
            a_p[24] = -2.250000_f64;
            a_p[25] = -1.000000_f64;
            a_p[26] = 2.250000_f64;
            a_p[27] = 0.750000_f64;
            a_p[28] = 1.750000_f64;
            a_p[29] = 1.750000_f64;
            a_p[30] = 1.000000_f64;
            a_p[31] = 0.250000_f64;
            let mut a_ac: Vec<i32> = vec![0i32; 2048];
            a_ac[0] = 1i32;
            a_ac[1] = 2i32;
            a_ac[2] = 3i32;
            a_ac[3] = 4i32;
            a_ac[4] = 1i32;
            a_ac[5] = 2i32;
            a_ac[6] = 3i32;
            a_ac[7] = 4i32;
            a_ac[8] = 1i32;
            a_ac[9] = 2i32;
            a_ac[10] = 3i32;
            a_ac[11] = 4i32;
            a_ac[12] = 1i32;
            a_ac[13] = 2i32;
            a_ac[14] = 3i32;
            a_ac[15] = 4i32;
            a_ac[16] = 1i32;
            a_ac[17] = 2i32;
            a_ac[18] = 3i32;
            a_ac[19] = 4i32;
            a_ac[20] = 1i32;
            a_ac[21] = 2i32;
            a_ac[22] = 3i32;
            a_ac[23] = 4i32;
            a_ac[24] = 1i32;
            a_ac[25] = 2i32;
            a_ac[26] = 3i32;
            a_ac[27] = 4i32;
            a_ac[28] = 1i32;
            a_ac[29] = 2i32;
            a_ac[30] = 3i32;
            a_ac[31] = 4i32;
            let mut a_wa: Vec<f64> = vec![0.0f64; 2048];
            a_wa[0] = 0.500000_f64;
            a_wa[1] = 0.750000_f64;
            a_wa[2] = -2.750000_f64;
            a_wa[3] = -0.750000_f64;
            a_wa[4] = 0.500000_f64;
            a_wa[5] = -2.750000_f64;
            a_wa[6] = -2.750000_f64;
            a_wa[7] = 0.250000_f64;
            a_wa[8] = 3.250000_f64;
            a_wa[9] = -1.000000_f64;
            a_wa[10] = 1.500000_f64;
            a_wa[11] = 0.250000_f64;
            a_wa[12] = 0.250000_f64;
            a_wa[13] = -3.000000_f64;
            a_wa[14] = -2.250000_f64;
            a_wa[15] = 1.000000_f64;
            a_wa[16] = 3.500000_f64;
            a_wa[17] = 1.500000_f64;
            a_wa[18] = -2.750000_f64;
            a_wa[19] = 3.000000_f64;
            a_wa[20] = 3.000000_f64;
            a_wa[21] = 2.500000_f64;
            a_wa[22] = -1.500000_f64;
            a_wa[23] = -1.250000_f64;
            a_wa[24] = -1.000000_f64;
            a_wa[25] = -0.500000_f64;
            a_wa[26] = -3.250000_f64;
            a_wa[27] = 2.000000_f64;
            a_wa[28] = 0.750000_f64;
            a_wa[29] = -1.000000_f64;
            a_wa[30] = -0.750000_f64;
            a_wa[31] = -2.000000_f64;
            let mut a_wb: Vec<f64> = vec![0.0f64; 2048];
            a_wb[0] = -1.500000_f64;
            a_wb[1] = 3.500000_f64;
            a_wb[2] = 1.750000_f64;
            a_wb[3] = -2.500000_f64;
            a_wb[4] = 3.000000_f64;
            a_wb[5] = -1.250000_f64;
            a_wb[6] = -0.500000_f64;
            a_wb[7] = 2.750000_f64;
            a_wb[8] = -3.750000_f64;
            a_wb[9] = 2.250000_f64;
            a_wb[10] = 2.750000_f64;
            a_wb[11] = 2.750000_f64;
            a_wb[12] = -2.000000_f64;
            a_wb[13] = 0.750000_f64;
            a_wb[14] = -0.250000_f64;
            a_wb[15] = -3.000000_f64;
            a_wb[16] = 0.500000_f64;
            a_wb[17] = 1.000000_f64;
            a_wb[18] = 2.750000_f64;
            a_wb[19] = -1.250000_f64;
            a_wb[20] = -3.500000_f64;
            a_wb[21] = -1.250000_f64;
            a_wb[22] = 0.750000_f64;
            a_wb[23] = 2.250000_f64;
            a_wb[24] = 1.000000_f64;
            a_wb[25] = -0.250000_f64;
            a_wb[26] = 0.500000_f64;
            a_wb[27] = -0.250000_f64;
            a_wb[28] = 0.750000_f64;
            a_wb[29] = -2.750000_f64;
            a_wb[30] = 0.250000_f64;
            a_wb[31] = 1.250000_f64;
            sdcom2(&mut ctx, &mut a_p, &a_ac, &a_wa, &mut a_wb);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 1));
            for (idx0, &val) in a_p.iter().enumerate() {
                if val == 0.0_f64 { continue; }
                out.push_str(&format!("       P({:4})={:016X}\n", idx0 + 1, val.to_bits()));
            }
            for (idx0, &val) in a_wb.iter().enumerate() {
                if val == 0.0_f64 { continue; }
                out.push_str(&format!("      WB({:4})={:016X}\n", idx0 + 1, val.to_bits()));
            }
            for w in 1..=2048i32 {
                let v = ctx.sdcomx.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  SDCOMX({:4})={:08X}\n", w, v as u32));
                }
            }
        }
        // ---- CASE 2 ----
        {
            let mut ctx = crate::commons::Context::new();
            ctx.sdcomx = etch_f77_rt::WordBuf::new(2048);
            ctx.sdcomx.set_i32(1, 1);
            ctx.sdcomx.set_i32(2, 2);
            ctx.sdcomx.set_i32(3, 3);
            ctx.sdcomx.set_i32(4, 4);
            ctx.sdcomx.set_i32(5, 1);
            ctx.sdcomx.set_i32(6, 2);
            ctx.sdcomx.set_i32(7, 3);
            ctx.sdcomx.set_i32(8, 4);
            ctx.sdcomx.set_i32(9, 1);
            ctx.sdcomx.set_i32(10, 2);
            ctx.sdcomx.set_i32(11, 3);
            ctx.sdcomx.set_i32(12, 4);
            ctx.sdcomx.set_i32(13, 1);
            ctx.sdcomx.set_i32(14, 2);
            ctx.sdcomx.set_i32(15, 3);
            ctx.sdcomx.set_i32(16, 4);
            let mut a_p: Vec<f64> = vec![0.0f64; 2048];
            a_p[0] = -3.250000_f64;
            a_p[1] = 1.500000_f64;
            a_p[2] = -0.750000_f64;
            a_p[3] = 3.500000_f64;
            a_p[4] = 0.500000_f64;
            a_p[5] = -3.500000_f64;
            a_p[6] = 3.000000_f64;
            a_p[7] = -0.750000_f64;
            a_p[8] = 3.750000_f64;
            a_p[9] = -3.000000_f64;
            a_p[10] = 2.250000_f64;
            a_p[11] = 2.500000_f64;
            a_p[12] = -2.500000_f64;
            a_p[13] = -0.500000_f64;
            a_p[14] = -0.750000_f64;
            a_p[15] = -1.000000_f64;
            a_p[16] = -2.000000_f64;
            a_p[17] = 3.250000_f64;
            a_p[18] = 0.500000_f64;
            a_p[19] = -3.000000_f64;
            a_p[20] = -2.000000_f64;
            a_p[21] = 1.750000_f64;
            a_p[22] = -3.500000_f64;
            a_p[23] = 3.750000_f64;
            a_p[24] = -0.250000_f64;
            a_p[25] = 2.750000_f64;
            a_p[26] = -3.500000_f64;
            a_p[27] = 0.750000_f64;
            a_p[28] = -0.750000_f64;
            a_p[29] = 0.500000_f64;
            a_p[30] = -3.000000_f64;
            a_p[31] = 3.250000_f64;
            let mut a_ac: Vec<i32> = vec![0i32; 2048];
            a_ac[0] = 4i32;
            a_ac[1] = 1i32;
            a_ac[2] = 2i32;
            a_ac[3] = 3i32;
            a_ac[4] = 4i32;
            a_ac[5] = 1i32;
            a_ac[6] = 2i32;
            a_ac[7] = 3i32;
            a_ac[8] = 4i32;
            a_ac[9] = 1i32;
            a_ac[10] = 2i32;
            a_ac[11] = 3i32;
            a_ac[12] = 4i32;
            a_ac[13] = 1i32;
            a_ac[14] = 2i32;
            a_ac[15] = 3i32;
            a_ac[16] = 4i32;
            a_ac[17] = 1i32;
            a_ac[18] = 2i32;
            a_ac[19] = 3i32;
            a_ac[20] = 4i32;
            a_ac[21] = 1i32;
            a_ac[22] = 2i32;
            a_ac[23] = 3i32;
            a_ac[24] = 4i32;
            a_ac[25] = 1i32;
            a_ac[26] = 2i32;
            a_ac[27] = 3i32;
            a_ac[28] = 4i32;
            a_ac[29] = 1i32;
            a_ac[30] = 2i32;
            a_ac[31] = 3i32;
            let mut a_wa: Vec<f64> = vec![0.0f64; 2048];
            a_wa[0] = -1.500000_f64;
            a_wa[1] = 0.750000_f64;
            a_wa[2] = -0.250000_f64;
            a_wa[3] = -0.500000_f64;
            a_wa[4] = 1.000000_f64;
            a_wa[5] = -2.000000_f64;
            a_wa[6] = 0.750000_f64;
            a_wa[7] = -3.500000_f64;
            a_wa[8] = -1.500000_f64;
            a_wa[9] = 1.500000_f64;
            a_wa[10] = -0.750000_f64;
            a_wa[11] = -1.750000_f64;
            a_wa[12] = 0.500000_f64;
            a_wa[13] = 3.000000_f64;
            a_wa[14] = 2.250000_f64;
            a_wa[15] = -1.250000_f64;
            a_wa[16] = 3.500000_f64;
            a_wa[17] = -3.000000_f64;
            a_wa[18] = 2.750000_f64;
            a_wa[19] = -0.750000_f64;
            a_wa[20] = -3.750000_f64;
            a_wa[21] = -1.000000_f64;
            a_wa[22] = -3.000000_f64;
            a_wa[23] = -2.250000_f64;
            a_wa[24] = 3.250000_f64;
            a_wa[25] = -1.500000_f64;
            a_wa[26] = 3.000000_f64;
            a_wa[27] = 3.750000_f64;
            a_wa[28] = 0.750000_f64;
            a_wa[29] = -1.250000_f64;
            a_wa[30] = 2.500000_f64;
            a_wa[31] = 3.250000_f64;
            let mut a_wb: Vec<f64> = vec![0.0f64; 2048];
            a_wb[0] = -2.750000_f64;
            a_wb[1] = -1.750000_f64;
            a_wb[2] = 3.500000_f64;
            a_wb[3] = -2.000000_f64;
            a_wb[4] = -3.750000_f64;
            a_wb[5] = 3.750000_f64;
            a_wb[6] = 0.750000_f64;
            a_wb[7] = 0.750000_f64;
            a_wb[8] = 1.250000_f64;
            a_wb[9] = -3.000000_f64;
            a_wb[10] = 1.000000_f64;
            a_wb[11] = 2.500000_f64;
            a_wb[12] = -3.250000_f64;
            a_wb[13] = -0.500000_f64;
            a_wb[14] = -0.500000_f64;
            a_wb[15] = -1.750000_f64;
            a_wb[16] = 1.500000_f64;
            a_wb[17] = -1.750000_f64;
            a_wb[18] = 3.000000_f64;
            a_wb[19] = 2.000000_f64;
            a_wb[20] = -3.750000_f64;
            a_wb[21] = 1.750000_f64;
            a_wb[22] = 0.250000_f64;
            a_wb[23] = 2.500000_f64;
            a_wb[24] = 0.750000_f64;
            a_wb[25] = -2.500000_f64;
            a_wb[26] = -1.750000_f64;
            a_wb[27] = -2.250000_f64;
            a_wb[28] = -2.000000_f64;
            a_wb[29] = -2.750000_f64;
            a_wb[30] = 3.000000_f64;
            a_wb[31] = 0.250000_f64;
            sdcom2(&mut ctx, &mut a_p, &a_ac, &a_wa, &mut a_wb);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 2));
            for (idx0, &val) in a_p.iter().enumerate() {
                if val == 0.0_f64 { continue; }
                out.push_str(&format!("       P({:4})={:016X}\n", idx0 + 1, val.to_bits()));
            }
            for (idx0, &val) in a_wb.iter().enumerate() {
                if val == 0.0_f64 { continue; }
                out.push_str(&format!("      WB({:4})={:016X}\n", idx0 + 1, val.to_bits()));
            }
            for w in 1..=2048i32 {
                let v = ctx.sdcomx.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  SDCOMX({:4})={:08X}\n", w, v as u32));
                }
            }
        }
        // ---- CASE 3 ----
        {
            let mut ctx = crate::commons::Context::new();
            ctx.sdcomx = etch_f77_rt::WordBuf::new(2048);
            ctx.sdcomx.set_i32(1, 4);
            ctx.sdcomx.set_i32(2, 1);
            ctx.sdcomx.set_i32(3, 2);
            ctx.sdcomx.set_i32(4, 3);
            ctx.sdcomx.set_i32(5, 4);
            ctx.sdcomx.set_i32(6, 1);
            ctx.sdcomx.set_i32(7, 2);
            ctx.sdcomx.set_i32(8, 3);
            ctx.sdcomx.set_i32(9, 4);
            ctx.sdcomx.set_i32(10, 1);
            ctx.sdcomx.set_i32(11, 2);
            ctx.sdcomx.set_i32(12, 3);
            ctx.sdcomx.set_i32(13, 4);
            ctx.sdcomx.set_i32(14, 1);
            ctx.sdcomx.set_i32(15, 2);
            ctx.sdcomx.set_i32(16, 3);
            let mut a_p: Vec<f64> = vec![0.0f64; 2048];
            a_p[0] = 1.750000_f64;
            a_p[1] = -3.500000_f64;
            a_p[2] = -1.750000_f64;
            a_p[3] = -0.500000_f64;
            a_p[4] = 0.750000_f64;
            a_p[5] = -3.250000_f64;
            a_p[6] = 3.500000_f64;
            a_p[7] = -0.500000_f64;
            a_p[8] = 0.750000_f64;
            a_p[9] = -2.500000_f64;
            a_p[10] = -3.750000_f64;
            a_p[11] = -1.250000_f64;
            a_p[12] = -0.500000_f64;
            a_p[13] = 1.750000_f64;
            a_p[14] = -3.750000_f64;
            a_p[15] = 0.500000_f64;
            a_p[16] = 3.000000_f64;
            a_p[17] = 0.500000_f64;
            a_p[18] = 2.500000_f64;
            a_p[19] = 0.750000_f64;
            a_p[20] = 2.250000_f64;
            a_p[21] = -0.250000_f64;
            a_p[22] = 1.750000_f64;
            a_p[23] = 3.000000_f64;
            a_p[24] = 3.250000_f64;
            a_p[25] = -3.500000_f64;
            a_p[26] = 0.750000_f64;
            a_p[27] = -1.750000_f64;
            a_p[28] = 0.750000_f64;
            a_p[29] = -0.250000_f64;
            a_p[30] = 0.750000_f64;
            a_p[31] = -1.500000_f64;
            let mut a_ac: Vec<i32> = vec![0i32; 2048];
            a_ac[0] = 3i32;
            a_ac[1] = 4i32;
            a_ac[2] = 1i32;
            a_ac[3] = 2i32;
            a_ac[4] = 3i32;
            a_ac[5] = 4i32;
            a_ac[6] = 1i32;
            a_ac[7] = 2i32;
            a_ac[8] = 3i32;
            a_ac[9] = 4i32;
            a_ac[10] = 1i32;
            a_ac[11] = 2i32;
            a_ac[12] = 3i32;
            a_ac[13] = 4i32;
            a_ac[14] = 1i32;
            a_ac[15] = 2i32;
            a_ac[16] = 3i32;
            a_ac[17] = 4i32;
            a_ac[18] = 1i32;
            a_ac[19] = 2i32;
            a_ac[20] = 3i32;
            a_ac[21] = 4i32;
            a_ac[22] = 1i32;
            a_ac[23] = 2i32;
            a_ac[24] = 3i32;
            a_ac[25] = 4i32;
            a_ac[26] = 1i32;
            a_ac[27] = 2i32;
            a_ac[28] = 3i32;
            a_ac[29] = 4i32;
            a_ac[30] = 1i32;
            a_ac[31] = 2i32;
            let mut a_wa: Vec<f64> = vec![0.0f64; 2048];
            a_wa[0] = -3.000000_f64;
            a_wa[1] = -3.250000_f64;
            a_wa[2] = 0.750000_f64;
            a_wa[3] = -3.750000_f64;
            a_wa[4] = 1.750000_f64;
            a_wa[5] = 3.750000_f64;
            a_wa[6] = 3.000000_f64;
            a_wa[7] = -0.750000_f64;
            a_wa[8] = -2.250000_f64;
            a_wa[9] = -3.750000_f64;
            a_wa[10] = -2.500000_f64;
            a_wa[11] = -3.500000_f64;
            a_wa[12] = -3.500000_f64;
            a_wa[13] = -2.500000_f64;
            a_wa[14] = 0.250000_f64;
            a_wa[15] = -3.000000_f64;
            a_wa[16] = -3.750000_f64;
            a_wa[17] = 3.250000_f64;
            a_wa[18] = -2.000000_f64;
            a_wa[19] = 2.000000_f64;
            a_wa[20] = 0.250000_f64;
            a_wa[21] = -1.500000_f64;
            a_wa[22] = 0.750000_f64;
            a_wa[23] = -0.750000_f64;
            a_wa[24] = 3.500000_f64;
            a_wa[25] = -1.000000_f64;
            a_wa[26] = -3.500000_f64;
            a_wa[27] = -0.750000_f64;
            a_wa[28] = 2.000000_f64;
            a_wa[29] = 0.500000_f64;
            a_wa[30] = 0.500000_f64;
            a_wa[31] = -3.750000_f64;
            let mut a_wb: Vec<f64> = vec![0.0f64; 2048];
            a_wb[0] = 1.500000_f64;
            a_wb[1] = 0.250000_f64;
            a_wb[2] = -2.250000_f64;
            a_wb[3] = 3.500000_f64;
            a_wb[4] = 1.250000_f64;
            a_wb[5] = 2.500000_f64;
            a_wb[6] = -1.750000_f64;
            a_wb[7] = 2.500000_f64;
            a_wb[8] = 2.000000_f64;
            a_wb[9] = 1.250000_f64;
            a_wb[10] = -3.000000_f64;
            a_wb[11] = 3.000000_f64;
            a_wb[12] = -1.000000_f64;
            a_wb[13] = 2.250000_f64;
            a_wb[14] = 1.000000_f64;
            a_wb[15] = -2.000000_f64;
            a_wb[16] = 1.250000_f64;
            a_wb[17] = -0.500000_f64;
            a_wb[18] = 3.750000_f64;
            a_wb[19] = 1.500000_f64;
            a_wb[20] = 2.250000_f64;
            a_wb[21] = 0.750000_f64;
            a_wb[22] = 1.000000_f64;
            a_wb[23] = -0.500000_f64;
            a_wb[24] = 1.000000_f64;
            a_wb[25] = 1.500000_f64;
            a_wb[26] = 2.250000_f64;
            a_wb[27] = -1.500000_f64;
            a_wb[28] = 0.750000_f64;
            a_wb[29] = 0.500000_f64;
            a_wb[30] = 0.500000_f64;
            a_wb[31] = 3.500000_f64;
            sdcom2(&mut ctx, &mut a_p, &a_ac, &a_wa, &mut a_wb);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 3));
            for (idx0, &val) in a_p.iter().enumerate() {
                if val == 0.0_f64 { continue; }
                out.push_str(&format!("       P({:4})={:016X}\n", idx0 + 1, val.to_bits()));
            }
            for (idx0, &val) in a_wb.iter().enumerate() {
                if val == 0.0_f64 { continue; }
                out.push_str(&format!("      WB({:4})={:016X}\n", idx0 + 1, val.to_bits()));
            }
            for w in 1..=2048i32 {
                let v = ctx.sdcomx.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  SDCOMX({:4})={:08X}\n", w, v as u32));
                }
            }
        }
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/sdcom2.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
