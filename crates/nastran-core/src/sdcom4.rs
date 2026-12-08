//! Port of `vendor/nastran95/mis/sdcom4.f` (`SUBROUTINE SDCOM4`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

#[allow(unused_mut, unused_variables, unused_assignments, unused_parens, clippy::all)]
/// Port of Fortran `SUBROUTINE SDCOM4`.
pub fn sdcom4(ctx: &mut crate::commons::Context, p: &mut [f64], ac: &[i32], wa: &[f64], wb: &mut [f64]) {
    let mut i: i32 = 0i32;
    let mut j: i32 = 0i32;
    let mut k: i32 = 0i32;
    let mut k1: i32 = 0i32;
    let mut l: i32 = 0i32;
    let mut p1: f64 = 0.0f64;
    let mut p2: f64 = 0.0f64;
    let mut pii: f64 = 0.0f64;
    let mut pir: f64 = 0.0f64;
    let mut __do_end_5: i32 = 0;
    let mut __do_step_5: i32 = 1;
    let mut __do_end_11: i32 = 0;
    let mut __do_step_11: i32 = 1;
    let mut __label: i32 = 0;
    'dispatch: loop {
        match __label {
            0 => {
                j = 1;
                l = 1;
                // FOR THE OUTER LOOP I RUNS FROM START TO LASTI.
                // BEGIN BY FORMING -P(I)/P(1). THEN DECIDE WHICH INNER LOOP TO EXECUTE
                p2 = (p[etch_f77_rt::f_idx(1)]).powi(2) + (p[etch_f77_rt::f_idx(2)]).powi(2);
                p1 = p[etch_f77_rt::f_idx(1)] / p2;
                p2 = p[etch_f77_rt::f_idx(2)] / p2;
                i = ctx.sdcomx.get_i32(4);
                __do_end_5 = ctx.sdcomx.get_i32(7);
                __do_step_5 = 1;
                if (__do_step_5 > 0 && i <= __do_end_5) || (__do_step_5 < 0 && i >= __do_end_5) {
                    __label = 1000005;
                } else {
                    __label = 2000005;
                }
            }
            1000005 => {
                pir = -p[etch_f77_rt::f_idx(2*i-1)] * p1 - p[etch_f77_rt::f_idx(2*i)] * p2;
                pii = p[etch_f77_rt::f_idx(2*i-1)] * p2 - p[etch_f77_rt::f_idx(2*i)] * p1;
                if i <= ctx.sdcomx.get_i32(6) {
                    __label = 30;
                    continue 'dispatch;
                }
                if ac[etch_f77_rt::f_idx(i)] < 0 {
                    __label = 20;
                    continue 'dispatch;
                }
                k1 = i;
                __label = 10;
            }
            10 => {
                k = k1;
                __do_end_11 = ctx.sdcomx.get_i32(2);
                __do_step_11 = 1;
                if (__do_step_11 > 0 && k <= __do_end_11) || (__do_step_11 < 0 && k >= __do_end_11) {
                    __label = 1000011;
                } else {
                    __label = 2000011;
                }
            }
            1000011 => {
                if ac[etch_f77_rt::f_idx(k)] > 0 {
                    __label = 12;
                    continue 'dispatch;
                }
                wb[etch_f77_rt::f_idx(j)] = pir*p[etch_f77_rt::f_idx(2*k-1)] - pii*p[etch_f77_rt::f_idx(2*k)];
                wb[etch_f77_rt::f_idx(j+1)] = pir*p[etch_f77_rt::f_idx(2*k)] + pii*p[etch_f77_rt::f_idx(2*k-1)];
                __label = 14;
                continue 'dispatch;
            }
            12 => {
                wb[etch_f77_rt::f_idx(j)] = pir*p[etch_f77_rt::f_idx(2*k-1)] - pii*p[etch_f77_rt::f_idx(2*k)] + wa[etch_f77_rt::f_idx(l)];
                wb[etch_f77_rt::f_idx(j+1)] = pir*p[etch_f77_rt::f_idx(2*k)] + pii*p[etch_f77_rt::f_idx(2*k-1)] + wa[etch_f77_rt::f_idx(l+1)];
                l = l + 2;
                __label = 14;
            }
            14 => {
                j = j + 2;
                k = k + __do_step_11;
                if (__do_step_11 > 0 && k <= __do_end_11) || (__do_step_11 < 0 && k >= __do_end_11) {
                    __label = 1000011;
                    continue 'dispatch;
                }
                __label = 2000011;
            }
            2000011 => {
                __label = 40;
                continue 'dispatch;
            }
            20 => {
                k = i;
                let __do_end_46 = ctx.sdcomx.get_i32(2);
                let __do_step_46 = 1;
                while (__do_step_46 > 0 && k <= __do_end_46) || (__do_step_46 < 0 && k >= __do_end_46) {
                    wb[etch_f77_rt::f_idx(j)] = pir*p[etch_f77_rt::f_idx(2*k-1)] - pii*p[etch_f77_rt::f_idx(2*k)];
                    wb[etch_f77_rt::f_idx(j+1)] = pir*p[etch_f77_rt::f_idx(2*k)] + pii*p[etch_f77_rt::f_idx(2*k-1)];
                    j = j + 2;
                    k = k + __do_step_46;
                }
                __label = 40;
                continue 'dispatch;
            }
            30 => {
                k = i;
                let __do_end_56 = ctx.sdcomx.get_i32(6);
                let __do_step_56 = 1;
                while (__do_step_56 > 0 && k <= __do_end_56) || (__do_step_56 < 0 && k >= __do_end_56) {
                    wb[etch_f77_rt::f_idx(j)] = pir*p[etch_f77_rt::f_idx(2*k-1)] - pii*p[etch_f77_rt::f_idx(2*k)] + wa[etch_f77_rt::f_idx(l)];
                    wb[etch_f77_rt::f_idx(j+1)] = pir*p[etch_f77_rt::f_idx(2*k)] + pii*p[etch_f77_rt::f_idx(2*k-1)] + wa[etch_f77_rt::f_idx(l+1)];
                    l = l + 2;
                    j = j + 2;
                    k = k + __do_step_56;
                }
                if ctx.sdcomx.get_i32(6) == ctx.sdcomx.get_i32(2) {
                    __label = 40;
                    continue 'dispatch;
                }
                k1 = ctx.sdcomx.get_i32(6) + 1;
                __label = 10;
                continue 'dispatch;
            }
            40 => {
                // END OUTER LOOP BY STORING -P(I)/P(1) AT P(1).
                p[etch_f77_rt::f_idx(2*i-1)] = pir;
                p[etch_f77_rt::f_idx(2*i)] = pii;
                i = i + __do_step_5;
                if (__do_step_5 > 0 && i <= __do_end_5) || (__do_step_5 < 0 && i >= __do_end_5) {
                    __label = 1000005;
                    continue 'dispatch;
                }
                __label = 2000005;
            }
            2000005 => {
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
    fn sdcom4_matches_gfortran_oracle_bit_exact() {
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
            a_p[1] = 2.750000_f64;
            a_p[2] = 3.750000_f64;
            a_p[3] = -1.750000_f64;
            a_p[4] = 1.750000_f64;
            a_p[5] = -0.750000_f64;
            a_p[6] = -1.250000_f64;
            a_p[7] = 2.750000_f64;
            a_p[8] = 0.750000_f64;
            a_p[9] = 3.750000_f64;
            a_p[10] = 1.500000_f64;
            a_p[11] = 2.500000_f64;
            a_p[12] = 1.500000_f64;
            a_p[13] = 3.500000_f64;
            a_p[14] = -3.750000_f64;
            a_p[15] = 0.250000_f64;
            a_p[16] = 0.750000_f64;
            a_p[17] = -3.500000_f64;
            a_p[18] = -3.250000_f64;
            a_p[19] = 3.750000_f64;
            a_p[20] = 0.750000_f64;
            a_p[21] = 2.250000_f64;
            a_p[22] = 3.000000_f64;
            a_p[23] = -2.000000_f64;
            a_p[24] = 2.250000_f64;
            a_p[25] = 1.250000_f64;
            a_p[26] = 0.750000_f64;
            a_p[27] = -3.000000_f64;
            a_p[28] = 1.000000_f64;
            a_p[29] = 2.250000_f64;
            a_p[30] = 3.500000_f64;
            a_p[31] = 3.500000_f64;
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
            a_wa[0] = -1.000000_f64;
            a_wa[1] = -1.250000_f64;
            a_wa[2] = 2.250000_f64;
            a_wa[3] = -1.500000_f64;
            a_wa[4] = -0.750000_f64;
            a_wa[5] = -1.000000_f64;
            a_wa[6] = 0.750000_f64;
            a_wa[7] = -1.000000_f64;
            a_wa[8] = -0.500000_f64;
            a_wa[9] = 1.250000_f64;
            a_wa[10] = 3.750000_f64;
            a_wa[11] = 1.000000_f64;
            a_wa[12] = 2.000000_f64;
            a_wa[13] = -3.500000_f64;
            a_wa[14] = -3.000000_f64;
            a_wa[15] = 0.500000_f64;
            a_wa[16] = 2.000000_f64;
            a_wa[17] = 3.750000_f64;
            a_wa[18] = -0.500000_f64;
            a_wa[19] = 0.750000_f64;
            a_wa[20] = -3.500000_f64;
            a_wa[21] = -2.750000_f64;
            a_wa[22] = -1.250000_f64;
            a_wa[23] = -0.250000_f64;
            a_wa[24] = -2.500000_f64;
            a_wa[25] = 0.750000_f64;
            a_wa[26] = 0.500000_f64;
            a_wa[27] = -1.500000_f64;
            a_wa[28] = 2.250000_f64;
            a_wa[29] = 0.750000_f64;
            a_wa[30] = -3.000000_f64;
            a_wa[31] = -3.750000_f64;
            let mut a_wb: Vec<f64> = vec![0.0f64; 2048];
            a_wb[0] = -0.500000_f64;
            a_wb[1] = 3.000000_f64;
            a_wb[2] = -1.750000_f64;
            a_wb[3] = 1.750000_f64;
            a_wb[4] = 1.750000_f64;
            a_wb[5] = 1.750000_f64;
            a_wb[6] = -1.250000_f64;
            a_wb[7] = -2.500000_f64;
            a_wb[8] = 1.500000_f64;
            a_wb[9] = 0.250000_f64;
            a_wb[10] = 0.250000_f64;
            a_wb[11] = -3.750000_f64;
            a_wb[12] = 0.250000_f64;
            a_wb[13] = -0.500000_f64;
            a_wb[14] = 2.500000_f64;
            a_wb[15] = 3.250000_f64;
            a_wb[16] = -3.000000_f64;
            a_wb[17] = 0.750000_f64;
            a_wb[18] = 0.500000_f64;
            a_wb[19] = -2.250000_f64;
            a_wb[20] = -3.250000_f64;
            a_wb[21] = 3.500000_f64;
            a_wb[22] = -1.750000_f64;
            a_wb[23] = -1.500000_f64;
            a_wb[24] = -0.500000_f64;
            a_wb[25] = 0.250000_f64;
            a_wb[26] = -3.750000_f64;
            a_wb[27] = 1.000000_f64;
            a_wb[28] = 0.500000_f64;
            a_wb[29] = 3.500000_f64;
            a_wb[30] = -0.750000_f64;
            a_wb[31] = 3.000000_f64;
            sdcom4(&mut ctx, &mut a_p, &a_ac, &a_wa, &mut a_wb);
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
            a_p[0] = -0.750000_f64;
            a_p[1] = 3.750000_f64;
            a_p[2] = 3.500000_f64;
            a_p[3] = -0.500000_f64;
            a_p[4] = -3.500000_f64;
            a_p[5] = 1.750000_f64;
            a_p[6] = 2.250000_f64;
            a_p[7] = -3.750000_f64;
            a_p[8] = -2.500000_f64;
            a_p[9] = -0.250000_f64;
            a_p[10] = 0.750000_f64;
            a_p[11] = 2.000000_f64;
            a_p[12] = -2.250000_f64;
            a_p[13] = -1.000000_f64;
            a_p[14] = 0.500000_f64;
            a_p[15] = -1.500000_f64;
            a_p[16] = -1.000000_f64;
            a_p[17] = -2.000000_f64;
            a_p[18] = -0.500000_f64;
            a_p[19] = 0.750000_f64;
            a_p[20] = -0.500000_f64;
            a_p[21] = 0.500000_f64;
            a_p[22] = -3.750000_f64;
            a_p[23] = -0.250000_f64;
            a_p[24] = 0.250000_f64;
            a_p[25] = 2.250000_f64;
            a_p[26] = -0.500000_f64;
            a_p[27] = -2.000000_f64;
            a_p[28] = -1.750000_f64;
            a_p[29] = 3.500000_f64;
            a_p[30] = -0.500000_f64;
            a_p[31] = 2.500000_f64;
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
            a_wa[0] = 2.250000_f64;
            a_wa[1] = 1.500000_f64;
            a_wa[2] = -2.500000_f64;
            a_wa[3] = 0.500000_f64;
            a_wa[4] = 0.500000_f64;
            a_wa[5] = 2.500000_f64;
            a_wa[6] = -3.750000_f64;
            a_wa[7] = 3.750000_f64;
            a_wa[8] = 1.500000_f64;
            a_wa[9] = 2.500000_f64;
            a_wa[10] = 3.000000_f64;
            a_wa[11] = 3.000000_f64;
            a_wa[12] = -0.750000_f64;
            a_wa[13] = 1.250000_f64;
            a_wa[14] = 1.500000_f64;
            a_wa[15] = -1.000000_f64;
            a_wa[16] = 2.250000_f64;
            a_wa[17] = 0.750000_f64;
            a_wa[18] = 2.500000_f64;
            a_wa[19] = 2.000000_f64;
            a_wa[20] = 3.500000_f64;
            a_wa[21] = 2.000000_f64;
            a_wa[22] = -0.750000_f64;
            a_wa[23] = -2.750000_f64;
            a_wa[24] = 3.250000_f64;
            a_wa[25] = 3.250000_f64;
            a_wa[26] = -2.750000_f64;
            a_wa[27] = 0.750000_f64;
            a_wa[28] = 1.750000_f64;
            a_wa[29] = 0.750000_f64;
            a_wa[30] = 3.750000_f64;
            a_wa[31] = 0.250000_f64;
            let mut a_wb: Vec<f64> = vec![0.0f64; 2048];
            a_wb[0] = 2.250000_f64;
            a_wb[1] = -0.750000_f64;
            a_wb[2] = -3.000000_f64;
            a_wb[3] = -1.500000_f64;
            a_wb[4] = -0.500000_f64;
            a_wb[5] = -1.000000_f64;
            a_wb[6] = 1.000000_f64;
            a_wb[7] = -1.750000_f64;
            a_wb[8] = 0.750000_f64;
            a_wb[9] = 1.750000_f64;
            a_wb[10] = 0.500000_f64;
            a_wb[11] = 1.000000_f64;
            a_wb[12] = -1.250000_f64;
            a_wb[13] = 2.750000_f64;
            a_wb[14] = -3.750000_f64;
            a_wb[15] = 3.750000_f64;
            a_wb[16] = 1.500000_f64;
            a_wb[17] = 1.500000_f64;
            a_wb[18] = 3.250000_f64;
            a_wb[19] = 2.000000_f64;
            a_wb[20] = 1.500000_f64;
            a_wb[21] = -3.500000_f64;
            a_wb[22] = 1.000000_f64;
            a_wb[23] = 2.000000_f64;
            a_wb[24] = -2.000000_f64;
            a_wb[25] = 0.250000_f64;
            a_wb[26] = 2.250000_f64;
            a_wb[27] = 3.500000_f64;
            a_wb[28] = -1.750000_f64;
            a_wb[29] = -2.750000_f64;
            a_wb[30] = -1.250000_f64;
            a_wb[31] = 2.750000_f64;
            sdcom4(&mut ctx, &mut a_p, &a_ac, &a_wa, &mut a_wb);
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
            a_p[0] = 0.750000_f64;
            a_p[1] = 1.000000_f64;
            a_p[2] = -2.500000_f64;
            a_p[3] = -3.500000_f64;
            a_p[4] = -0.750000_f64;
            a_p[5] = 2.250000_f64;
            a_p[6] = -0.750000_f64;
            a_p[7] = 2.250000_f64;
            a_p[8] = 2.750000_f64;
            a_p[9] = -3.750000_f64;
            a_p[10] = 0.500000_f64;
            a_p[11] = 0.250000_f64;
            a_p[12] = 1.500000_f64;
            a_p[13] = 0.750000_f64;
            a_p[14] = -2.250000_f64;
            a_p[15] = -3.250000_f64;
            a_p[16] = 0.250000_f64;
            a_p[17] = 3.750000_f64;
            a_p[18] = -2.500000_f64;
            a_p[19] = -1.250000_f64;
            a_p[20] = 0.250000_f64;
            a_p[21] = 2.500000_f64;
            a_p[22] = 0.750000_f64;
            a_p[23] = 2.250000_f64;
            a_p[24] = -3.250000_f64;
            a_p[25] = -0.750000_f64;
            a_p[26] = -0.500000_f64;
            a_p[27] = 0.750000_f64;
            a_p[28] = -2.250000_f64;
            a_p[29] = -2.500000_f64;
            a_p[30] = 3.000000_f64;
            a_p[31] = -0.500000_f64;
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
            a_wa[0] = -3.500000_f64;
            a_wa[1] = 3.250000_f64;
            a_wa[2] = -1.500000_f64;
            a_wa[3] = -1.750000_f64;
            a_wa[4] = 3.250000_f64;
            a_wa[5] = 2.250000_f64;
            a_wa[6] = -1.500000_f64;
            a_wa[7] = -2.500000_f64;
            a_wa[8] = -0.750000_f64;
            a_wa[9] = -3.000000_f64;
            a_wa[10] = 2.250000_f64;
            a_wa[11] = -2.500000_f64;
            a_wa[12] = -0.750000_f64;
            a_wa[13] = -1.500000_f64;
            a_wa[14] = 2.000000_f64;
            a_wa[15] = -3.000000_f64;
            a_wa[16] = 0.750000_f64;
            a_wa[17] = 1.500000_f64;
            a_wa[18] = 1.500000_f64;
            a_wa[19] = -3.000000_f64;
            a_wa[20] = -0.250000_f64;
            a_wa[21] = 3.000000_f64;
            a_wa[22] = -3.500000_f64;
            a_wa[23] = -1.250000_f64;
            a_wa[24] = 2.250000_f64;
            a_wa[25] = -2.250000_f64;
            a_wa[26] = 3.000000_f64;
            a_wa[27] = 0.750000_f64;
            a_wa[28] = 0.750000_f64;
            a_wa[29] = 0.750000_f64;
            a_wa[30] = 3.500000_f64;
            a_wa[31] = -2.500000_f64;
            let mut a_wb: Vec<f64> = vec![0.0f64; 2048];
            a_wb[0] = -2.250000_f64;
            a_wb[1] = 2.000000_f64;
            a_wb[2] = -2.250000_f64;
            a_wb[3] = 1.000000_f64;
            a_wb[4] = -3.250000_f64;
            a_wb[5] = 2.000000_f64;
            a_wb[6] = -0.750000_f64;
            a_wb[7] = -2.750000_f64;
            a_wb[8] = 2.500000_f64;
            a_wb[9] = 1.750000_f64;
            a_wb[10] = 0.750000_f64;
            a_wb[11] = 1.250000_f64;
            a_wb[12] = -3.500000_f64;
            a_wb[13] = 2.750000_f64;
            a_wb[14] = -3.250000_f64;
            a_wb[15] = 0.500000_f64;
            a_wb[16] = 0.500000_f64;
            a_wb[17] = -3.000000_f64;
            a_wb[18] = 0.250000_f64;
            a_wb[19] = -0.250000_f64;
            a_wb[20] = -2.000000_f64;
            a_wb[21] = -1.000000_f64;
            a_wb[22] = -3.500000_f64;
            a_wb[23] = 1.250000_f64;
            a_wb[24] = 3.250000_f64;
            a_wb[25] = -3.250000_f64;
            a_wb[26] = 1.500000_f64;
            a_wb[27] = 2.750000_f64;
            a_wb[28] = 2.000000_f64;
            a_wb[29] = -3.750000_f64;
            a_wb[30] = -2.250000_f64;
            a_wb[31] = 0.500000_f64;
            sdcom4(&mut ctx, &mut a_p, &a_ac, &a_wa, &mut a_wb);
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
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/sdcom4.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
