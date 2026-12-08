//! Port of `vendor/nastran95/mis/stack.f` (`SUBROUTINE STACK`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

#[allow(unused_mut, unused_variables, unused_assignments, unused_parens, clippy::all)]
/// Port of Fortran `SUBROUTINE STACK`.
pub fn stack(ctx: &mut crate::commons::Context, ideg: &[i32], new: &mut [i32], ild: &mut [i32], iw: &mut [i32]) {
    let mut i: i32 = 0i32;
    let mut j: i32 = 0i32;
    let mut j1: i32 = 0i32;
    let mut k: i32 = 0i32;
    let mut kflag: i32 = 0i32;
    let mut kt1: i32 = 0i32;
    let mut l: i32 = 0i32;
    let mut nn1: i32 = 0i32;
    let mut __do_end_2: i32 = 0;
    let mut __do_step_2: i32 = 1;
    let mut __do_end_10: i32 = 0;
    let mut __do_step_10: i32 = 1;
    let mut __do_end_13: i32 = 0;
    let mut __do_step_13: i32 = 1;
    let mut __do_end_24: i32 = 0;
    let mut __do_step_24: i32 = 1;
    let mut __label: i32 = 0;
    'dispatch: loop {
        match __label {
            0 => {
                ctx.bandd.set_i32(6, 0);
                nn1 = ctx.bands.get_i32(1) - 1;
                i = 1;
                __do_end_2 = ctx.bands.get_i32(1);
                __do_step_2 = 1;
                if (__do_step_2 > 0 && i <= __do_end_2) || (__do_step_2 < 0 && i >= __do_end_2) {
                    __label = 1000002;
                } else {
                    __label = 2000002;
                }
            }
            1000002 => {
                if ideg[etch_f77_rt::f_idx(i)] > 0 {
                    __label = 10;
                    continue 'dispatch;
                }
                { let __val = ctx.bandd.get_i32(6) + 1; ctx.bandd.set_i32(6, __val); }
                iw[etch_f77_rt::f_idx(ctx.bandd.get_i32(6))] = ild[etch_f77_rt::f_idx(i)];
                __label = 10;
            }
            10 => {
                i = i + __do_step_2;
                if (__do_step_2 > 0 && i <= __do_end_2) || (__do_step_2 < 0 && i >= __do_end_2) {
                    __label = 1000002;
                    continue 'dispatch;
                }
                __label = 2000002;
            }
            2000002 => {
                if ctx.bandd.get_i32(6) <= 0 {
                    __label = 80;
                    continue 'dispatch;
                }
                // SORT LIST OF RENUMBERED NUMBERS TO BE STACKED.
                if ctx.bandd.get_i32(6) <= 1 {
                    __label = 40;
                    continue 'dispatch;
                }
                kt1 = ctx.bandd.get_i32(6)-1;
                i = 1;
                __do_end_10 = kt1;
                __do_step_10 = 1;
                if (__do_step_10 > 0 && i <= __do_end_10) || (__do_step_10 < 0 && i >= __do_end_10) {
                    __label = 1000010;
                } else {
                    __label = 2000010;
                }
            }
            1000010 => {
                k = ctx.bandd.get_i32(6) - i;
                kflag = 0;
                j = 1;
                __do_end_13 = k;
                __do_step_13 = 1;
                if (__do_step_13 > 0 && j <= __do_end_13) || (__do_step_13 < 0 && j >= __do_end_13) {
                    __label = 1000013;
                } else {
                    __label = 2000013;
                }
            }
            1000013 => {
                j1 = j + 1;
                if iw[etch_f77_rt::f_idx(j)] <= iw[etch_f77_rt::f_idx(j1)] {
                    __label = 20;
                    continue 'dispatch;
                }
                kflag = 1;
                l = iw[etch_f77_rt::f_idx(j)];
                iw[etch_f77_rt::f_idx(j)] = iw[etch_f77_rt::f_idx(j1)];
                iw[etch_f77_rt::f_idx(j1)] = l;
                __label = 20;
            }
            20 => {
                j = j + __do_step_13;
                if (__do_step_13 > 0 && j <= __do_end_13) || (__do_step_13 < 0 && j >= __do_end_13) {
                    __label = 1000013;
                    continue 'dispatch;
                }
                __label = 2000013;
            }
            2000013 => {
                if kflag == 0 {
                    __label = 40;
                    continue 'dispatch;
                }
                i = i + __do_step_10;
                if (__do_step_10 > 0 && i <= __do_end_10) || (__do_step_10 < 0 && i >= __do_end_10) {
                    __label = 1000010;
                    continue 'dispatch;
                }
                __label = 2000010;
            }
            2000010 => {
                __label = 40;
            }
            40 => {
                l = 1;
                __do_end_24 = ctx.bandd.get_i32(6);
                __do_step_24 = 1;
                if (__do_step_24 > 0 && l <= __do_end_24) || (__do_step_24 < 0 && l >= __do_end_24) {
                    __label = 1000024;
                } else {
                    __label = 2000024;
                }
            }
            1000024 => {
                i = iw[etch_f77_rt::f_idx(l)] - l + 1;
                k = new[etch_f77_rt::f_idx(i)];
                if i >= ctx.bands.get_i32(1) {
                    __label = 60;
                    continue 'dispatch;
                }
                j = i;
                let __do_end_49 = nn1;
                let __do_step_49 = 1;
                while (__do_step_49 > 0 && j <= __do_end_49) || (__do_step_49 < 0 && j >= __do_end_49) {
                    new[etch_f77_rt::f_idx(j)] = new[etch_f77_rt::f_idx(j+1)];
                    j = j + __do_step_49;
                }
                __label = 60;
            }
            60 => {
                new[etch_f77_rt::f_idx(ctx.bands.get_i32(1))] = k;
                l = l + __do_step_24;
                if (__do_step_24 > 0 && l <= __do_end_24) || (__do_step_24 < 0 && l >= __do_end_24) {
                    __label = 1000024;
                    continue 'dispatch;
                }
                __label = 2000024;
            }
            2000024 => {
                __label = 80;
            }
            80 => {
                i = 1;
                let __do_end_56 = ctx.bands.get_i32(1);
                let __do_step_56 = 1;
                while (__do_step_56 > 0 && i <= __do_end_56) || (__do_step_56 < 0 && i >= __do_end_56) {
                    k = new[etch_f77_rt::f_idx(i)];
                    ild[etch_f77_rt::f_idx(k)] = i;
                    i = i + __do_step_56;
                }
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
    fn stack_matches_gfortran_oracle_bit_exact() {
        let mut out = String::new();
        // ---- CASE 1 ----
        {
            let mut ctx = crate::commons::Context::new();
            ctx.bandd = etch_f77_rt::WordBuf::new(2048);
            ctx.bandd.set_i32(1, 2);
            ctx.bandd.set_i32(2, 3);
            ctx.bandd.set_i32(3, 4);
            ctx.bandd.set_i32(4, 1);
            ctx.bandd.set_i32(5, 2);
            ctx.bandd.set_i32(6, 3);
            ctx.bandd.set_i32(7, 4);
            ctx.bandd.set_i32(8, 1);
            ctx.bandd.set_i32(9, 2);
            ctx.bandd.set_i32(10, 3);
            ctx.bandd.set_i32(11, 4);
            ctx.bandd.set_i32(12, 1);
            ctx.bandd.set_i32(13, 2);
            ctx.bandd.set_i32(14, 3);
            ctx.bandd.set_i32(15, 4);
            ctx.bandd.set_i32(16, 1);
            ctx.bands = etch_f77_rt::WordBuf::new(2048);
            ctx.bands.set_i32(1, 2);
            ctx.bands.set_i32(2, 3);
            ctx.bands.set_i32(3, 4);
            ctx.bands.set_i32(4, 1);
            ctx.bands.set_i32(5, 2);
            ctx.bands.set_i32(6, 3);
            ctx.bands.set_i32(7, 4);
            ctx.bands.set_i32(8, 1);
            ctx.bands.set_i32(9, 2);
            ctx.bands.set_i32(10, 3);
            ctx.bands.set_i32(11, 4);
            ctx.bands.set_i32(12, 1);
            ctx.bands.set_i32(13, 2);
            ctx.bands.set_i32(14, 3);
            ctx.bands.set_i32(15, 4);
            ctx.bands.set_i32(16, 1);
            let mut a_ideg: Vec<i32> = vec![0i32; 2048];
            a_ideg[0] = 1i32;
            a_ideg[1] = 2i32;
            a_ideg[2] = 3i32;
            a_ideg[3] = 4i32;
            a_ideg[4] = 1i32;
            a_ideg[5] = 2i32;
            a_ideg[6] = 3i32;
            a_ideg[7] = 4i32;
            a_ideg[8] = 1i32;
            a_ideg[9] = 2i32;
            a_ideg[10] = 3i32;
            a_ideg[11] = 4i32;
            a_ideg[12] = 1i32;
            a_ideg[13] = 2i32;
            a_ideg[14] = 3i32;
            a_ideg[15] = 4i32;
            a_ideg[16] = 1i32;
            a_ideg[17] = 2i32;
            a_ideg[18] = 3i32;
            a_ideg[19] = 4i32;
            a_ideg[20] = 1i32;
            a_ideg[21] = 2i32;
            a_ideg[22] = 3i32;
            a_ideg[23] = 4i32;
            a_ideg[24] = 1i32;
            a_ideg[25] = 2i32;
            a_ideg[26] = 3i32;
            a_ideg[27] = 4i32;
            a_ideg[28] = 1i32;
            a_ideg[29] = 2i32;
            a_ideg[30] = 3i32;
            a_ideg[31] = 4i32;
            let mut a_new: Vec<i32> = vec![0i32; 2048];
            a_new[0] = 1i32;
            a_new[1] = 2i32;
            a_new[2] = 3i32;
            a_new[3] = 4i32;
            a_new[4] = 1i32;
            a_new[5] = 2i32;
            a_new[6] = 3i32;
            a_new[7] = 4i32;
            a_new[8] = 1i32;
            a_new[9] = 2i32;
            a_new[10] = 3i32;
            a_new[11] = 4i32;
            a_new[12] = 1i32;
            a_new[13] = 2i32;
            a_new[14] = 3i32;
            a_new[15] = 4i32;
            a_new[16] = 1i32;
            a_new[17] = 2i32;
            a_new[18] = 3i32;
            a_new[19] = 4i32;
            a_new[20] = 1i32;
            a_new[21] = 2i32;
            a_new[22] = 3i32;
            a_new[23] = 4i32;
            a_new[24] = 1i32;
            a_new[25] = 2i32;
            a_new[26] = 3i32;
            a_new[27] = 4i32;
            a_new[28] = 1i32;
            a_new[29] = 2i32;
            a_new[30] = 3i32;
            a_new[31] = 4i32;
            let mut a_ild: Vec<i32> = vec![0i32; 2048];
            a_ild[0] = 1i32;
            a_ild[1] = 2i32;
            a_ild[2] = 3i32;
            a_ild[3] = 4i32;
            a_ild[4] = 1i32;
            a_ild[5] = 2i32;
            a_ild[6] = 3i32;
            a_ild[7] = 4i32;
            a_ild[8] = 1i32;
            a_ild[9] = 2i32;
            a_ild[10] = 3i32;
            a_ild[11] = 4i32;
            a_ild[12] = 1i32;
            a_ild[13] = 2i32;
            a_ild[14] = 3i32;
            a_ild[15] = 4i32;
            a_ild[16] = 1i32;
            a_ild[17] = 2i32;
            a_ild[18] = 3i32;
            a_ild[19] = 4i32;
            a_ild[20] = 1i32;
            a_ild[21] = 2i32;
            a_ild[22] = 3i32;
            a_ild[23] = 4i32;
            a_ild[24] = 1i32;
            a_ild[25] = 2i32;
            a_ild[26] = 3i32;
            a_ild[27] = 4i32;
            a_ild[28] = 1i32;
            a_ild[29] = 2i32;
            a_ild[30] = 3i32;
            a_ild[31] = 4i32;
            let mut a_iw: Vec<i32> = vec![0i32; 2048];
            a_iw[0] = 1i32;
            a_iw[1] = 2i32;
            a_iw[2] = 3i32;
            a_iw[3] = 4i32;
            a_iw[4] = 1i32;
            a_iw[5] = 2i32;
            a_iw[6] = 3i32;
            a_iw[7] = 4i32;
            a_iw[8] = 1i32;
            a_iw[9] = 2i32;
            a_iw[10] = 3i32;
            a_iw[11] = 4i32;
            a_iw[12] = 1i32;
            a_iw[13] = 2i32;
            a_iw[14] = 3i32;
            a_iw[15] = 4i32;
            a_iw[16] = 1i32;
            a_iw[17] = 2i32;
            a_iw[18] = 3i32;
            a_iw[19] = 4i32;
            a_iw[20] = 1i32;
            a_iw[21] = 2i32;
            a_iw[22] = 3i32;
            a_iw[23] = 4i32;
            a_iw[24] = 1i32;
            a_iw[25] = 2i32;
            a_iw[26] = 3i32;
            a_iw[27] = 4i32;
            a_iw[28] = 1i32;
            a_iw[29] = 2i32;
            a_iw[30] = 3i32;
            a_iw[31] = 4i32;
            stack(&mut ctx, &a_ideg, &mut a_new, &mut a_ild, &mut a_iw);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 1));
            for (idx0, &val) in a_new.iter().enumerate() {
                if val == 0i32 { continue; }
                out.push_str(&format!("     NEW({:4})={:08X}\n", idx0 + 1, val as u32));
            }
            for (idx0, &val) in a_ild.iter().enumerate() {
                if val == 0i32 { continue; }
                out.push_str(&format!("     ILD({:4})={:08X}\n", idx0 + 1, val as u32));
            }
            for (idx0, &val) in a_iw.iter().enumerate() {
                if val == 0i32 { continue; }
                out.push_str(&format!("      IW({:4})={:08X}\n", idx0 + 1, val as u32));
            }
            for w in 1..=2048i32 {
                let v = ctx.bandd.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("   BANDD({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.bands.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("   BANDS({:4})={:08X}\n", w, v as u32));
                }
            }
        }
        // ---- CASE 2 ----
        {
            let mut ctx = crate::commons::Context::new();
            ctx.bandd = etch_f77_rt::WordBuf::new(2048);
            ctx.bandd.set_i32(1, 1);
            ctx.bandd.set_i32(2, 2);
            ctx.bandd.set_i32(3, 3);
            ctx.bandd.set_i32(4, 4);
            ctx.bandd.set_i32(5, 1);
            ctx.bandd.set_i32(6, 2);
            ctx.bandd.set_i32(7, 3);
            ctx.bandd.set_i32(8, 4);
            ctx.bandd.set_i32(9, 1);
            ctx.bandd.set_i32(10, 2);
            ctx.bandd.set_i32(11, 3);
            ctx.bandd.set_i32(12, 4);
            ctx.bandd.set_i32(13, 1);
            ctx.bandd.set_i32(14, 2);
            ctx.bandd.set_i32(15, 3);
            ctx.bandd.set_i32(16, 4);
            ctx.bands = etch_f77_rt::WordBuf::new(2048);
            ctx.bands.set_i32(1, 1);
            ctx.bands.set_i32(2, 2);
            ctx.bands.set_i32(3, 3);
            ctx.bands.set_i32(4, 4);
            ctx.bands.set_i32(5, 1);
            ctx.bands.set_i32(6, 2);
            ctx.bands.set_i32(7, 3);
            ctx.bands.set_i32(8, 4);
            ctx.bands.set_i32(9, 1);
            ctx.bands.set_i32(10, 2);
            ctx.bands.set_i32(11, 3);
            ctx.bands.set_i32(12, 4);
            ctx.bands.set_i32(13, 1);
            ctx.bands.set_i32(14, 2);
            ctx.bands.set_i32(15, 3);
            ctx.bands.set_i32(16, 4);
            let mut a_ideg: Vec<i32> = vec![0i32; 2048];
            a_ideg[0] = 4i32;
            a_ideg[1] = 1i32;
            a_ideg[2] = 2i32;
            a_ideg[3] = 3i32;
            a_ideg[4] = 4i32;
            a_ideg[5] = 1i32;
            a_ideg[6] = 2i32;
            a_ideg[7] = 3i32;
            a_ideg[8] = 4i32;
            a_ideg[9] = 1i32;
            a_ideg[10] = 2i32;
            a_ideg[11] = 3i32;
            a_ideg[12] = 4i32;
            a_ideg[13] = 1i32;
            a_ideg[14] = 2i32;
            a_ideg[15] = 3i32;
            a_ideg[16] = 4i32;
            a_ideg[17] = 1i32;
            a_ideg[18] = 2i32;
            a_ideg[19] = 3i32;
            a_ideg[20] = 4i32;
            a_ideg[21] = 1i32;
            a_ideg[22] = 2i32;
            a_ideg[23] = 3i32;
            a_ideg[24] = 4i32;
            a_ideg[25] = 1i32;
            a_ideg[26] = 2i32;
            a_ideg[27] = 3i32;
            a_ideg[28] = 4i32;
            a_ideg[29] = 1i32;
            a_ideg[30] = 2i32;
            a_ideg[31] = 3i32;
            let mut a_new: Vec<i32> = vec![0i32; 2048];
            a_new[0] = 4i32;
            a_new[1] = 1i32;
            a_new[2] = 2i32;
            a_new[3] = 3i32;
            a_new[4] = 4i32;
            a_new[5] = 1i32;
            a_new[6] = 2i32;
            a_new[7] = 3i32;
            a_new[8] = 4i32;
            a_new[9] = 1i32;
            a_new[10] = 2i32;
            a_new[11] = 3i32;
            a_new[12] = 4i32;
            a_new[13] = 1i32;
            a_new[14] = 2i32;
            a_new[15] = 3i32;
            a_new[16] = 4i32;
            a_new[17] = 1i32;
            a_new[18] = 2i32;
            a_new[19] = 3i32;
            a_new[20] = 4i32;
            a_new[21] = 1i32;
            a_new[22] = 2i32;
            a_new[23] = 3i32;
            a_new[24] = 4i32;
            a_new[25] = 1i32;
            a_new[26] = 2i32;
            a_new[27] = 3i32;
            a_new[28] = 4i32;
            a_new[29] = 1i32;
            a_new[30] = 2i32;
            a_new[31] = 3i32;
            let mut a_ild: Vec<i32> = vec![0i32; 2048];
            a_ild[0] = 4i32;
            a_ild[1] = 1i32;
            a_ild[2] = 2i32;
            a_ild[3] = 3i32;
            a_ild[4] = 4i32;
            a_ild[5] = 1i32;
            a_ild[6] = 2i32;
            a_ild[7] = 3i32;
            a_ild[8] = 4i32;
            a_ild[9] = 1i32;
            a_ild[10] = 2i32;
            a_ild[11] = 3i32;
            a_ild[12] = 4i32;
            a_ild[13] = 1i32;
            a_ild[14] = 2i32;
            a_ild[15] = 3i32;
            a_ild[16] = 4i32;
            a_ild[17] = 1i32;
            a_ild[18] = 2i32;
            a_ild[19] = 3i32;
            a_ild[20] = 4i32;
            a_ild[21] = 1i32;
            a_ild[22] = 2i32;
            a_ild[23] = 3i32;
            a_ild[24] = 4i32;
            a_ild[25] = 1i32;
            a_ild[26] = 2i32;
            a_ild[27] = 3i32;
            a_ild[28] = 4i32;
            a_ild[29] = 1i32;
            a_ild[30] = 2i32;
            a_ild[31] = 3i32;
            let mut a_iw: Vec<i32> = vec![0i32; 2048];
            a_iw[0] = 4i32;
            a_iw[1] = 1i32;
            a_iw[2] = 2i32;
            a_iw[3] = 3i32;
            a_iw[4] = 4i32;
            a_iw[5] = 1i32;
            a_iw[6] = 2i32;
            a_iw[7] = 3i32;
            a_iw[8] = 4i32;
            a_iw[9] = 1i32;
            a_iw[10] = 2i32;
            a_iw[11] = 3i32;
            a_iw[12] = 4i32;
            a_iw[13] = 1i32;
            a_iw[14] = 2i32;
            a_iw[15] = 3i32;
            a_iw[16] = 4i32;
            a_iw[17] = 1i32;
            a_iw[18] = 2i32;
            a_iw[19] = 3i32;
            a_iw[20] = 4i32;
            a_iw[21] = 1i32;
            a_iw[22] = 2i32;
            a_iw[23] = 3i32;
            a_iw[24] = 4i32;
            a_iw[25] = 1i32;
            a_iw[26] = 2i32;
            a_iw[27] = 3i32;
            a_iw[28] = 4i32;
            a_iw[29] = 1i32;
            a_iw[30] = 2i32;
            a_iw[31] = 3i32;
            stack(&mut ctx, &a_ideg, &mut a_new, &mut a_ild, &mut a_iw);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 2));
            for (idx0, &val) in a_new.iter().enumerate() {
                if val == 0i32 { continue; }
                out.push_str(&format!("     NEW({:4})={:08X}\n", idx0 + 1, val as u32));
            }
            for (idx0, &val) in a_ild.iter().enumerate() {
                if val == 0i32 { continue; }
                out.push_str(&format!("     ILD({:4})={:08X}\n", idx0 + 1, val as u32));
            }
            for (idx0, &val) in a_iw.iter().enumerate() {
                if val == 0i32 { continue; }
                out.push_str(&format!("      IW({:4})={:08X}\n", idx0 + 1, val as u32));
            }
            for w in 1..=2048i32 {
                let v = ctx.bandd.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("   BANDD({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.bands.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("   BANDS({:4})={:08X}\n", w, v as u32));
                }
            }
        }
        // ---- CASE 3 ----
        {
            let mut ctx = crate::commons::Context::new();
            ctx.bandd = etch_f77_rt::WordBuf::new(2048);
            ctx.bandd.set_i32(1, 4);
            ctx.bandd.set_i32(2, 1);
            ctx.bandd.set_i32(3, 2);
            ctx.bandd.set_i32(4, 3);
            ctx.bandd.set_i32(5, 4);
            ctx.bandd.set_i32(6, 1);
            ctx.bandd.set_i32(7, 2);
            ctx.bandd.set_i32(8, 3);
            ctx.bandd.set_i32(9, 4);
            ctx.bandd.set_i32(10, 1);
            ctx.bandd.set_i32(11, 2);
            ctx.bandd.set_i32(12, 3);
            ctx.bandd.set_i32(13, 4);
            ctx.bandd.set_i32(14, 1);
            ctx.bandd.set_i32(15, 2);
            ctx.bandd.set_i32(16, 3);
            ctx.bands = etch_f77_rt::WordBuf::new(2048);
            ctx.bands.set_i32(1, 4);
            ctx.bands.set_i32(2, 1);
            ctx.bands.set_i32(3, 2);
            ctx.bands.set_i32(4, 3);
            ctx.bands.set_i32(5, 4);
            ctx.bands.set_i32(6, 1);
            ctx.bands.set_i32(7, 2);
            ctx.bands.set_i32(8, 3);
            ctx.bands.set_i32(9, 4);
            ctx.bands.set_i32(10, 1);
            ctx.bands.set_i32(11, 2);
            ctx.bands.set_i32(12, 3);
            ctx.bands.set_i32(13, 4);
            ctx.bands.set_i32(14, 1);
            ctx.bands.set_i32(15, 2);
            ctx.bands.set_i32(16, 3);
            let mut a_ideg: Vec<i32> = vec![0i32; 2048];
            a_ideg[0] = 3i32;
            a_ideg[1] = 4i32;
            a_ideg[2] = 1i32;
            a_ideg[3] = 2i32;
            a_ideg[4] = 3i32;
            a_ideg[5] = 4i32;
            a_ideg[6] = 1i32;
            a_ideg[7] = 2i32;
            a_ideg[8] = 3i32;
            a_ideg[9] = 4i32;
            a_ideg[10] = 1i32;
            a_ideg[11] = 2i32;
            a_ideg[12] = 3i32;
            a_ideg[13] = 4i32;
            a_ideg[14] = 1i32;
            a_ideg[15] = 2i32;
            a_ideg[16] = 3i32;
            a_ideg[17] = 4i32;
            a_ideg[18] = 1i32;
            a_ideg[19] = 2i32;
            a_ideg[20] = 3i32;
            a_ideg[21] = 4i32;
            a_ideg[22] = 1i32;
            a_ideg[23] = 2i32;
            a_ideg[24] = 3i32;
            a_ideg[25] = 4i32;
            a_ideg[26] = 1i32;
            a_ideg[27] = 2i32;
            a_ideg[28] = 3i32;
            a_ideg[29] = 4i32;
            a_ideg[30] = 1i32;
            a_ideg[31] = 2i32;
            let mut a_new: Vec<i32> = vec![0i32; 2048];
            a_new[0] = 3i32;
            a_new[1] = 4i32;
            a_new[2] = 1i32;
            a_new[3] = 2i32;
            a_new[4] = 3i32;
            a_new[5] = 4i32;
            a_new[6] = 1i32;
            a_new[7] = 2i32;
            a_new[8] = 3i32;
            a_new[9] = 4i32;
            a_new[10] = 1i32;
            a_new[11] = 2i32;
            a_new[12] = 3i32;
            a_new[13] = 4i32;
            a_new[14] = 1i32;
            a_new[15] = 2i32;
            a_new[16] = 3i32;
            a_new[17] = 4i32;
            a_new[18] = 1i32;
            a_new[19] = 2i32;
            a_new[20] = 3i32;
            a_new[21] = 4i32;
            a_new[22] = 1i32;
            a_new[23] = 2i32;
            a_new[24] = 3i32;
            a_new[25] = 4i32;
            a_new[26] = 1i32;
            a_new[27] = 2i32;
            a_new[28] = 3i32;
            a_new[29] = 4i32;
            a_new[30] = 1i32;
            a_new[31] = 2i32;
            let mut a_ild: Vec<i32> = vec![0i32; 2048];
            a_ild[0] = 3i32;
            a_ild[1] = 4i32;
            a_ild[2] = 1i32;
            a_ild[3] = 2i32;
            a_ild[4] = 3i32;
            a_ild[5] = 4i32;
            a_ild[6] = 1i32;
            a_ild[7] = 2i32;
            a_ild[8] = 3i32;
            a_ild[9] = 4i32;
            a_ild[10] = 1i32;
            a_ild[11] = 2i32;
            a_ild[12] = 3i32;
            a_ild[13] = 4i32;
            a_ild[14] = 1i32;
            a_ild[15] = 2i32;
            a_ild[16] = 3i32;
            a_ild[17] = 4i32;
            a_ild[18] = 1i32;
            a_ild[19] = 2i32;
            a_ild[20] = 3i32;
            a_ild[21] = 4i32;
            a_ild[22] = 1i32;
            a_ild[23] = 2i32;
            a_ild[24] = 3i32;
            a_ild[25] = 4i32;
            a_ild[26] = 1i32;
            a_ild[27] = 2i32;
            a_ild[28] = 3i32;
            a_ild[29] = 4i32;
            a_ild[30] = 1i32;
            a_ild[31] = 2i32;
            let mut a_iw: Vec<i32> = vec![0i32; 2048];
            a_iw[0] = 3i32;
            a_iw[1] = 4i32;
            a_iw[2] = 1i32;
            a_iw[3] = 2i32;
            a_iw[4] = 3i32;
            a_iw[5] = 4i32;
            a_iw[6] = 1i32;
            a_iw[7] = 2i32;
            a_iw[8] = 3i32;
            a_iw[9] = 4i32;
            a_iw[10] = 1i32;
            a_iw[11] = 2i32;
            a_iw[12] = 3i32;
            a_iw[13] = 4i32;
            a_iw[14] = 1i32;
            a_iw[15] = 2i32;
            a_iw[16] = 3i32;
            a_iw[17] = 4i32;
            a_iw[18] = 1i32;
            a_iw[19] = 2i32;
            a_iw[20] = 3i32;
            a_iw[21] = 4i32;
            a_iw[22] = 1i32;
            a_iw[23] = 2i32;
            a_iw[24] = 3i32;
            a_iw[25] = 4i32;
            a_iw[26] = 1i32;
            a_iw[27] = 2i32;
            a_iw[28] = 3i32;
            a_iw[29] = 4i32;
            a_iw[30] = 1i32;
            a_iw[31] = 2i32;
            stack(&mut ctx, &a_ideg, &mut a_new, &mut a_ild, &mut a_iw);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 3));
            for (idx0, &val) in a_new.iter().enumerate() {
                if val == 0i32 { continue; }
                out.push_str(&format!("     NEW({:4})={:08X}\n", idx0 + 1, val as u32));
            }
            for (idx0, &val) in a_ild.iter().enumerate() {
                if val == 0i32 { continue; }
                out.push_str(&format!("     ILD({:4})={:08X}\n", idx0 + 1, val as u32));
            }
            for (idx0, &val) in a_iw.iter().enumerate() {
                if val == 0i32 { continue; }
                out.push_str(&format!("      IW({:4})={:08X}\n", idx0 + 1, val as u32));
            }
            for w in 1..=2048i32 {
                let v = ctx.bandd.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("   BANDD({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.bands.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("   BANDS({:4})={:08X}\n", w, v as u32));
                }
            }
        }
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/stack.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
