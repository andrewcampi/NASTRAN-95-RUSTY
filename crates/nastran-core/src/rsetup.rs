//! Port of `vendor/nastran95/mis/rsetup.f` (`SUBROUTINE RSETUP`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

#[allow(unused_mut, unused_variables, unused_assignments, clippy::all)]
/// Port of Fortran `SUBROUTINE RSETUP`.
pub fn rsetup(ctx: &mut crate::commons::Context, lvl: &mut [i32], lvls1: &[i32], lvls2: &mut [i32], nacum: &mut [i32], idim: i32) {
    let mut i: i32 = 0i32;
    let mut itemp: i32 = 0i32;
    let mut __do_end_5: i32 = 0;
    let mut __do_step_5: i32 = 1;
    let mut __label: i32 = 0;
    'dispatch: loop {
        match __label {
            0 => {
                // IDIM=NUMBER OF LEVELS IN A GIVEN COMPONENT.
                // NACUM IS DIMENSIONED TO IDIM IN SIZE
                // DIMENSION EXCEEDED  . . .  STOP JOB.
                if ctx.bandg.get_i32(2) <= idim {
                    __label = 20;
                    continue 'dispatch;
                }
                ctx.bandb.set_i32(4, -3);
                return;
            }
            20 => {
                i = 1;
                let __do_end_24 = ctx.bandg.get_i32(2);
                let __do_step_24 = 1;
                while (__do_step_24 > 0 && i <= __do_end_24) || (__do_step_24 < 0 && i >= __do_end_24) {
                    nacum[etch_f77_rt::f_idx(i)] = 0;
                    i = i + __do_step_24;
                }
                i = 1;
                __do_end_5 = ctx.bandg.get_i32(1);
                __do_step_5 = 1;
                if (__do_step_5 > 0 && i <= __do_end_5) || (__do_step_5 < 0 && i >= __do_end_5) {
                    __label = 1000005;
                } else {
                    __label = 2000005;
                }
            }
            1000005 => {
                lvl[etch_f77_rt::f_idx(i)] = 1;
                lvls2[etch_f77_rt::f_idx(i)] = ctx.bandg.get_i32(2)+1-lvls2[etch_f77_rt::f_idx(i)];
                itemp = lvls2[etch_f77_rt::f_idx(i)];
                if itemp > ctx.bandg.get_i32(2) {
                    __label = 140;
                    continue 'dispatch;
                }
                if itemp != lvls1[etch_f77_rt::f_idx(i)] {
                    __label = 100;
                    continue 'dispatch;
                }
                nacum[etch_f77_rt::f_idx(itemp)] = nacum[etch_f77_rt::f_idx(itemp)]+1;
                __label = 140;
                continue 'dispatch;
            }
            100 => {
                lvl[etch_f77_rt::f_idx(i)] = 0;
                __label = 140;
            }
            140 => {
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
    fn rsetup_matches_gfortran_oracle_bit_exact() {
        let mut out = String::new();
        // ---- CASE 1 ----
        {
            let mut ctx = crate::commons::Context::new();
            ctx.bandb = etch_f77_rt::WordBuf::new(2048);
            ctx.bandb.set_i32(1, 1);
            ctx.bandb.set_i32(2, 2);
            ctx.bandb.set_i32(3, 3);
            ctx.bandb.set_i32(4, 4);
            ctx.bandb.set_i32(5, 5);
            ctx.bandb.set_i32(6, 6);
            ctx.bandb.set_i32(7, 0);
            ctx.bandb.set_i32(8, 1);
            ctx.bandb.set_i32(9, 2);
            ctx.bandb.set_i32(10, 3);
            ctx.bandb.set_i32(11, 4);
            ctx.bandb.set_i32(12, 5);
            ctx.bandb.set_i32(13, 6);
            ctx.bandb.set_i32(14, 0);
            ctx.bandb.set_i32(15, 1);
            ctx.bandb.set_i32(16, 2);
            ctx.bandg = etch_f77_rt::WordBuf::new(2048);
            ctx.bandg.set_i32(1, 1);
            ctx.bandg.set_i32(2, 2);
            ctx.bandg.set_i32(3, 3);
            ctx.bandg.set_i32(4, 4);
            ctx.bandg.set_i32(5, 5);
            ctx.bandg.set_i32(6, 6);
            ctx.bandg.set_i32(7, 0);
            ctx.bandg.set_i32(8, 1);
            ctx.bandg.set_i32(9, 2);
            ctx.bandg.set_i32(10, 3);
            ctx.bandg.set_i32(11, 4);
            ctx.bandg.set_i32(12, 5);
            ctx.bandg.set_i32(13, 6);
            ctx.bandg.set_i32(14, 0);
            ctx.bandg.set_i32(15, 1);
            ctx.bandg.set_i32(16, 2);
            let mut a_lvl: Vec<i32> = vec![0i32; 2048];
            a_lvl[0] = 8i32;
            a_lvl[1] = 11i32;
            a_lvl[2] = 10i32;
            a_lvl[3] = -4i32;
            a_lvl[4] = 0i32;
            a_lvl[5] = 9i32;
            a_lvl[6] = 6i32;
            a_lvl[7] = -5i32;
            a_lvl[8] = 20i32;
            a_lvl[9] = 10i32;
            a_lvl[10] = 19i32;
            a_lvl[11] = 17i32;
            a_lvl[12] = 8i32;
            a_lvl[13] = 0i32;
            a_lvl[14] = -8i32;
            a_lvl[15] = 3i32;
            a_lvl[16] = 11i32;
            a_lvl[17] = -9i32;
            a_lvl[18] = -1i32;
            a_lvl[19] = 2i32;
            a_lvl[20] = -7i32;
            a_lvl[21] = -2i32;
            a_lvl[22] = 20i32;
            a_lvl[23] = 10i32;
            a_lvl[24] = 8i32;
            a_lvl[25] = 10i32;
            a_lvl[26] = -7i32;
            a_lvl[27] = 2i32;
            a_lvl[28] = -10i32;
            a_lvl[29] = 5i32;
            a_lvl[30] = 13i32;
            a_lvl[31] = 4i32;
            let mut a_lvls1: Vec<i32> = vec![0i32; 2048];
            a_lvls1[0] = 0i32;
            a_lvls1[1] = 10i32;
            a_lvls1[2] = 9i32;
            a_lvls1[3] = 3i32;
            a_lvls1[4] = 17i32;
            a_lvls1[5] = 1i32;
            a_lvls1[6] = -10i32;
            a_lvls1[7] = -10i32;
            a_lvls1[8] = 4i32;
            a_lvls1[9] = 2i32;
            a_lvls1[10] = 8i32;
            a_lvls1[11] = 6i32;
            a_lvls1[12] = -9i32;
            a_lvls1[13] = -2i32;
            a_lvls1[14] = -5i32;
            a_lvls1[15] = 20i32;
            a_lvls1[16] = 9i32;
            a_lvls1[17] = 3i32;
            a_lvls1[18] = 13i32;
            a_lvls1[19] = 1i32;
            a_lvls1[20] = -6i32;
            a_lvls1[21] = -1i32;
            a_lvls1[22] = 7i32;
            a_lvls1[23] = 13i32;
            a_lvls1[24] = 0i32;
            a_lvls1[25] = 16i32;
            a_lvls1[26] = 12i32;
            a_lvls1[27] = 15i32;
            a_lvls1[28] = 4i32;
            a_lvls1[29] = -5i32;
            a_lvls1[30] = -10i32;
            a_lvls1[31] = -10i32;
            let mut a_lvls2: Vec<i32> = vec![0i32; 2048];
            a_lvls2[0] = 12i32;
            a_lvls2[1] = 4i32;
            a_lvls2[2] = 12i32;
            a_lvls2[3] = 14i32;
            a_lvls2[4] = 9i32;
            a_lvls2[5] = -6i32;
            a_lvls2[6] = 17i32;
            a_lvls2[7] = 3i32;
            a_lvls2[8] = 18i32;
            a_lvls2[9] = 12i32;
            a_lvls2[10] = -2i32;
            a_lvls2[11] = 13i32;
            a_lvls2[12] = 20i32;
            a_lvls2[13] = -7i32;
            a_lvls2[14] = -5i32;
            a_lvls2[15] = 0i32;
            a_lvls2[16] = 7i32;
            a_lvls2[17] = -3i32;
            a_lvls2[18] = 1i32;
            a_lvls2[19] = 15i32;
            a_lvls2[20] = -7i32;
            a_lvls2[21] = 2i32;
            a_lvls2[22] = -5i32;
            a_lvls2[23] = 19i32;
            a_lvls2[24] = 8i32;
            a_lvls2[25] = -1i32;
            a_lvls2[26] = 1i32;
            a_lvls2[27] = 7i32;
            a_lvls2[28] = 5i32;
            a_lvls2[29] = -1i32;
            a_lvls2[30] = -1i32;
            a_lvls2[31] = 6i32;
            let mut a_nacum: Vec<i32> = vec![0i32; 2048];
            a_nacum[0] = -7i32;
            a_nacum[1] = -5i32;
            a_nacum[2] = 14i32;
            a_nacum[3] = 11i32;
            a_nacum[4] = 10i32;
            a_nacum[5] = 5i32;
            a_nacum[6] = 18i32;
            a_nacum[7] = -1i32;
            a_nacum[8] = 4i32;
            a_nacum[9] = 8i32;
            a_nacum[10] = -6i32;
            a_nacum[11] = -7i32;
            a_nacum[12] = 10i32;
            a_nacum[13] = 8i32;
            a_nacum[14] = 1i32;
            a_nacum[15] = 11i32;
            a_nacum[16] = 20i32;
            a_nacum[17] = 14i32;
            a_nacum[18] = 1i32;
            a_nacum[19] = -6i32;
            a_nacum[20] = -3i32;
            a_nacum[21] = 19i32;
            a_nacum[22] = 10i32;
            a_nacum[23] = -6i32;
            a_nacum[24] = -3i32;
            a_nacum[25] = 7i32;
            a_nacum[26] = 1i32;
            a_nacum[27] = 3i32;
            a_nacum[28] = -6i32;
            a_nacum[29] = 20i32;
            a_nacum[30] = 10i32;
            a_nacum[31] = 16i32;
            let mut a_idim: i32 = 2i32;
            rsetup(&mut ctx, &mut a_lvl, &a_lvls1, &mut a_lvls2, &mut a_nacum, a_idim);
            out.push_str(&format!("CASE {:2}\n", 1));
            for (idx0, &val) in a_lvl.iter().enumerate() {
                if val == 0i32 { continue; }
                out.push_str(&format!("     LVL({:4})={:08X}\n", idx0 + 1, val as u32));
            }
            for (idx0, &val) in a_lvls2.iter().enumerate() {
                if val == 0i32 { continue; }
                out.push_str(&format!("   LVLS2({:4})={:08X}\n", idx0 + 1, val as u32));
            }
            for (idx0, &val) in a_nacum.iter().enumerate() {
                if val == 0i32 { continue; }
                out.push_str(&format!("   NACUM({:4})={:08X}\n", idx0 + 1, val as u32));
            }
            for w in 1..=2048i32 {
                let v = ctx.bandb.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("   BANDB({:4})={:08X}\n", w, v as u32));
                }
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
            ctx.bandb = etch_f77_rt::WordBuf::new(2048);
            ctx.bandb.set_i32(1, 4);
            ctx.bandb.set_i32(2, 5);
            ctx.bandb.set_i32(3, 6);
            ctx.bandb.set_i32(4, 0);
            ctx.bandb.set_i32(5, 1);
            ctx.bandb.set_i32(6, 2);
            ctx.bandb.set_i32(7, 3);
            ctx.bandb.set_i32(8, 4);
            ctx.bandb.set_i32(9, 5);
            ctx.bandb.set_i32(10, 6);
            ctx.bandb.set_i32(11, 0);
            ctx.bandb.set_i32(12, 1);
            ctx.bandb.set_i32(13, 2);
            ctx.bandb.set_i32(14, 3);
            ctx.bandb.set_i32(15, 4);
            ctx.bandb.set_i32(16, 5);
            ctx.bandg = etch_f77_rt::WordBuf::new(2048);
            ctx.bandg.set_i32(1, 4);
            ctx.bandg.set_i32(2, 5);
            ctx.bandg.set_i32(3, 6);
            ctx.bandg.set_i32(4, 0);
            ctx.bandg.set_i32(5, 1);
            ctx.bandg.set_i32(6, 2);
            ctx.bandg.set_i32(7, 3);
            ctx.bandg.set_i32(8, 4);
            ctx.bandg.set_i32(9, 5);
            ctx.bandg.set_i32(10, 6);
            ctx.bandg.set_i32(11, 0);
            ctx.bandg.set_i32(12, 1);
            ctx.bandg.set_i32(13, 2);
            ctx.bandg.set_i32(14, 3);
            ctx.bandg.set_i32(15, 4);
            ctx.bandg.set_i32(16, 5);
            let mut a_lvl: Vec<i32> = vec![0i32; 2048];
            a_lvl[0] = 5i32;
            a_lvl[1] = 16i32;
            a_lvl[2] = 11i32;
            a_lvl[3] = -3i32;
            a_lvl[4] = -1i32;
            a_lvl[5] = 14i32;
            a_lvl[6] = -5i32;
            a_lvl[7] = 16i32;
            a_lvl[8] = 7i32;
            a_lvl[9] = 10i32;
            a_lvl[10] = 8i32;
            a_lvl[11] = -6i32;
            a_lvl[12] = 8i32;
            a_lvl[13] = -8i32;
            a_lvl[14] = 1i32;
            a_lvl[15] = 19i32;
            a_lvl[16] = -10i32;
            a_lvl[17] = 4i32;
            a_lvl[18] = 18i32;
            a_lvl[19] = 14i32;
            a_lvl[20] = 4i32;
            a_lvl[21] = 6i32;
            a_lvl[22] = 11i32;
            a_lvl[23] = -4i32;
            a_lvl[24] = -4i32;
            a_lvl[25] = -7i32;
            a_lvl[26] = -4i32;
            a_lvl[27] = 1i32;
            a_lvl[28] = -2i32;
            a_lvl[29] = -2i32;
            a_lvl[30] = 5i32;
            a_lvl[31] = -5i32;
            let mut a_lvls1: Vec<i32> = vec![0i32; 2048];
            a_lvls1[0] = 2i32;
            a_lvls1[1] = 5i32;
            a_lvls1[2] = 10i32;
            a_lvls1[3] = 10i32;
            a_lvls1[4] = -9i32;
            a_lvls1[5] = -8i32;
            a_lvls1[6] = -9i32;
            a_lvls1[7] = -4i32;
            a_lvls1[8] = 15i32;
            a_lvls1[9] = 14i32;
            a_lvls1[10] = 4i32;
            a_lvls1[11] = -7i32;
            a_lvls1[12] = -4i32;
            a_lvls1[13] = 7i32;
            a_lvls1[14] = -9i32;
            a_lvls1[15] = 14i32;
            a_lvls1[16] = 4i32;
            a_lvls1[17] = 18i32;
            a_lvls1[18] = -5i32;
            a_lvls1[19] = 9i32;
            a_lvls1[20] = 0i32;
            a_lvls1[21] = -2i32;
            a_lvls1[22] = 7i32;
            a_lvls1[23] = -1i32;
            a_lvls1[24] = 12i32;
            a_lvls1[25] = -4i32;
            a_lvls1[26] = 12i32;
            a_lvls1[27] = 1i32;
            a_lvls1[28] = -6i32;
            a_lvls1[29] = 12i32;
            a_lvls1[30] = -8i32;
            a_lvls1[31] = 13i32;
            let mut a_lvls2: Vec<i32> = vec![0i32; 2048];
            a_lvls2[0] = -7i32;
            a_lvls2[1] = -1i32;
            a_lvls2[2] = 10i32;
            a_lvls2[3] = 19i32;
            a_lvls2[4] = 20i32;
            a_lvls2[5] = 7i32;
            a_lvls2[6] = 8i32;
            a_lvls2[7] = 7i32;
            a_lvls2[8] = 11i32;
            a_lvls2[9] = 5i32;
            a_lvls2[10] = -2i32;
            a_lvls2[11] = 8i32;
            a_lvls2[12] = -6i32;
            a_lvls2[13] = -7i32;
            a_lvls2[14] = 18i32;
            a_lvls2[15] = 9i32;
            a_lvls2[16] = -2i32;
            a_lvls2[17] = -4i32;
            a_lvls2[18] = 3i32;
            a_lvls2[19] = -9i32;
            a_lvls2[20] = -4i32;
            a_lvls2[21] = -1i32;
            a_lvls2[22] = -10i32;
            a_lvls2[23] = 6i32;
            a_lvls2[24] = -3i32;
            a_lvls2[25] = 12i32;
            a_lvls2[26] = -8i32;
            a_lvls2[27] = 16i32;
            a_lvls2[28] = -8i32;
            a_lvls2[29] = 12i32;
            a_lvls2[30] = -7i32;
            a_lvls2[31] = -8i32;
            let mut a_nacum: Vec<i32> = vec![0i32; 2048];
            a_nacum[0] = -6i32;
            a_nacum[1] = 18i32;
            a_nacum[2] = 6i32;
            a_nacum[3] = 7i32;
            a_nacum[4] = 19i32;
            a_nacum[5] = -2i32;
            a_nacum[6] = -2i32;
            a_nacum[7] = -2i32;
            a_nacum[8] = 19i32;
            a_nacum[9] = 12i32;
            a_nacum[10] = 13i32;
            a_nacum[11] = -5i32;
            a_nacum[12] = 1i32;
            a_nacum[13] = -3i32;
            a_nacum[14] = 15i32;
            a_nacum[15] = 17i32;
            a_nacum[16] = -1i32;
            a_nacum[17] = -8i32;
            a_nacum[18] = -7i32;
            a_nacum[19] = 1i32;
            a_nacum[20] = 14i32;
            a_nacum[21] = 19i32;
            a_nacum[22] = 5i32;
            a_nacum[23] = 1i32;
            a_nacum[24] = 10i32;
            a_nacum[25] = 3i32;
            a_nacum[26] = 3i32;
            a_nacum[27] = 1i32;
            a_nacum[28] = -1i32;
            a_nacum[29] = 8i32;
            a_nacum[30] = 15i32;
            a_nacum[31] = -10i32;
            let mut a_idim: i32 = 1i32;
            rsetup(&mut ctx, &mut a_lvl, &a_lvls1, &mut a_lvls2, &mut a_nacum, a_idim);
            out.push_str(&format!("CASE {:2}\n", 2));
            for (idx0, &val) in a_lvl.iter().enumerate() {
                if val == 0i32 { continue; }
                out.push_str(&format!("     LVL({:4})={:08X}\n", idx0 + 1, val as u32));
            }
            for (idx0, &val) in a_lvls2.iter().enumerate() {
                if val == 0i32 { continue; }
                out.push_str(&format!("   LVLS2({:4})={:08X}\n", idx0 + 1, val as u32));
            }
            for (idx0, &val) in a_nacum.iter().enumerate() {
                if val == 0i32 { continue; }
                out.push_str(&format!("   NACUM({:4})={:08X}\n", idx0 + 1, val as u32));
            }
            for w in 1..=2048i32 {
                let v = ctx.bandb.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("   BANDB({:4})={:08X}\n", w, v as u32));
                }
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
            ctx.bandb = etch_f77_rt::WordBuf::new(2048);
            ctx.bandb.set_i32(1, 0);
            ctx.bandb.set_i32(2, 1);
            ctx.bandb.set_i32(3, 2);
            ctx.bandb.set_i32(4, 3);
            ctx.bandb.set_i32(5, 4);
            ctx.bandb.set_i32(6, 5);
            ctx.bandb.set_i32(7, 6);
            ctx.bandb.set_i32(8, 0);
            ctx.bandb.set_i32(9, 1);
            ctx.bandb.set_i32(10, 2);
            ctx.bandb.set_i32(11, 3);
            ctx.bandb.set_i32(12, 4);
            ctx.bandb.set_i32(13, 5);
            ctx.bandb.set_i32(14, 6);
            ctx.bandb.set_i32(15, 0);
            ctx.bandb.set_i32(16, 1);
            ctx.bandg = etch_f77_rt::WordBuf::new(2048);
            ctx.bandg.set_i32(1, 0);
            ctx.bandg.set_i32(2, 1);
            ctx.bandg.set_i32(3, 2);
            ctx.bandg.set_i32(4, 3);
            ctx.bandg.set_i32(5, 4);
            ctx.bandg.set_i32(6, 5);
            ctx.bandg.set_i32(7, 6);
            ctx.bandg.set_i32(8, 0);
            ctx.bandg.set_i32(9, 1);
            ctx.bandg.set_i32(10, 2);
            ctx.bandg.set_i32(11, 3);
            ctx.bandg.set_i32(12, 4);
            ctx.bandg.set_i32(13, 5);
            ctx.bandg.set_i32(14, 6);
            ctx.bandg.set_i32(15, 0);
            ctx.bandg.set_i32(16, 1);
            let mut a_lvl: Vec<i32> = vec![0i32; 2048];
            a_lvl[0] = 19i32;
            a_lvl[1] = 10i32;
            a_lvl[2] = 5i32;
            a_lvl[3] = -7i32;
            a_lvl[4] = 16i32;
            a_lvl[5] = 16i32;
            a_lvl[6] = -1i32;
            a_lvl[7] = 11i32;
            a_lvl[8] = -3i32;
            a_lvl[9] = 20i32;
            a_lvl[10] = 11i32;
            a_lvl[11] = -5i32;
            a_lvl[12] = -8i32;
            a_lvl[13] = 10i32;
            a_lvl[14] = 8i32;
            a_lvl[15] = 2i32;
            a_lvl[16] = -9i32;
            a_lvl[17] = -10i32;
            a_lvl[18] = -2i32;
            a_lvl[19] = 17i32;
            a_lvl[20] = 12i32;
            a_lvl[21] = 4i32;
            a_lvl[22] = 16i32;
            a_lvl[23] = 17i32;
            a_lvl[24] = 6i32;
            a_lvl[25] = 7i32;
            a_lvl[26] = 14i32;
            a_lvl[27] = -7i32;
            a_lvl[28] = -7i32;
            a_lvl[29] = -3i32;
            a_lvl[30] = 15i32;
            a_lvl[31] = -6i32;
            let mut a_lvls1: Vec<i32> = vec![0i32; 2048];
            a_lvls1[0] = -10i32;
            a_lvls1[1] = -6i32;
            a_lvls1[2] = 3i32;
            a_lvls1[3] = -4i32;
            a_lvls1[4] = 12i32;
            a_lvls1[5] = -2i32;
            a_lvls1[6] = -1i32;
            a_lvls1[7] = 10i32;
            a_lvls1[8] = -1i32;
            a_lvls1[9] = 8i32;
            a_lvls1[10] = 5i32;
            a_lvls1[11] = 13i32;
            a_lvls1[12] = 4i32;
            a_lvls1[13] = -7i32;
            a_lvls1[14] = -5i32;
            a_lvls1[15] = -3i32;
            a_lvls1[16] = -1i32;
            a_lvls1[17] = -3i32;
            a_lvls1[18] = 7i32;
            a_lvls1[19] = 10i32;
            a_lvls1[20] = 0i32;
            a_lvls1[21] = -7i32;
            a_lvls1[22] = 20i32;
            a_lvls1[23] = 17i32;
            a_lvls1[24] = -2i32;
            a_lvls1[25] = 9i32;
            a_lvls1[26] = -5i32;
            a_lvls1[27] = 3i32;
            a_lvls1[28] = 9i32;
            a_lvls1[29] = 11i32;
            a_lvls1[30] = 14i32;
            a_lvls1[31] = 17i32;
            let mut a_lvls2: Vec<i32> = vec![0i32; 2048];
            a_lvls2[0] = 15i32;
            a_lvls2[1] = 20i32;
            a_lvls2[2] = 5i32;
            a_lvls2[3] = -6i32;
            a_lvls2[4] = 11i32;
            a_lvls2[5] = -7i32;
            a_lvls2[6] = 14i32;
            a_lvls2[7] = -1i32;
            a_lvls2[8] = 20i32;
            a_lvls2[9] = 11i32;
            a_lvls2[10] = -10i32;
            a_lvls2[11] = 19i32;
            a_lvls2[12] = 8i32;
            a_lvls2[13] = -7i32;
            a_lvls2[14] = -9i32;
            a_lvls2[15] = -10i32;
            a_lvls2[16] = 1i32;
            a_lvls2[17] = 8i32;
            a_lvls2[18] = 15i32;
            a_lvls2[19] = -10i32;
            a_lvls2[20] = 6i32;
            a_lvls2[21] = 1i32;
            a_lvls2[22] = -10i32;
            a_lvls2[23] = -10i32;
            a_lvls2[24] = -2i32;
            a_lvls2[25] = -4i32;
            a_lvls2[26] = 15i32;
            a_lvls2[27] = 3i32;
            a_lvls2[28] = -6i32;
            a_lvls2[29] = -8i32;
            a_lvls2[30] = -4i32;
            a_lvls2[31] = 0i32;
            let mut a_nacum: Vec<i32> = vec![0i32; 2048];
            a_nacum[0] = 17i32;
            a_nacum[1] = 19i32;
            a_nacum[2] = -7i32;
            a_nacum[3] = -8i32;
            a_nacum[4] = 18i32;
            a_nacum[5] = 3i32;
            a_nacum[6] = 2i32;
            a_nacum[7] = -2i32;
            a_nacum[8] = 2i32;
            a_nacum[9] = 15i32;
            a_nacum[10] = 13i32;
            a_nacum[11] = 13i32;
            a_nacum[12] = -3i32;
            a_nacum[13] = 6i32;
            a_nacum[14] = -4i32;
            a_nacum[15] = 1i32;
            a_nacum[16] = -2i32;
            a_nacum[17] = -1i32;
            a_nacum[18] = 10i32;
            a_nacum[19] = 0i32;
            a_nacum[20] = 3i32;
            a_nacum[21] = -7i32;
            a_nacum[22] = 1i32;
            a_nacum[23] = 10i32;
            a_nacum[24] = 19i32;
            a_nacum[25] = -6i32;
            a_nacum[26] = -7i32;
            a_nacum[27] = 6i32;
            a_nacum[28] = 5i32;
            a_nacum[29] = 4i32;
            a_nacum[30] = -5i32;
            a_nacum[31] = 18i32;
            let mut a_idim: i32 = 3i32;
            rsetup(&mut ctx, &mut a_lvl, &a_lvls1, &mut a_lvls2, &mut a_nacum, a_idim);
            out.push_str(&format!("CASE {:2}\n", 3));
            for (idx0, &val) in a_lvl.iter().enumerate() {
                if val == 0i32 { continue; }
                out.push_str(&format!("     LVL({:4})={:08X}\n", idx0 + 1, val as u32));
            }
            for (idx0, &val) in a_lvls2.iter().enumerate() {
                if val == 0i32 { continue; }
                out.push_str(&format!("   LVLS2({:4})={:08X}\n", idx0 + 1, val as u32));
            }
            for (idx0, &val) in a_nacum.iter().enumerate() {
                if val == 0i32 { continue; }
                out.push_str(&format!("   NACUM({:4})={:08X}\n", idx0 + 1, val as u32));
            }
            for w in 1..=2048i32 {
                let v = ctx.bandb.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("   BANDB({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.bandg.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("   BANDG({:4})={:08X}\n", w, v as u32));
                }
            }
        }
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/rsetup.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
