//! Port of `vendor/nastran95/mis/piklvl.f` (`SUBROUTINE PIKLVL`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

#[allow(unused_mut, unused_variables, unused_assignments, unused_parens, clippy::all)]
/// Port of Fortran `SUBROUTINE PIKLVL`.
pub fn piklvl(ctx: &mut crate::commons::Context, lvls1: &[i32], lvls2: &mut [i32], ccstor: &[i32], idflt: i32, isdir: &mut i32, xc: i32, nhigh: &mut [i32], nlow: &mut [i32], nacum: &mut [i32], size: &mut [i32], stpt: &mut [i32]) -> i32 {
    let mut end: i32 = 0i32;
    let mut i: i32 = 0i32;
    let mut inode: i32 = 0i32;
    let mut it: i32 = 0i32;
    let mut j: i32 = 0i32;
    let mut k: i32 = 0i32;
    let mut lvlnh: i32 = 0i32;
    let mut lvlnl: i32 = 0i32;
    let mut m: i32 = 0i32;
    let mut max1: i32 = 0i32;
    let mut max2: i32 = 0i32;
    let mut n: i32 = 0i32;
    let mut temp: i32 = 0i32;
    let mut __do_end_20: i32 = 0;
    let mut __do_step_20: i32 = 1;
    let mut __do_end_36: i32 = 0;
    let mut __do_step_36: i32 = 1;
    let mut __label: i32 = 0;
    'dispatch: loop {
        match __label {
            0 => {
                // THIS ROUTINE IS USED ONLY BY GIBSTK OF BANDIT MODULE
                // PIKLVL CHOOSES THE LEVEL STRUCTURE  USED IN NUMBERING GRAPH
                // LVLS1-    ON INPUT CONTAINS FORWARD LEVELING INFO
                // LVLS2-    ON INPUT CONTAINS REVERSE LEVELING INFO
                // ON OUTPUT THE FINAL LEVEL STRUCTURE CHOSEN
                // CCSTOR-   ON INPUT CONTAINS CONNECTED COMPONENT INFO
                // IDFLT-    ON INPUT =1 IF WDTH LVLS1'WDTH LVLS2, =2 OTHERWISE
                // NHIGH     KEEPS TRACK OF LEVEL WIDTHS FOR HIGH NUMBERING
                // DIMENSION OF NHIGH IS MAXIMUM ALLOWABLE NUMBER OF LEVELS
                // NLOW-     KEEPS TRACK OF LEVEL WIDTHS FOR LOW NUMBERING
                // NACUM-    KEEPS TRACK OF LEVEL WIDTHS FOR CHOSEN LEVEL STRUCTURE
                // XC-       NUMBER OF MAXIMUM ALLOWABLE CONNECTED COMPONENTS
                // (IS THE DIMENSION FOR SIZE AND STPT)
                // SIZE(I)-  SIZE OF ITH CONNECTED COMPONENT
                // STPT(I)-  INDEX INTO CCSTORE OF 1ST NODE IN ITH CON COMPT
                // ISDIR-    FLAG WHICH INDICATES WHICH WAY THE LARGEST CONNECTED
                // COMPONENT FELL.  =+1 IF LOW AND -1 IF HIGH
                // PART 1 -
                // ========
                // SORTS SIZE AND STPT HERE, IN DECENDING ORDER
                // (PREVIOUS SORT2 ROUTINE IS NOW MOVED INTO HERE.
                // THE ORIGINAL BUBBLE SORT HAS BEEN REPLACED BY THE MODIFIED SHELL
                // SORT WHICH IS MUCH FASTER   /G.CHAN,  MAY 1988)
                if xc == 0 {
                    return 1;
                }
                m = xc;
                __label = 10;
            }
            10 => {
                m = m/2;
                if m == 0 {
                    __label = 70;
                    continue 'dispatch;
                }
                j = 1;
                k = xc-m;
                __label = 20;
            }
            20 => {
                i = j;
                __label = 30;
            }
            30 => {
                n = i+m;
                if etch_f77_rt::arith_cmp(size[etch_f77_rt::f_idx(n)]-size[etch_f77_rt::f_idx(i)]) <= 0 {
                    __label = 60;
                } else {
                    __label = 50;
                }
                continue 'dispatch;
            }
            50 => {
                temp = size[etch_f77_rt::f_idx(i)];
                size[etch_f77_rt::f_idx(i)] = size[etch_f77_rt::f_idx(n)];
                size[etch_f77_rt::f_idx(n)] = temp;
                temp = stpt[etch_f77_rt::f_idx(i)];
                stpt[etch_f77_rt::f_idx(i)] = stpt[etch_f77_rt::f_idx(n)];
                stpt[etch_f77_rt::f_idx(n)] = temp;
                i = i-m;
                if i >= 1 {
                    __label = 30;
                    continue 'dispatch;
                }
                __label = 60;
            }
            60 => {
                j = j+1;
                if etch_f77_rt::arith_cmp(j-k) <= 0 {
                    __label = 20;
                } else {
                    __label = 10;
                }
                continue 'dispatch;
            }
            70 => {
                i = 1;
                __do_end_20 = xc;
                __do_step_20 = 1;
                if (__do_step_20 > 0 && i <= __do_end_20) || (__do_step_20 < 0 && i >= __do_end_20) {
                    __label = 1000020;
                } else {
                    __label = 2000020;
                }
            }
            1000020 => {
                j = stpt[etch_f77_rt::f_idx(i)];
                end = size[etch_f77_rt::f_idx(i)]+j-1;
                k = 1;
                let __do_end_71 = ctx.bandg.get_i32(2);
                let __do_step_71 = 1;
                while (__do_step_71 > 0 && k <= __do_end_71) || (__do_step_71 < 0 && k >= __do_end_71) {
                    nhigh[etch_f77_rt::f_idx(k)] = nacum[etch_f77_rt::f_idx(k)];
                    nlow[etch_f77_rt::f_idx(k)] = nacum[etch_f77_rt::f_idx(k)];
                    k = k + __do_step_71;
                }
                k = j;
                let __do_end_78 = end;
                let __do_step_78 = 1;
                while (__do_step_78 > 0 && k <= __do_end_78) || (__do_step_78 < 0 && k >= __do_end_78) {
                    inode = ccstor[etch_f77_rt::f_idx(k)];
                    lvlnh = lvls1[etch_f77_rt::f_idx(inode)];
                    nhigh[etch_f77_rt::f_idx(lvlnh)] = nhigh[etch_f77_rt::f_idx(lvlnh)]+1;
                    lvlnl = lvls2[etch_f77_rt::f_idx(inode)];
                    nlow[etch_f77_rt::f_idx(lvlnl)] = nlow[etch_f77_rt::f_idx(lvlnl)]+1;
                    k = k + __do_step_78;
                }
                max1 = 0;
                max2 = 0;
                k = 1;
                __do_end_36 = ctx.bandg.get_i32(2);
                __do_step_36 = 1;
                if (__do_step_36 > 0 && k <= __do_end_36) || (__do_step_36 < 0 && k >= __do_end_36) {
                    __label = 1000036;
                } else {
                    __label = 2000036;
                }
            }
            1000036 => {
                if 2*nacum[etch_f77_rt::f_idx(k)] == nlow[etch_f77_rt::f_idx(k)]+nhigh[etch_f77_rt::f_idx(k)] {
                    __label = 220;
                    continue 'dispatch;
                }
                if nhigh[etch_f77_rt::f_idx(k)] > max1 {
                    max1 = nhigh[etch_f77_rt::f_idx(k)];
                }
                if nlow[etch_f77_rt::f_idx(k)] > max2 {
                    max2 = nlow[etch_f77_rt::f_idx(k)];
                }
                __label = 220;
            }
            220 => {
                k = k + __do_step_36;
                if (__do_step_36 > 0 && k <= __do_end_36) || (__do_step_36 < 0 && k >= __do_end_36) {
                    __label = 1000036;
                    continue 'dispatch;
                }
                __label = 2000036;
            }
            2000036 => {
                // SET IT= NUMBER OF LEVEL STRUCTURE TO BE USED
                it = 1;
                if max1 > max2 {
                    it = 2;
                }
                if max1 == max2 {
                    it = idflt;
                }
                if it == 2 {
                    __label = 250;
                    continue 'dispatch;
                }
                if i == 1 {
                    (*isdir) = -1;
                }
                k = j;
                let __do_end_107 = end;
                let __do_step_107 = 1;
                while (__do_step_107 > 0 && k <= __do_end_107) || (__do_step_107 < 0 && k >= __do_end_107) {
                    inode = ccstor[etch_f77_rt::f_idx(k)];
                    lvls2[etch_f77_rt::f_idx(inode)] = lvls1[etch_f77_rt::f_idx(inode)];
                    k = k + __do_step_107;
                }
                k = 1;
                let __do_end_114 = ctx.bandg.get_i32(2);
                let __do_step_114 = 1;
                while (__do_step_114 > 0 && k <= __do_end_114) || (__do_step_114 < 0 && k >= __do_end_114) {
                    nacum[etch_f77_rt::f_idx(k)] = nhigh[etch_f77_rt::f_idx(k)];
                    k = k + __do_step_114;
                }
                __label = 270;
                continue 'dispatch;
            }
            250 => {
                k = 1;
                let __do_end_121 = ctx.bandg.get_i32(2);
                let __do_step_121 = 1;
                while (__do_step_121 > 0 && k <= __do_end_121) || (__do_step_121 < 0 && k >= __do_end_121) {
                    nacum[etch_f77_rt::f_idx(k)] = nlow[etch_f77_rt::f_idx(k)];
                    k = k + __do_step_121;
                }
                __label = 270;
            }
            270 => {
                i = i + __do_step_20;
                if (__do_step_20 > 0 && i <= __do_end_20) || (__do_step_20 < 0 && i >= __do_end_20) {
                    __label = 1000020;
                    continue 'dispatch;
                }
                __label = 2000020;
            }
            2000020 => {
                return 0;
            }
            _ => break,
        }
    }
    0
}

#[cfg(test)]
#[allow(unused_mut)]
mod rusty_parity_tests {
    use super::*;

    #[test]
    fn piklvl_matches_gfortran_oracle_bit_exact() {
        let mut out = String::new();
        // ---- CASE 1 ----
        {
            let mut ctx = crate::commons::Context::new();
            ctx.bandg = etch_f77_rt::WordBuf::new_filled(2048, 1);
            ctx.bandg.set_i32(1, 2);
            ctx.bandg.set_i32(2, 3);
            ctx.bandg.set_i32(3, 4);
            ctx.bandg.set_i32(4, 1);
            ctx.bandg.set_i32(5, 2);
            ctx.bandg.set_i32(6, 3);
            ctx.bandg.set_i32(7, 4);
            ctx.bandg.set_i32(8, 1);
            ctx.bandg.set_i32(9, 2);
            ctx.bandg.set_i32(10, 3);
            ctx.bandg.set_i32(11, 4);
            ctx.bandg.set_i32(12, 1);
            ctx.bandg.set_i32(13, 2);
            ctx.bandg.set_i32(14, 3);
            ctx.bandg.set_i32(15, 4);
            ctx.bandg.set_i32(16, 1);
            let mut a_lvls1: Vec<i32> = vec![1i32; 2048];
            a_lvls1[0] = 1i32;
            a_lvls1[1] = 2i32;
            a_lvls1[2] = 3i32;
            a_lvls1[3] = 4i32;
            a_lvls1[4] = 1i32;
            a_lvls1[5] = 2i32;
            a_lvls1[6] = 3i32;
            a_lvls1[7] = 4i32;
            a_lvls1[8] = 1i32;
            a_lvls1[9] = 2i32;
            a_lvls1[10] = 3i32;
            a_lvls1[11] = 4i32;
            a_lvls1[12] = 1i32;
            a_lvls1[13] = 2i32;
            a_lvls1[14] = 3i32;
            a_lvls1[15] = 4i32;
            a_lvls1[16] = 1i32;
            a_lvls1[17] = 2i32;
            a_lvls1[18] = 3i32;
            a_lvls1[19] = 4i32;
            a_lvls1[20] = 1i32;
            a_lvls1[21] = 2i32;
            a_lvls1[22] = 3i32;
            a_lvls1[23] = 4i32;
            a_lvls1[24] = 1i32;
            a_lvls1[25] = 2i32;
            a_lvls1[26] = 3i32;
            a_lvls1[27] = 4i32;
            a_lvls1[28] = 1i32;
            a_lvls1[29] = 2i32;
            a_lvls1[30] = 3i32;
            a_lvls1[31] = 4i32;
            let mut a_lvls2: Vec<i32> = vec![1i32; 2048];
            a_lvls2[0] = 1i32;
            a_lvls2[1] = 2i32;
            a_lvls2[2] = 3i32;
            a_lvls2[3] = 4i32;
            a_lvls2[4] = 1i32;
            a_lvls2[5] = 2i32;
            a_lvls2[6] = 3i32;
            a_lvls2[7] = 4i32;
            a_lvls2[8] = 1i32;
            a_lvls2[9] = 2i32;
            a_lvls2[10] = 3i32;
            a_lvls2[11] = 4i32;
            a_lvls2[12] = 1i32;
            a_lvls2[13] = 2i32;
            a_lvls2[14] = 3i32;
            a_lvls2[15] = 4i32;
            a_lvls2[16] = 1i32;
            a_lvls2[17] = 2i32;
            a_lvls2[18] = 3i32;
            a_lvls2[19] = 4i32;
            a_lvls2[20] = 1i32;
            a_lvls2[21] = 2i32;
            a_lvls2[22] = 3i32;
            a_lvls2[23] = 4i32;
            a_lvls2[24] = 1i32;
            a_lvls2[25] = 2i32;
            a_lvls2[26] = 3i32;
            a_lvls2[27] = 4i32;
            a_lvls2[28] = 1i32;
            a_lvls2[29] = 2i32;
            a_lvls2[30] = 3i32;
            a_lvls2[31] = 4i32;
            let mut a_ccstor: Vec<i32> = vec![1i32; 2048];
            a_ccstor[0] = 1i32;
            a_ccstor[1] = 2i32;
            a_ccstor[2] = 3i32;
            a_ccstor[3] = 4i32;
            a_ccstor[4] = 1i32;
            a_ccstor[5] = 2i32;
            a_ccstor[6] = 3i32;
            a_ccstor[7] = 4i32;
            a_ccstor[8] = 1i32;
            a_ccstor[9] = 2i32;
            a_ccstor[10] = 3i32;
            a_ccstor[11] = 4i32;
            a_ccstor[12] = 1i32;
            a_ccstor[13] = 2i32;
            a_ccstor[14] = 3i32;
            a_ccstor[15] = 4i32;
            a_ccstor[16] = 1i32;
            a_ccstor[17] = 2i32;
            a_ccstor[18] = 3i32;
            a_ccstor[19] = 4i32;
            a_ccstor[20] = 1i32;
            a_ccstor[21] = 2i32;
            a_ccstor[22] = 3i32;
            a_ccstor[23] = 4i32;
            a_ccstor[24] = 1i32;
            a_ccstor[25] = 2i32;
            a_ccstor[26] = 3i32;
            a_ccstor[27] = 4i32;
            a_ccstor[28] = 1i32;
            a_ccstor[29] = 2i32;
            a_ccstor[30] = 3i32;
            a_ccstor[31] = 4i32;
            let mut a_idflt: i32 = 4i32;
            let mut a_isdir: i32 = 4i32;
            let mut a_xc: i32 = 4i32;
            let mut a_nhigh: Vec<i32> = vec![1i32; 2048];
            a_nhigh[0] = 1i32;
            a_nhigh[1] = 2i32;
            a_nhigh[2] = 3i32;
            a_nhigh[3] = 4i32;
            a_nhigh[4] = 1i32;
            a_nhigh[5] = 2i32;
            a_nhigh[6] = 3i32;
            a_nhigh[7] = 4i32;
            a_nhigh[8] = 1i32;
            a_nhigh[9] = 2i32;
            a_nhigh[10] = 3i32;
            a_nhigh[11] = 4i32;
            a_nhigh[12] = 1i32;
            a_nhigh[13] = 2i32;
            a_nhigh[14] = 3i32;
            a_nhigh[15] = 4i32;
            a_nhigh[16] = 1i32;
            a_nhigh[17] = 2i32;
            a_nhigh[18] = 3i32;
            a_nhigh[19] = 4i32;
            a_nhigh[20] = 1i32;
            a_nhigh[21] = 2i32;
            a_nhigh[22] = 3i32;
            a_nhigh[23] = 4i32;
            a_nhigh[24] = 1i32;
            a_nhigh[25] = 2i32;
            a_nhigh[26] = 3i32;
            a_nhigh[27] = 4i32;
            a_nhigh[28] = 1i32;
            a_nhigh[29] = 2i32;
            a_nhigh[30] = 3i32;
            a_nhigh[31] = 4i32;
            let mut a_nlow: Vec<i32> = vec![1i32; 2048];
            a_nlow[0] = 1i32;
            a_nlow[1] = 2i32;
            a_nlow[2] = 3i32;
            a_nlow[3] = 4i32;
            a_nlow[4] = 1i32;
            a_nlow[5] = 2i32;
            a_nlow[6] = 3i32;
            a_nlow[7] = 4i32;
            a_nlow[8] = 1i32;
            a_nlow[9] = 2i32;
            a_nlow[10] = 3i32;
            a_nlow[11] = 4i32;
            a_nlow[12] = 1i32;
            a_nlow[13] = 2i32;
            a_nlow[14] = 3i32;
            a_nlow[15] = 4i32;
            a_nlow[16] = 1i32;
            a_nlow[17] = 2i32;
            a_nlow[18] = 3i32;
            a_nlow[19] = 4i32;
            a_nlow[20] = 1i32;
            a_nlow[21] = 2i32;
            a_nlow[22] = 3i32;
            a_nlow[23] = 4i32;
            a_nlow[24] = 1i32;
            a_nlow[25] = 2i32;
            a_nlow[26] = 3i32;
            a_nlow[27] = 4i32;
            a_nlow[28] = 1i32;
            a_nlow[29] = 2i32;
            a_nlow[30] = 3i32;
            a_nlow[31] = 4i32;
            let mut a_nacum: Vec<i32> = vec![1i32; 2048];
            a_nacum[0] = 1i32;
            a_nacum[1] = 2i32;
            a_nacum[2] = 3i32;
            a_nacum[3] = 4i32;
            a_nacum[4] = 1i32;
            a_nacum[5] = 2i32;
            a_nacum[6] = 3i32;
            a_nacum[7] = 4i32;
            a_nacum[8] = 1i32;
            a_nacum[9] = 2i32;
            a_nacum[10] = 3i32;
            a_nacum[11] = 4i32;
            a_nacum[12] = 1i32;
            a_nacum[13] = 2i32;
            a_nacum[14] = 3i32;
            a_nacum[15] = 4i32;
            a_nacum[16] = 1i32;
            a_nacum[17] = 2i32;
            a_nacum[18] = 3i32;
            a_nacum[19] = 4i32;
            a_nacum[20] = 1i32;
            a_nacum[21] = 2i32;
            a_nacum[22] = 3i32;
            a_nacum[23] = 4i32;
            a_nacum[24] = 1i32;
            a_nacum[25] = 2i32;
            a_nacum[26] = 3i32;
            a_nacum[27] = 4i32;
            a_nacum[28] = 1i32;
            a_nacum[29] = 2i32;
            a_nacum[30] = 3i32;
            a_nacum[31] = 4i32;
            let mut a_size: Vec<i32> = vec![1i32; 2048];
            a_size[0] = 1i32;
            a_size[1] = 2i32;
            a_size[2] = 3i32;
            a_size[3] = 4i32;
            a_size[4] = 1i32;
            a_size[5] = 2i32;
            a_size[6] = 3i32;
            a_size[7] = 4i32;
            a_size[8] = 1i32;
            a_size[9] = 2i32;
            a_size[10] = 3i32;
            a_size[11] = 4i32;
            a_size[12] = 1i32;
            a_size[13] = 2i32;
            a_size[14] = 3i32;
            a_size[15] = 4i32;
            a_size[16] = 1i32;
            a_size[17] = 2i32;
            a_size[18] = 3i32;
            a_size[19] = 4i32;
            a_size[20] = 1i32;
            a_size[21] = 2i32;
            a_size[22] = 3i32;
            a_size[23] = 4i32;
            a_size[24] = 1i32;
            a_size[25] = 2i32;
            a_size[26] = 3i32;
            a_size[27] = 4i32;
            a_size[28] = 1i32;
            a_size[29] = 2i32;
            a_size[30] = 3i32;
            a_size[31] = 4i32;
            let mut a_stpt: Vec<i32> = vec![1i32; 2048];
            a_stpt[0] = 1i32;
            a_stpt[1] = 2i32;
            a_stpt[2] = 3i32;
            a_stpt[3] = 4i32;
            a_stpt[4] = 1i32;
            a_stpt[5] = 2i32;
            a_stpt[6] = 3i32;
            a_stpt[7] = 4i32;
            a_stpt[8] = 1i32;
            a_stpt[9] = 2i32;
            a_stpt[10] = 3i32;
            a_stpt[11] = 4i32;
            a_stpt[12] = 1i32;
            a_stpt[13] = 2i32;
            a_stpt[14] = 3i32;
            a_stpt[15] = 4i32;
            a_stpt[16] = 1i32;
            a_stpt[17] = 2i32;
            a_stpt[18] = 3i32;
            a_stpt[19] = 4i32;
            a_stpt[20] = 1i32;
            a_stpt[21] = 2i32;
            a_stpt[22] = 3i32;
            a_stpt[23] = 4i32;
            a_stpt[24] = 1i32;
            a_stpt[25] = 2i32;
            a_stpt[26] = 3i32;
            a_stpt[27] = 4i32;
            a_stpt[28] = 1i32;
            a_stpt[29] = 2i32;
            a_stpt[30] = 3i32;
            a_stpt[31] = 4i32;
            let ret_alt = piklvl(&mut ctx, &a_lvls1, &mut a_lvls2, &a_ccstor, a_idflt, &mut a_isdir, a_xc, &mut a_nhigh, &mut a_nlow, &mut a_nacum, &mut a_size, &mut a_stpt);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 1));
            out.push_str(&format!("  ALTRET({:4})={:08X}\n", 1, ret_alt as u32));
            for (idx0, &val) in a_lvls2.iter().enumerate() {
                if val == 0i32 { continue; }
                out.push_str(&format!("   LVLS2({:4})={:08X}\n", idx0 + 1, val as u32));
            }
            out.push_str(&format!("   ISDIR({:4})={:08X}\n", 1, a_isdir as u32));
            for (idx0, &val) in a_nhigh.iter().enumerate() {
                if val == 0i32 { continue; }
                out.push_str(&format!("   NHIGH({:4})={:08X}\n", idx0 + 1, val as u32));
            }
            for (idx0, &val) in a_nlow.iter().enumerate() {
                if val == 0i32 { continue; }
                out.push_str(&format!("    NLOW({:4})={:08X}\n", idx0 + 1, val as u32));
            }
            for (idx0, &val) in a_nacum.iter().enumerate() {
                if val == 0i32 { continue; }
                out.push_str(&format!("   NACUM({:4})={:08X}\n", idx0 + 1, val as u32));
            }
            for (idx0, &val) in a_size.iter().enumerate() {
                if val == 0i32 { continue; }
                out.push_str(&format!("    SIZE({:4})={:08X}\n", idx0 + 1, val as u32));
            }
            for (idx0, &val) in a_stpt.iter().enumerate() {
                if val == 0i32 { continue; }
                out.push_str(&format!("    STPT({:4})={:08X}\n", idx0 + 1, val as u32));
            }
            for w in 1..=2048i32 {
                let v = ctx.bandg.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("   BANDG({:4})={:08X}\n", w, v as u32));
                }
            }
        }
        // ---- CASE 2 ----
        {
            let mut ctx = crate::commons::Context::new();
            ctx.bandg = etch_f77_rt::WordBuf::new_filled(2048, 1);
            ctx.bandg.set_i32(1, 1);
            ctx.bandg.set_i32(2, 2);
            ctx.bandg.set_i32(3, 3);
            ctx.bandg.set_i32(4, 4);
            ctx.bandg.set_i32(5, 1);
            ctx.bandg.set_i32(6, 2);
            ctx.bandg.set_i32(7, 3);
            ctx.bandg.set_i32(8, 4);
            ctx.bandg.set_i32(9, 1);
            ctx.bandg.set_i32(10, 2);
            ctx.bandg.set_i32(11, 3);
            ctx.bandg.set_i32(12, 4);
            ctx.bandg.set_i32(13, 1);
            ctx.bandg.set_i32(14, 2);
            ctx.bandg.set_i32(15, 3);
            ctx.bandg.set_i32(16, 4);
            let mut a_lvls1: Vec<i32> = vec![1i32; 2048];
            a_lvls1[0] = 4i32;
            a_lvls1[1] = 1i32;
            a_lvls1[2] = 2i32;
            a_lvls1[3] = 3i32;
            a_lvls1[4] = 4i32;
            a_lvls1[5] = 1i32;
            a_lvls1[6] = 2i32;
            a_lvls1[7] = 3i32;
            a_lvls1[8] = 4i32;
            a_lvls1[9] = 1i32;
            a_lvls1[10] = 2i32;
            a_lvls1[11] = 3i32;
            a_lvls1[12] = 4i32;
            a_lvls1[13] = 1i32;
            a_lvls1[14] = 2i32;
            a_lvls1[15] = 3i32;
            a_lvls1[16] = 4i32;
            a_lvls1[17] = 1i32;
            a_lvls1[18] = 2i32;
            a_lvls1[19] = 3i32;
            a_lvls1[20] = 4i32;
            a_lvls1[21] = 1i32;
            a_lvls1[22] = 2i32;
            a_lvls1[23] = 3i32;
            a_lvls1[24] = 4i32;
            a_lvls1[25] = 1i32;
            a_lvls1[26] = 2i32;
            a_lvls1[27] = 3i32;
            a_lvls1[28] = 4i32;
            a_lvls1[29] = 1i32;
            a_lvls1[30] = 2i32;
            a_lvls1[31] = 3i32;
            let mut a_lvls2: Vec<i32> = vec![1i32; 2048];
            a_lvls2[0] = 4i32;
            a_lvls2[1] = 1i32;
            a_lvls2[2] = 2i32;
            a_lvls2[3] = 3i32;
            a_lvls2[4] = 4i32;
            a_lvls2[5] = 1i32;
            a_lvls2[6] = 2i32;
            a_lvls2[7] = 3i32;
            a_lvls2[8] = 4i32;
            a_lvls2[9] = 1i32;
            a_lvls2[10] = 2i32;
            a_lvls2[11] = 3i32;
            a_lvls2[12] = 4i32;
            a_lvls2[13] = 1i32;
            a_lvls2[14] = 2i32;
            a_lvls2[15] = 3i32;
            a_lvls2[16] = 4i32;
            a_lvls2[17] = 1i32;
            a_lvls2[18] = 2i32;
            a_lvls2[19] = 3i32;
            a_lvls2[20] = 4i32;
            a_lvls2[21] = 1i32;
            a_lvls2[22] = 2i32;
            a_lvls2[23] = 3i32;
            a_lvls2[24] = 4i32;
            a_lvls2[25] = 1i32;
            a_lvls2[26] = 2i32;
            a_lvls2[27] = 3i32;
            a_lvls2[28] = 4i32;
            a_lvls2[29] = 1i32;
            a_lvls2[30] = 2i32;
            a_lvls2[31] = 3i32;
            let mut a_ccstor: Vec<i32> = vec![1i32; 2048];
            a_ccstor[0] = 4i32;
            a_ccstor[1] = 1i32;
            a_ccstor[2] = 2i32;
            a_ccstor[3] = 3i32;
            a_ccstor[4] = 4i32;
            a_ccstor[5] = 1i32;
            a_ccstor[6] = 2i32;
            a_ccstor[7] = 3i32;
            a_ccstor[8] = 4i32;
            a_ccstor[9] = 1i32;
            a_ccstor[10] = 2i32;
            a_ccstor[11] = 3i32;
            a_ccstor[12] = 4i32;
            a_ccstor[13] = 1i32;
            a_ccstor[14] = 2i32;
            a_ccstor[15] = 3i32;
            a_ccstor[16] = 4i32;
            a_ccstor[17] = 1i32;
            a_ccstor[18] = 2i32;
            a_ccstor[19] = 3i32;
            a_ccstor[20] = 4i32;
            a_ccstor[21] = 1i32;
            a_ccstor[22] = 2i32;
            a_ccstor[23] = 3i32;
            a_ccstor[24] = 4i32;
            a_ccstor[25] = 1i32;
            a_ccstor[26] = 2i32;
            a_ccstor[27] = 3i32;
            a_ccstor[28] = 4i32;
            a_ccstor[29] = 1i32;
            a_ccstor[30] = 2i32;
            a_ccstor[31] = 3i32;
            let mut a_idflt: i32 = 1i32;
            let mut a_isdir: i32 = 1i32;
            let mut a_xc: i32 = 1i32;
            let mut a_nhigh: Vec<i32> = vec![1i32; 2048];
            a_nhigh[0] = 4i32;
            a_nhigh[1] = 1i32;
            a_nhigh[2] = 2i32;
            a_nhigh[3] = 3i32;
            a_nhigh[4] = 4i32;
            a_nhigh[5] = 1i32;
            a_nhigh[6] = 2i32;
            a_nhigh[7] = 3i32;
            a_nhigh[8] = 4i32;
            a_nhigh[9] = 1i32;
            a_nhigh[10] = 2i32;
            a_nhigh[11] = 3i32;
            a_nhigh[12] = 4i32;
            a_nhigh[13] = 1i32;
            a_nhigh[14] = 2i32;
            a_nhigh[15] = 3i32;
            a_nhigh[16] = 4i32;
            a_nhigh[17] = 1i32;
            a_nhigh[18] = 2i32;
            a_nhigh[19] = 3i32;
            a_nhigh[20] = 4i32;
            a_nhigh[21] = 1i32;
            a_nhigh[22] = 2i32;
            a_nhigh[23] = 3i32;
            a_nhigh[24] = 4i32;
            a_nhigh[25] = 1i32;
            a_nhigh[26] = 2i32;
            a_nhigh[27] = 3i32;
            a_nhigh[28] = 4i32;
            a_nhigh[29] = 1i32;
            a_nhigh[30] = 2i32;
            a_nhigh[31] = 3i32;
            let mut a_nlow: Vec<i32> = vec![1i32; 2048];
            a_nlow[0] = 4i32;
            a_nlow[1] = 1i32;
            a_nlow[2] = 2i32;
            a_nlow[3] = 3i32;
            a_nlow[4] = 4i32;
            a_nlow[5] = 1i32;
            a_nlow[6] = 2i32;
            a_nlow[7] = 3i32;
            a_nlow[8] = 4i32;
            a_nlow[9] = 1i32;
            a_nlow[10] = 2i32;
            a_nlow[11] = 3i32;
            a_nlow[12] = 4i32;
            a_nlow[13] = 1i32;
            a_nlow[14] = 2i32;
            a_nlow[15] = 3i32;
            a_nlow[16] = 4i32;
            a_nlow[17] = 1i32;
            a_nlow[18] = 2i32;
            a_nlow[19] = 3i32;
            a_nlow[20] = 4i32;
            a_nlow[21] = 1i32;
            a_nlow[22] = 2i32;
            a_nlow[23] = 3i32;
            a_nlow[24] = 4i32;
            a_nlow[25] = 1i32;
            a_nlow[26] = 2i32;
            a_nlow[27] = 3i32;
            a_nlow[28] = 4i32;
            a_nlow[29] = 1i32;
            a_nlow[30] = 2i32;
            a_nlow[31] = 3i32;
            let mut a_nacum: Vec<i32> = vec![1i32; 2048];
            a_nacum[0] = 4i32;
            a_nacum[1] = 1i32;
            a_nacum[2] = 2i32;
            a_nacum[3] = 3i32;
            a_nacum[4] = 4i32;
            a_nacum[5] = 1i32;
            a_nacum[6] = 2i32;
            a_nacum[7] = 3i32;
            a_nacum[8] = 4i32;
            a_nacum[9] = 1i32;
            a_nacum[10] = 2i32;
            a_nacum[11] = 3i32;
            a_nacum[12] = 4i32;
            a_nacum[13] = 1i32;
            a_nacum[14] = 2i32;
            a_nacum[15] = 3i32;
            a_nacum[16] = 4i32;
            a_nacum[17] = 1i32;
            a_nacum[18] = 2i32;
            a_nacum[19] = 3i32;
            a_nacum[20] = 4i32;
            a_nacum[21] = 1i32;
            a_nacum[22] = 2i32;
            a_nacum[23] = 3i32;
            a_nacum[24] = 4i32;
            a_nacum[25] = 1i32;
            a_nacum[26] = 2i32;
            a_nacum[27] = 3i32;
            a_nacum[28] = 4i32;
            a_nacum[29] = 1i32;
            a_nacum[30] = 2i32;
            a_nacum[31] = 3i32;
            let mut a_size: Vec<i32> = vec![1i32; 2048];
            a_size[0] = 4i32;
            a_size[1] = 1i32;
            a_size[2] = 2i32;
            a_size[3] = 3i32;
            a_size[4] = 4i32;
            a_size[5] = 1i32;
            a_size[6] = 2i32;
            a_size[7] = 3i32;
            a_size[8] = 4i32;
            a_size[9] = 1i32;
            a_size[10] = 2i32;
            a_size[11] = 3i32;
            a_size[12] = 4i32;
            a_size[13] = 1i32;
            a_size[14] = 2i32;
            a_size[15] = 3i32;
            a_size[16] = 4i32;
            a_size[17] = 1i32;
            a_size[18] = 2i32;
            a_size[19] = 3i32;
            a_size[20] = 4i32;
            a_size[21] = 1i32;
            a_size[22] = 2i32;
            a_size[23] = 3i32;
            a_size[24] = 4i32;
            a_size[25] = 1i32;
            a_size[26] = 2i32;
            a_size[27] = 3i32;
            a_size[28] = 4i32;
            a_size[29] = 1i32;
            a_size[30] = 2i32;
            a_size[31] = 3i32;
            let mut a_stpt: Vec<i32> = vec![1i32; 2048];
            a_stpt[0] = 4i32;
            a_stpt[1] = 1i32;
            a_stpt[2] = 2i32;
            a_stpt[3] = 3i32;
            a_stpt[4] = 4i32;
            a_stpt[5] = 1i32;
            a_stpt[6] = 2i32;
            a_stpt[7] = 3i32;
            a_stpt[8] = 4i32;
            a_stpt[9] = 1i32;
            a_stpt[10] = 2i32;
            a_stpt[11] = 3i32;
            a_stpt[12] = 4i32;
            a_stpt[13] = 1i32;
            a_stpt[14] = 2i32;
            a_stpt[15] = 3i32;
            a_stpt[16] = 4i32;
            a_stpt[17] = 1i32;
            a_stpt[18] = 2i32;
            a_stpt[19] = 3i32;
            a_stpt[20] = 4i32;
            a_stpt[21] = 1i32;
            a_stpt[22] = 2i32;
            a_stpt[23] = 3i32;
            a_stpt[24] = 4i32;
            a_stpt[25] = 1i32;
            a_stpt[26] = 2i32;
            a_stpt[27] = 3i32;
            a_stpt[28] = 4i32;
            a_stpt[29] = 1i32;
            a_stpt[30] = 2i32;
            a_stpt[31] = 3i32;
            let ret_alt = piklvl(&mut ctx, &a_lvls1, &mut a_lvls2, &a_ccstor, a_idflt, &mut a_isdir, a_xc, &mut a_nhigh, &mut a_nlow, &mut a_nacum, &mut a_size, &mut a_stpt);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 2));
            out.push_str(&format!("  ALTRET({:4})={:08X}\n", 1, ret_alt as u32));
            for (idx0, &val) in a_lvls2.iter().enumerate() {
                if val == 0i32 { continue; }
                out.push_str(&format!("   LVLS2({:4})={:08X}\n", idx0 + 1, val as u32));
            }
            out.push_str(&format!("   ISDIR({:4})={:08X}\n", 1, a_isdir as u32));
            for (idx0, &val) in a_nhigh.iter().enumerate() {
                if val == 0i32 { continue; }
                out.push_str(&format!("   NHIGH({:4})={:08X}\n", idx0 + 1, val as u32));
            }
            for (idx0, &val) in a_nlow.iter().enumerate() {
                if val == 0i32 { continue; }
                out.push_str(&format!("    NLOW({:4})={:08X}\n", idx0 + 1, val as u32));
            }
            for (idx0, &val) in a_nacum.iter().enumerate() {
                if val == 0i32 { continue; }
                out.push_str(&format!("   NACUM({:4})={:08X}\n", idx0 + 1, val as u32));
            }
            for (idx0, &val) in a_size.iter().enumerate() {
                if val == 0i32 { continue; }
                out.push_str(&format!("    SIZE({:4})={:08X}\n", idx0 + 1, val as u32));
            }
            for (idx0, &val) in a_stpt.iter().enumerate() {
                if val == 0i32 { continue; }
                out.push_str(&format!("    STPT({:4})={:08X}\n", idx0 + 1, val as u32));
            }
            for w in 1..=2048i32 {
                let v = ctx.bandg.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("   BANDG({:4})={:08X}\n", w, v as u32));
                }
            }
        }
        // ---- CASE 3 ----
        {
            let mut ctx = crate::commons::Context::new();
            ctx.bandg = etch_f77_rt::WordBuf::new_filled(2048, 1);
            ctx.bandg.set_i32(1, 4);
            ctx.bandg.set_i32(2, 1);
            ctx.bandg.set_i32(3, 2);
            ctx.bandg.set_i32(4, 3);
            ctx.bandg.set_i32(5, 4);
            ctx.bandg.set_i32(6, 1);
            ctx.bandg.set_i32(7, 2);
            ctx.bandg.set_i32(8, 3);
            ctx.bandg.set_i32(9, 4);
            ctx.bandg.set_i32(10, 1);
            ctx.bandg.set_i32(11, 2);
            ctx.bandg.set_i32(12, 3);
            ctx.bandg.set_i32(13, 4);
            ctx.bandg.set_i32(14, 1);
            ctx.bandg.set_i32(15, 2);
            ctx.bandg.set_i32(16, 3);
            let mut a_lvls1: Vec<i32> = vec![1i32; 2048];
            a_lvls1[0] = 3i32;
            a_lvls1[1] = 4i32;
            a_lvls1[2] = 1i32;
            a_lvls1[3] = 2i32;
            a_lvls1[4] = 3i32;
            a_lvls1[5] = 4i32;
            a_lvls1[6] = 1i32;
            a_lvls1[7] = 2i32;
            a_lvls1[8] = 3i32;
            a_lvls1[9] = 4i32;
            a_lvls1[10] = 1i32;
            a_lvls1[11] = 2i32;
            a_lvls1[12] = 3i32;
            a_lvls1[13] = 4i32;
            a_lvls1[14] = 1i32;
            a_lvls1[15] = 2i32;
            a_lvls1[16] = 3i32;
            a_lvls1[17] = 4i32;
            a_lvls1[18] = 1i32;
            a_lvls1[19] = 2i32;
            a_lvls1[20] = 3i32;
            a_lvls1[21] = 4i32;
            a_lvls1[22] = 1i32;
            a_lvls1[23] = 2i32;
            a_lvls1[24] = 3i32;
            a_lvls1[25] = 4i32;
            a_lvls1[26] = 1i32;
            a_lvls1[27] = 2i32;
            a_lvls1[28] = 3i32;
            a_lvls1[29] = 4i32;
            a_lvls1[30] = 1i32;
            a_lvls1[31] = 2i32;
            let mut a_lvls2: Vec<i32> = vec![1i32; 2048];
            a_lvls2[0] = 3i32;
            a_lvls2[1] = 4i32;
            a_lvls2[2] = 1i32;
            a_lvls2[3] = 2i32;
            a_lvls2[4] = 3i32;
            a_lvls2[5] = 4i32;
            a_lvls2[6] = 1i32;
            a_lvls2[7] = 2i32;
            a_lvls2[8] = 3i32;
            a_lvls2[9] = 4i32;
            a_lvls2[10] = 1i32;
            a_lvls2[11] = 2i32;
            a_lvls2[12] = 3i32;
            a_lvls2[13] = 4i32;
            a_lvls2[14] = 1i32;
            a_lvls2[15] = 2i32;
            a_lvls2[16] = 3i32;
            a_lvls2[17] = 4i32;
            a_lvls2[18] = 1i32;
            a_lvls2[19] = 2i32;
            a_lvls2[20] = 3i32;
            a_lvls2[21] = 4i32;
            a_lvls2[22] = 1i32;
            a_lvls2[23] = 2i32;
            a_lvls2[24] = 3i32;
            a_lvls2[25] = 4i32;
            a_lvls2[26] = 1i32;
            a_lvls2[27] = 2i32;
            a_lvls2[28] = 3i32;
            a_lvls2[29] = 4i32;
            a_lvls2[30] = 1i32;
            a_lvls2[31] = 2i32;
            let mut a_ccstor: Vec<i32> = vec![1i32; 2048];
            a_ccstor[0] = 3i32;
            a_ccstor[1] = 4i32;
            a_ccstor[2] = 1i32;
            a_ccstor[3] = 2i32;
            a_ccstor[4] = 3i32;
            a_ccstor[5] = 4i32;
            a_ccstor[6] = 1i32;
            a_ccstor[7] = 2i32;
            a_ccstor[8] = 3i32;
            a_ccstor[9] = 4i32;
            a_ccstor[10] = 1i32;
            a_ccstor[11] = 2i32;
            a_ccstor[12] = 3i32;
            a_ccstor[13] = 4i32;
            a_ccstor[14] = 1i32;
            a_ccstor[15] = 2i32;
            a_ccstor[16] = 3i32;
            a_ccstor[17] = 4i32;
            a_ccstor[18] = 1i32;
            a_ccstor[19] = 2i32;
            a_ccstor[20] = 3i32;
            a_ccstor[21] = 4i32;
            a_ccstor[22] = 1i32;
            a_ccstor[23] = 2i32;
            a_ccstor[24] = 3i32;
            a_ccstor[25] = 4i32;
            a_ccstor[26] = 1i32;
            a_ccstor[27] = 2i32;
            a_ccstor[28] = 3i32;
            a_ccstor[29] = 4i32;
            a_ccstor[30] = 1i32;
            a_ccstor[31] = 2i32;
            let mut a_idflt: i32 = 3i32;
            let mut a_isdir: i32 = 1i32;
            let mut a_xc: i32 = 3i32;
            let mut a_nhigh: Vec<i32> = vec![1i32; 2048];
            a_nhigh[0] = 3i32;
            a_nhigh[1] = 4i32;
            a_nhigh[2] = 1i32;
            a_nhigh[3] = 2i32;
            a_nhigh[4] = 3i32;
            a_nhigh[5] = 4i32;
            a_nhigh[6] = 1i32;
            a_nhigh[7] = 2i32;
            a_nhigh[8] = 3i32;
            a_nhigh[9] = 4i32;
            a_nhigh[10] = 1i32;
            a_nhigh[11] = 2i32;
            a_nhigh[12] = 3i32;
            a_nhigh[13] = 4i32;
            a_nhigh[14] = 1i32;
            a_nhigh[15] = 2i32;
            a_nhigh[16] = 3i32;
            a_nhigh[17] = 4i32;
            a_nhigh[18] = 1i32;
            a_nhigh[19] = 2i32;
            a_nhigh[20] = 3i32;
            a_nhigh[21] = 4i32;
            a_nhigh[22] = 1i32;
            a_nhigh[23] = 2i32;
            a_nhigh[24] = 3i32;
            a_nhigh[25] = 4i32;
            a_nhigh[26] = 1i32;
            a_nhigh[27] = 2i32;
            a_nhigh[28] = 3i32;
            a_nhigh[29] = 4i32;
            a_nhigh[30] = 1i32;
            a_nhigh[31] = 2i32;
            let mut a_nlow: Vec<i32> = vec![1i32; 2048];
            a_nlow[0] = 3i32;
            a_nlow[1] = 4i32;
            a_nlow[2] = 1i32;
            a_nlow[3] = 2i32;
            a_nlow[4] = 3i32;
            a_nlow[5] = 4i32;
            a_nlow[6] = 1i32;
            a_nlow[7] = 2i32;
            a_nlow[8] = 3i32;
            a_nlow[9] = 4i32;
            a_nlow[10] = 1i32;
            a_nlow[11] = 2i32;
            a_nlow[12] = 3i32;
            a_nlow[13] = 4i32;
            a_nlow[14] = 1i32;
            a_nlow[15] = 2i32;
            a_nlow[16] = 3i32;
            a_nlow[17] = 4i32;
            a_nlow[18] = 1i32;
            a_nlow[19] = 2i32;
            a_nlow[20] = 3i32;
            a_nlow[21] = 4i32;
            a_nlow[22] = 1i32;
            a_nlow[23] = 2i32;
            a_nlow[24] = 3i32;
            a_nlow[25] = 4i32;
            a_nlow[26] = 1i32;
            a_nlow[27] = 2i32;
            a_nlow[28] = 3i32;
            a_nlow[29] = 4i32;
            a_nlow[30] = 1i32;
            a_nlow[31] = 2i32;
            let mut a_nacum: Vec<i32> = vec![1i32; 2048];
            a_nacum[0] = 3i32;
            a_nacum[1] = 4i32;
            a_nacum[2] = 1i32;
            a_nacum[3] = 2i32;
            a_nacum[4] = 3i32;
            a_nacum[5] = 4i32;
            a_nacum[6] = 1i32;
            a_nacum[7] = 2i32;
            a_nacum[8] = 3i32;
            a_nacum[9] = 4i32;
            a_nacum[10] = 1i32;
            a_nacum[11] = 2i32;
            a_nacum[12] = 3i32;
            a_nacum[13] = 4i32;
            a_nacum[14] = 1i32;
            a_nacum[15] = 2i32;
            a_nacum[16] = 3i32;
            a_nacum[17] = 4i32;
            a_nacum[18] = 1i32;
            a_nacum[19] = 2i32;
            a_nacum[20] = 3i32;
            a_nacum[21] = 4i32;
            a_nacum[22] = 1i32;
            a_nacum[23] = 2i32;
            a_nacum[24] = 3i32;
            a_nacum[25] = 4i32;
            a_nacum[26] = 1i32;
            a_nacum[27] = 2i32;
            a_nacum[28] = 3i32;
            a_nacum[29] = 4i32;
            a_nacum[30] = 1i32;
            a_nacum[31] = 2i32;
            let mut a_size: Vec<i32> = vec![1i32; 2048];
            a_size[0] = 3i32;
            a_size[1] = 4i32;
            a_size[2] = 1i32;
            a_size[3] = 2i32;
            a_size[4] = 3i32;
            a_size[5] = 4i32;
            a_size[6] = 1i32;
            a_size[7] = 2i32;
            a_size[8] = 3i32;
            a_size[9] = 4i32;
            a_size[10] = 1i32;
            a_size[11] = 2i32;
            a_size[12] = 3i32;
            a_size[13] = 4i32;
            a_size[14] = 1i32;
            a_size[15] = 2i32;
            a_size[16] = 3i32;
            a_size[17] = 4i32;
            a_size[18] = 1i32;
            a_size[19] = 2i32;
            a_size[20] = 3i32;
            a_size[21] = 4i32;
            a_size[22] = 1i32;
            a_size[23] = 2i32;
            a_size[24] = 3i32;
            a_size[25] = 4i32;
            a_size[26] = 1i32;
            a_size[27] = 2i32;
            a_size[28] = 3i32;
            a_size[29] = 4i32;
            a_size[30] = 1i32;
            a_size[31] = 2i32;
            let mut a_stpt: Vec<i32> = vec![1i32; 2048];
            a_stpt[0] = 3i32;
            a_stpt[1] = 4i32;
            a_stpt[2] = 1i32;
            a_stpt[3] = 2i32;
            a_stpt[4] = 3i32;
            a_stpt[5] = 4i32;
            a_stpt[6] = 1i32;
            a_stpt[7] = 2i32;
            a_stpt[8] = 3i32;
            a_stpt[9] = 4i32;
            a_stpt[10] = 1i32;
            a_stpt[11] = 2i32;
            a_stpt[12] = 3i32;
            a_stpt[13] = 4i32;
            a_stpt[14] = 1i32;
            a_stpt[15] = 2i32;
            a_stpt[16] = 3i32;
            a_stpt[17] = 4i32;
            a_stpt[18] = 1i32;
            a_stpt[19] = 2i32;
            a_stpt[20] = 3i32;
            a_stpt[21] = 4i32;
            a_stpt[22] = 1i32;
            a_stpt[23] = 2i32;
            a_stpt[24] = 3i32;
            a_stpt[25] = 4i32;
            a_stpt[26] = 1i32;
            a_stpt[27] = 2i32;
            a_stpt[28] = 3i32;
            a_stpt[29] = 4i32;
            a_stpt[30] = 1i32;
            a_stpt[31] = 2i32;
            let ret_alt = piklvl(&mut ctx, &a_lvls1, &mut a_lvls2, &a_ccstor, a_idflt, &mut a_isdir, a_xc, &mut a_nhigh, &mut a_nlow, &mut a_nacum, &mut a_size, &mut a_stpt);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 3));
            out.push_str(&format!("  ALTRET({:4})={:08X}\n", 1, ret_alt as u32));
            for (idx0, &val) in a_lvls2.iter().enumerate() {
                if val == 0i32 { continue; }
                out.push_str(&format!("   LVLS2({:4})={:08X}\n", idx0 + 1, val as u32));
            }
            out.push_str(&format!("   ISDIR({:4})={:08X}\n", 1, a_isdir as u32));
            for (idx0, &val) in a_nhigh.iter().enumerate() {
                if val == 0i32 { continue; }
                out.push_str(&format!("   NHIGH({:4})={:08X}\n", idx0 + 1, val as u32));
            }
            for (idx0, &val) in a_nlow.iter().enumerate() {
                if val == 0i32 { continue; }
                out.push_str(&format!("    NLOW({:4})={:08X}\n", idx0 + 1, val as u32));
            }
            for (idx0, &val) in a_nacum.iter().enumerate() {
                if val == 0i32 { continue; }
                out.push_str(&format!("   NACUM({:4})={:08X}\n", idx0 + 1, val as u32));
            }
            for (idx0, &val) in a_size.iter().enumerate() {
                if val == 0i32 { continue; }
                out.push_str(&format!("    SIZE({:4})={:08X}\n", idx0 + 1, val as u32));
            }
            for (idx0, &val) in a_stpt.iter().enumerate() {
                if val == 0i32 { continue; }
                out.push_str(&format!("    STPT({:4})={:08X}\n", idx0 + 1, val as u32));
            }
            for w in 1..=2048i32 {
                let v = ctx.bandg.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("   BANDG({:4})={:08X}\n", w, v as u32));
                }
            }
        }
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/piklvl.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
