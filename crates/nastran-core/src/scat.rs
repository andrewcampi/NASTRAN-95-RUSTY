//! Port of `vendor/nastran95/mis/scat.f` (`SUBROUTINE SCAT`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

#[allow(unused_mut, unused_variables, unused_assignments, unused_parens, clippy::all)]
/// Port of Fortran `SUBROUTINE SCAT`.
pub fn scat(ctx: &mut crate::commons::Context, kg: &mut [i32], ncon: i32, inv: &mut [i32], ii3: i32, norig: &mut [i32]) {
    let mut i: i32 = 0i32;
    let mut loc: i32 = 0i32;
    let mut nold: i32 = 0i32;
    let mut __do_end_1: i32 = 0;
    let mut __do_step_1: i32 = 1;
    let mut __label: i32 = 0;
    'dispatch: loop {
        match __label {
            0 => {
                if ncon < 1 {
                    return;
                }
                i = 1;
                __do_end_1 = ncon;
                __do_step_1 = 1;
                if (__do_step_1 > 0 && i <= __do_end_1) || (__do_step_1 < 0 && i >= __do_end_1) {
                    __label = 1000001;
                } else {
                    __label = 2000001;
                }
            }
            1000001 => {
                nold = kg[etch_f77_rt::f_idx(i)];
                if nold == 0 {
                    __label = 50;
                    continue 'dispatch;
                }
                loc = nold - 1;
                __label = 20;
            }
            20 => {
                loc = etch_f77_rt::f_mod_i32(loc, ctx.bands.get_i32(7)) + 1;
                if inv[etch_f77_rt::f_idx2(loc, 1, ii3)] != 0 {
                    __label = 30;
                    continue 'dispatch;
                }
                inv[etch_f77_rt::f_idx2(loc, 1, ii3)] = nold;
                { let __val = ctx.bands.get_i32(1) + 1; ctx.bands.set_i32(1, __val); }
                if ctx.bands.get_i32(1) > ctx.bands.get_i32(5) {
                    __label = 60;
                    continue 'dispatch;
                }
                norig[etch_f77_rt::f_idx(ctx.bands.get_i32(1))] = nold;
                inv[etch_f77_rt::f_idx2(loc, 2, ii3)] = ctx.bands.get_i32(1);
                __label = 40;
                continue 'dispatch;
            }
            30 => {
                if inv[etch_f77_rt::f_idx2(loc, 1, ii3)] != nold {
                    __label = 20;
                    continue 'dispatch;
                }
                __label = 40;
            }
            40 => {
                kg[etch_f77_rt::f_idx(i)] = inv[etch_f77_rt::f_idx2(loc, 2, ii3)];
                __label = 50;
            }
            50 => {
                i = i + __do_step_1;
                if (__do_step_1 > 0 && i <= __do_end_1) || (__do_step_1 < 0 && i >= __do_end_1) {
                    __label = 1000001;
                    continue 'dispatch;
                }
                __label = 2000001;
            }
            2000001 => {
                return;
            }
            60 => {
                ctx.bandb.set_i32(4, -1);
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
    fn scat_matches_gfortran_oracle_bit_exact() {
        let mut out = String::new();
        // ---- CASE 1 ----
        {
            let mut ctx = crate::commons::Context::new();
            ctx.bandb = etch_f77_rt::WordBuf::new(2048);
            ctx.bandb.set_i32(1, 2);
            ctx.bandb.set_i32(2, 3);
            ctx.bandb.set_i32(3, 4);
            ctx.bandb.set_i32(4, 1);
            ctx.bandb.set_i32(5, 2);
            ctx.bandb.set_i32(6, 3);
            ctx.bandb.set_i32(7, 4);
            ctx.bandb.set_i32(8, 1);
            ctx.bandb.set_i32(9, 2);
            ctx.bandb.set_i32(10, 3);
            ctx.bandb.set_i32(11, 4);
            ctx.bandb.set_i32(12, 1);
            ctx.bandb.set_i32(13, 2);
            ctx.bandb.set_i32(14, 3);
            ctx.bandb.set_i32(15, 4);
            ctx.bandb.set_i32(16, 1);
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
            let mut a_kg: Vec<i32> = vec![0i32; 2048];
            a_kg[0] = 1i32;
            a_kg[1] = 2i32;
            a_kg[2] = 3i32;
            a_kg[3] = 4i32;
            a_kg[4] = 1i32;
            a_kg[5] = 2i32;
            a_kg[6] = 3i32;
            a_kg[7] = 4i32;
            a_kg[8] = 1i32;
            a_kg[9] = 2i32;
            a_kg[10] = 3i32;
            a_kg[11] = 4i32;
            a_kg[12] = 1i32;
            a_kg[13] = 2i32;
            a_kg[14] = 3i32;
            a_kg[15] = 4i32;
            a_kg[16] = 1i32;
            a_kg[17] = 2i32;
            a_kg[18] = 3i32;
            a_kg[19] = 4i32;
            a_kg[20] = 1i32;
            a_kg[21] = 2i32;
            a_kg[22] = 3i32;
            a_kg[23] = 4i32;
            a_kg[24] = 1i32;
            a_kg[25] = 2i32;
            a_kg[26] = 3i32;
            a_kg[27] = 4i32;
            a_kg[28] = 1i32;
            a_kg[29] = 2i32;
            a_kg[30] = 3i32;
            a_kg[31] = 4i32;
            let mut a_ncon: i32 = 3i32;
            let mut a_inv: Vec<i32> = vec![0i32; 2048];
            a_inv[0] = 1i32;
            a_inv[1] = 2i32;
            a_inv[2] = 3i32;
            a_inv[3] = 4i32;
            a_inv[4] = 1i32;
            a_inv[5] = 2i32;
            a_inv[6] = 3i32;
            a_inv[7] = 4i32;
            a_inv[8] = 1i32;
            a_inv[9] = 2i32;
            a_inv[10] = 3i32;
            a_inv[11] = 4i32;
            a_inv[12] = 1i32;
            a_inv[13] = 2i32;
            a_inv[14] = 3i32;
            a_inv[15] = 4i32;
            a_inv[16] = 1i32;
            a_inv[17] = 2i32;
            a_inv[18] = 3i32;
            a_inv[19] = 4i32;
            a_inv[20] = 1i32;
            a_inv[21] = 2i32;
            a_inv[22] = 3i32;
            a_inv[23] = 4i32;
            a_inv[24] = 1i32;
            a_inv[25] = 2i32;
            a_inv[26] = 3i32;
            a_inv[27] = 4i32;
            a_inv[28] = 1i32;
            a_inv[29] = 2i32;
            a_inv[30] = 3i32;
            a_inv[31] = 4i32;
            let mut a_ii3: i32 = 4i32;
            let mut a_norig: Vec<i32> = vec![0i32; 2048];
            a_norig[0] = 1i32;
            a_norig[1] = 2i32;
            a_norig[2] = 3i32;
            a_norig[3] = 4i32;
            a_norig[4] = 1i32;
            a_norig[5] = 2i32;
            a_norig[6] = 3i32;
            a_norig[7] = 4i32;
            a_norig[8] = 1i32;
            a_norig[9] = 2i32;
            a_norig[10] = 3i32;
            a_norig[11] = 4i32;
            a_norig[12] = 1i32;
            a_norig[13] = 2i32;
            a_norig[14] = 3i32;
            a_norig[15] = 4i32;
            a_norig[16] = 1i32;
            a_norig[17] = 2i32;
            a_norig[18] = 3i32;
            a_norig[19] = 4i32;
            a_norig[20] = 1i32;
            a_norig[21] = 2i32;
            a_norig[22] = 3i32;
            a_norig[23] = 4i32;
            a_norig[24] = 1i32;
            a_norig[25] = 2i32;
            a_norig[26] = 3i32;
            a_norig[27] = 4i32;
            a_norig[28] = 1i32;
            a_norig[29] = 2i32;
            a_norig[30] = 3i32;
            a_norig[31] = 4i32;
            scat(&mut ctx, &mut a_kg, a_ncon, &mut a_inv, a_ii3, &mut a_norig);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 1));
            for (idx0, &val) in a_kg.iter().enumerate() {
                if val == 0i32 { continue; }
                out.push_str(&format!("      KG({:4})={:08X}\n", idx0 + 1, val as u32));
            }
            for (idx0, &val) in a_inv.iter().enumerate() {
                if val == 0i32 { continue; }
                out.push_str(&format!("     INV({:4})={:08X}\n", idx0 + 1, val as u32));
            }
            for (idx0, &val) in a_norig.iter().enumerate() {
                if val == 0i32 { continue; }
                out.push_str(&format!("   NORIG({:4})={:08X}\n", idx0 + 1, val as u32));
            }
            for w in 1..=2048i32 {
                let v = ctx.bandb.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("   BANDB({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.bands.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("   BANDS({:4})={:08X}\n", w, v as u32));
                }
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
            ctx.bandb = etch_f77_rt::WordBuf::new(2048);
            ctx.bandb.set_i32(1, 1);
            ctx.bandb.set_i32(2, 2);
            ctx.bandb.set_i32(3, 3);
            ctx.bandb.set_i32(4, 4);
            ctx.bandb.set_i32(5, 1);
            ctx.bandb.set_i32(6, 2);
            ctx.bandb.set_i32(7, 3);
            ctx.bandb.set_i32(8, 4);
            ctx.bandb.set_i32(9, 1);
            ctx.bandb.set_i32(10, 2);
            ctx.bandb.set_i32(11, 3);
            ctx.bandb.set_i32(12, 4);
            ctx.bandb.set_i32(13, 1);
            ctx.bandb.set_i32(14, 2);
            ctx.bandb.set_i32(15, 3);
            ctx.bandb.set_i32(16, 4);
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
            let mut a_kg: Vec<i32> = vec![0i32; 2048];
            a_kg[0] = 4i32;
            a_kg[1] = 1i32;
            a_kg[2] = 2i32;
            a_kg[3] = 3i32;
            a_kg[4] = 4i32;
            a_kg[5] = 1i32;
            a_kg[6] = 2i32;
            a_kg[7] = 3i32;
            a_kg[8] = 4i32;
            a_kg[9] = 1i32;
            a_kg[10] = 2i32;
            a_kg[11] = 3i32;
            a_kg[12] = 4i32;
            a_kg[13] = 1i32;
            a_kg[14] = 2i32;
            a_kg[15] = 3i32;
            a_kg[16] = 4i32;
            a_kg[17] = 1i32;
            a_kg[18] = 2i32;
            a_kg[19] = 3i32;
            a_kg[20] = 4i32;
            a_kg[21] = 1i32;
            a_kg[22] = 2i32;
            a_kg[23] = 3i32;
            a_kg[24] = 4i32;
            a_kg[25] = 1i32;
            a_kg[26] = 2i32;
            a_kg[27] = 3i32;
            a_kg[28] = 4i32;
            a_kg[29] = 1i32;
            a_kg[30] = 2i32;
            a_kg[31] = 3i32;
            let mut a_ncon: i32 = 1i32;
            let mut a_inv: Vec<i32> = vec![0i32; 2048];
            a_inv[0] = 4i32;
            a_inv[1] = 1i32;
            a_inv[2] = 2i32;
            a_inv[3] = 3i32;
            a_inv[4] = 4i32;
            a_inv[5] = 1i32;
            a_inv[6] = 2i32;
            a_inv[7] = 3i32;
            a_inv[8] = 4i32;
            a_inv[9] = 1i32;
            a_inv[10] = 2i32;
            a_inv[11] = 3i32;
            a_inv[12] = 4i32;
            a_inv[13] = 1i32;
            a_inv[14] = 2i32;
            a_inv[15] = 3i32;
            a_inv[16] = 4i32;
            a_inv[17] = 1i32;
            a_inv[18] = 2i32;
            a_inv[19] = 3i32;
            a_inv[20] = 4i32;
            a_inv[21] = 1i32;
            a_inv[22] = 2i32;
            a_inv[23] = 3i32;
            a_inv[24] = 4i32;
            a_inv[25] = 1i32;
            a_inv[26] = 2i32;
            a_inv[27] = 3i32;
            a_inv[28] = 4i32;
            a_inv[29] = 1i32;
            a_inv[30] = 2i32;
            a_inv[31] = 3i32;
            let mut a_ii3: i32 = 1i32;
            let mut a_norig: Vec<i32> = vec![0i32; 2048];
            a_norig[0] = 4i32;
            a_norig[1] = 1i32;
            a_norig[2] = 2i32;
            a_norig[3] = 3i32;
            a_norig[4] = 4i32;
            a_norig[5] = 1i32;
            a_norig[6] = 2i32;
            a_norig[7] = 3i32;
            a_norig[8] = 4i32;
            a_norig[9] = 1i32;
            a_norig[10] = 2i32;
            a_norig[11] = 3i32;
            a_norig[12] = 4i32;
            a_norig[13] = 1i32;
            a_norig[14] = 2i32;
            a_norig[15] = 3i32;
            a_norig[16] = 4i32;
            a_norig[17] = 1i32;
            a_norig[18] = 2i32;
            a_norig[19] = 3i32;
            a_norig[20] = 4i32;
            a_norig[21] = 1i32;
            a_norig[22] = 2i32;
            a_norig[23] = 3i32;
            a_norig[24] = 4i32;
            a_norig[25] = 1i32;
            a_norig[26] = 2i32;
            a_norig[27] = 3i32;
            a_norig[28] = 4i32;
            a_norig[29] = 1i32;
            a_norig[30] = 2i32;
            a_norig[31] = 3i32;
            scat(&mut ctx, &mut a_kg, a_ncon, &mut a_inv, a_ii3, &mut a_norig);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 2));
            for (idx0, &val) in a_kg.iter().enumerate() {
                if val == 0i32 { continue; }
                out.push_str(&format!("      KG({:4})={:08X}\n", idx0 + 1, val as u32));
            }
            for (idx0, &val) in a_inv.iter().enumerate() {
                if val == 0i32 { continue; }
                out.push_str(&format!("     INV({:4})={:08X}\n", idx0 + 1, val as u32));
            }
            for (idx0, &val) in a_norig.iter().enumerate() {
                if val == 0i32 { continue; }
                out.push_str(&format!("   NORIG({:4})={:08X}\n", idx0 + 1, val as u32));
            }
            for w in 1..=2048i32 {
                let v = ctx.bandb.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("   BANDB({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.bands.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("   BANDS({:4})={:08X}\n", w, v as u32));
                }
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
            ctx.bandb = etch_f77_rt::WordBuf::new(2048);
            ctx.bandb.set_i32(1, 4);
            ctx.bandb.set_i32(2, 1);
            ctx.bandb.set_i32(3, 2);
            ctx.bandb.set_i32(4, 3);
            ctx.bandb.set_i32(5, 4);
            ctx.bandb.set_i32(6, 1);
            ctx.bandb.set_i32(7, 2);
            ctx.bandb.set_i32(8, 3);
            ctx.bandb.set_i32(9, 4);
            ctx.bandb.set_i32(10, 1);
            ctx.bandb.set_i32(11, 2);
            ctx.bandb.set_i32(12, 3);
            ctx.bandb.set_i32(13, 4);
            ctx.bandb.set_i32(14, 1);
            ctx.bandb.set_i32(15, 2);
            ctx.bandb.set_i32(16, 3);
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
            let mut a_kg: Vec<i32> = vec![0i32; 2048];
            a_kg[0] = 3i32;
            a_kg[1] = 4i32;
            a_kg[2] = 1i32;
            a_kg[3] = 2i32;
            a_kg[4] = 3i32;
            a_kg[5] = 4i32;
            a_kg[6] = 1i32;
            a_kg[7] = 2i32;
            a_kg[8] = 3i32;
            a_kg[9] = 4i32;
            a_kg[10] = 1i32;
            a_kg[11] = 2i32;
            a_kg[12] = 3i32;
            a_kg[13] = 4i32;
            a_kg[14] = 1i32;
            a_kg[15] = 2i32;
            a_kg[16] = 3i32;
            a_kg[17] = 4i32;
            a_kg[18] = 1i32;
            a_kg[19] = 2i32;
            a_kg[20] = 3i32;
            a_kg[21] = 4i32;
            a_kg[22] = 1i32;
            a_kg[23] = 2i32;
            a_kg[24] = 3i32;
            a_kg[25] = 4i32;
            a_kg[26] = 1i32;
            a_kg[27] = 2i32;
            a_kg[28] = 3i32;
            a_kg[29] = 4i32;
            a_kg[30] = 1i32;
            a_kg[31] = 2i32;
            let mut a_ncon: i32 = 2i32;
            let mut a_inv: Vec<i32> = vec![0i32; 2048];
            a_inv[0] = 3i32;
            a_inv[1] = 4i32;
            a_inv[2] = 1i32;
            a_inv[3] = 2i32;
            a_inv[4] = 3i32;
            a_inv[5] = 4i32;
            a_inv[6] = 1i32;
            a_inv[7] = 2i32;
            a_inv[8] = 3i32;
            a_inv[9] = 4i32;
            a_inv[10] = 1i32;
            a_inv[11] = 2i32;
            a_inv[12] = 3i32;
            a_inv[13] = 4i32;
            a_inv[14] = 1i32;
            a_inv[15] = 2i32;
            a_inv[16] = 3i32;
            a_inv[17] = 4i32;
            a_inv[18] = 1i32;
            a_inv[19] = 2i32;
            a_inv[20] = 3i32;
            a_inv[21] = 4i32;
            a_inv[22] = 1i32;
            a_inv[23] = 2i32;
            a_inv[24] = 3i32;
            a_inv[25] = 4i32;
            a_inv[26] = 1i32;
            a_inv[27] = 2i32;
            a_inv[28] = 3i32;
            a_inv[29] = 4i32;
            a_inv[30] = 1i32;
            a_inv[31] = 2i32;
            let mut a_ii3: i32 = 3i32;
            let mut a_norig: Vec<i32> = vec![0i32; 2048];
            a_norig[0] = 3i32;
            a_norig[1] = 4i32;
            a_norig[2] = 1i32;
            a_norig[3] = 2i32;
            a_norig[4] = 3i32;
            a_norig[5] = 4i32;
            a_norig[6] = 1i32;
            a_norig[7] = 2i32;
            a_norig[8] = 3i32;
            a_norig[9] = 4i32;
            a_norig[10] = 1i32;
            a_norig[11] = 2i32;
            a_norig[12] = 3i32;
            a_norig[13] = 4i32;
            a_norig[14] = 1i32;
            a_norig[15] = 2i32;
            a_norig[16] = 3i32;
            a_norig[17] = 4i32;
            a_norig[18] = 1i32;
            a_norig[19] = 2i32;
            a_norig[20] = 3i32;
            a_norig[21] = 4i32;
            a_norig[22] = 1i32;
            a_norig[23] = 2i32;
            a_norig[24] = 3i32;
            a_norig[25] = 4i32;
            a_norig[26] = 1i32;
            a_norig[27] = 2i32;
            a_norig[28] = 3i32;
            a_norig[29] = 4i32;
            a_norig[30] = 1i32;
            a_norig[31] = 2i32;
            scat(&mut ctx, &mut a_kg, a_ncon, &mut a_inv, a_ii3, &mut a_norig);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 3));
            for (idx0, &val) in a_kg.iter().enumerate() {
                if val == 0i32 { continue; }
                out.push_str(&format!("      KG({:4})={:08X}\n", idx0 + 1, val as u32));
            }
            for (idx0, &val) in a_inv.iter().enumerate() {
                if val == 0i32 { continue; }
                out.push_str(&format!("     INV({:4})={:08X}\n", idx0 + 1, val as u32));
            }
            for (idx0, &val) in a_norig.iter().enumerate() {
                if val == 0i32 { continue; }
                out.push_str(&format!("   NORIG({:4})={:08X}\n", idx0 + 1, val as u32));
            }
            for w in 1..=2048i32 {
                let v = ctx.bandb.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("   BANDB({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.bands.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("   BANDS({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.system.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  SYSTEM({:4})={:08X}\n", w, v as u32));
                }
            }
        }
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/scat.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
