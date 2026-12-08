//! Port of `vendor/nastran95/mis/dist.f` (`SUBROUTINE DIST`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

#[allow(unused_mut, unused_variables, unused_assignments, unused_parens, clippy::all)]
/// Port of Fortran `SUBROUTINE DIST`.
pub fn dist(ctx: &mut crate::commons::Context, ideg: &[i32], hist: &mut [i32], median: &mut i32, modd: &mut i32) {
    let mut i: i32 = 0i32;
    let mut k: i32 = 0i32;
    let mut max: i32 = 0i32;
    let mut mm1: i32 = 0i32;
    let mut nn2: i32 = 0i32;
    let mut __do_end_8: i32 = 0;
    let mut __do_step_8: i32 = 1;
    let mut __label: i32 = 0;
    'dispatch: loop {
        match __label {
            0 => {
                // IDEG(I) = DEGREE OF NODE I
                // HIST(I) = NUMBER OF NODES OF DEGREE I
                // COMPUTE HISTOGRAM.
                mm1 = ctx.bands.get_i32(2) + 1;
                i = 1;
                let __do_end_16 = mm1;
                let __do_step_16 = 1;
                while (__do_step_16 > 0 && i <= __do_end_16) || (__do_step_16 < 0 && i >= __do_end_16) {
                    hist[etch_f77_rt::f_idx(i)] = 0;
                    i = i + __do_step_16;
                }
                i = 1;
                let __do_end_18 = ctx.bands.get_i32(1);
                let __do_step_18 = 1;
                while (__do_step_18 > 0 && i <= __do_end_18) || (__do_step_18 < 0 && i >= __do_end_18) {
                    k = ideg[etch_f77_rt::f_idx(i)] + 1;
                    hist[etch_f77_rt::f_idx(k)] = hist[etch_f77_rt::f_idx(k)] + 1;
                    i = i + __do_step_18;
                }
                // COMPUTE MODE (MODD).
                (*modd) = 0;
                max = 0;
                i = 1;
                __do_end_8 = mm1;
                __do_step_8 = 1;
                if (__do_step_8 > 0 && i <= __do_end_8) || (__do_step_8 < 0 && i >= __do_end_8) {
                    __label = 1000008;
                } else {
                    __label = 2000008;
                }
            }
            1000008 => {
                k = hist[etch_f77_rt::f_idx(i)];
                if k <= max {
                    __label = 30;
                    continue 'dispatch;
                }
                max = k;
                (*modd) = i - 1;
                __label = 30;
            }
            30 => {
                i = i + __do_step_8;
                if (__do_step_8 > 0 && i <= __do_end_8) || (__do_step_8 < 0 && i >= __do_end_8) {
                    __label = 1000008;
                    continue 'dispatch;
                }
                __label = 2000008;
            }
            2000008 => {
                i = 2;
                let __do_end_35 = mm1;
                let __do_step_35 = 1;
                while (__do_step_35 > 0 && i <= __do_end_35) || (__do_step_35 < 0 && i >= __do_end_35) {
                    hist[etch_f77_rt::f_idx(i)] = hist[etch_f77_rt::f_idx(i)] + hist[etch_f77_rt::f_idx(i-1)];
                    i = i + __do_step_35;
                }
                nn2 = ctx.bands.get_i32(1)/2;
                i = 1;
                let __do_end_38 = mm1;
                let __do_step_38 = 1;
                while (__do_step_38 > 0 && i <= __do_end_38) || (__do_step_38 < 0 && i >= __do_end_38) {
                    if hist[etch_f77_rt::f_idx(i)] > nn2 {
                        __label = 60;
                        continue 'dispatch;
                    }
                    i = i + __do_step_38;
                }
                __label = 60;
            }
            60 => {
                (*median) = i - 1;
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
    fn dist_matches_gfortran_oracle_bit_exact() {
        let mut out = String::new();
        // ---- CASE 1 ----
        {
            let mut ctx = crate::commons::Context::new();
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
            let mut a_hist: Vec<i32> = vec![0i32; 2048];
            a_hist[0] = 1i32;
            a_hist[1] = 2i32;
            a_hist[2] = 3i32;
            a_hist[3] = 4i32;
            a_hist[4] = 1i32;
            a_hist[5] = 2i32;
            a_hist[6] = 3i32;
            a_hist[7] = 4i32;
            a_hist[8] = 1i32;
            a_hist[9] = 2i32;
            a_hist[10] = 3i32;
            a_hist[11] = 4i32;
            a_hist[12] = 1i32;
            a_hist[13] = 2i32;
            a_hist[14] = 3i32;
            a_hist[15] = 4i32;
            a_hist[16] = 1i32;
            a_hist[17] = 2i32;
            a_hist[18] = 3i32;
            a_hist[19] = 4i32;
            a_hist[20] = 1i32;
            a_hist[21] = 2i32;
            a_hist[22] = 3i32;
            a_hist[23] = 4i32;
            a_hist[24] = 1i32;
            a_hist[25] = 2i32;
            a_hist[26] = 3i32;
            a_hist[27] = 4i32;
            a_hist[28] = 1i32;
            a_hist[29] = 2i32;
            a_hist[30] = 3i32;
            a_hist[31] = 4i32;
            let mut a_median: i32 = 4i32;
            let mut a_modd: i32 = 2i32;
            dist(&mut ctx, &a_ideg, &mut a_hist, &mut a_median, &mut a_modd);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 1));
            for (idx0, &val) in a_hist.iter().enumerate() {
                if val == 0i32 { continue; }
                out.push_str(&format!("    HIST({:4})={:08X}\n", idx0 + 1, val as u32));
            }
            out.push_str(&format!("  MEDIAN({:4})={:08X}\n", 1, a_median as u32));
            out.push_str(&format!("    MODD({:4})={:08X}\n", 1, a_modd as u32));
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
            let mut a_hist: Vec<i32> = vec![0i32; 2048];
            a_hist[0] = 4i32;
            a_hist[1] = 1i32;
            a_hist[2] = 2i32;
            a_hist[3] = 3i32;
            a_hist[4] = 4i32;
            a_hist[5] = 1i32;
            a_hist[6] = 2i32;
            a_hist[7] = 3i32;
            a_hist[8] = 4i32;
            a_hist[9] = 1i32;
            a_hist[10] = 2i32;
            a_hist[11] = 3i32;
            a_hist[12] = 4i32;
            a_hist[13] = 1i32;
            a_hist[14] = 2i32;
            a_hist[15] = 3i32;
            a_hist[16] = 4i32;
            a_hist[17] = 1i32;
            a_hist[18] = 2i32;
            a_hist[19] = 3i32;
            a_hist[20] = 4i32;
            a_hist[21] = 1i32;
            a_hist[22] = 2i32;
            a_hist[23] = 3i32;
            a_hist[24] = 4i32;
            a_hist[25] = 1i32;
            a_hist[26] = 2i32;
            a_hist[27] = 3i32;
            a_hist[28] = 4i32;
            a_hist[29] = 1i32;
            a_hist[30] = 2i32;
            a_hist[31] = 3i32;
            let mut a_median: i32 = 1i32;
            let mut a_modd: i32 = 1i32;
            dist(&mut ctx, &a_ideg, &mut a_hist, &mut a_median, &mut a_modd);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 2));
            for (idx0, &val) in a_hist.iter().enumerate() {
                if val == 0i32 { continue; }
                out.push_str(&format!("    HIST({:4})={:08X}\n", idx0 + 1, val as u32));
            }
            out.push_str(&format!("  MEDIAN({:4})={:08X}\n", 1, a_median as u32));
            out.push_str(&format!("    MODD({:4})={:08X}\n", 1, a_modd as u32));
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
            let mut a_hist: Vec<i32> = vec![0i32; 2048];
            a_hist[0] = 3i32;
            a_hist[1] = 4i32;
            a_hist[2] = 1i32;
            a_hist[3] = 2i32;
            a_hist[4] = 3i32;
            a_hist[5] = 4i32;
            a_hist[6] = 1i32;
            a_hist[7] = 2i32;
            a_hist[8] = 3i32;
            a_hist[9] = 4i32;
            a_hist[10] = 1i32;
            a_hist[11] = 2i32;
            a_hist[12] = 3i32;
            a_hist[13] = 4i32;
            a_hist[14] = 1i32;
            a_hist[15] = 2i32;
            a_hist[16] = 3i32;
            a_hist[17] = 4i32;
            a_hist[18] = 1i32;
            a_hist[19] = 2i32;
            a_hist[20] = 3i32;
            a_hist[21] = 4i32;
            a_hist[22] = 1i32;
            a_hist[23] = 2i32;
            a_hist[24] = 3i32;
            a_hist[25] = 4i32;
            a_hist[26] = 1i32;
            a_hist[27] = 2i32;
            a_hist[28] = 3i32;
            a_hist[29] = 4i32;
            a_hist[30] = 1i32;
            a_hist[31] = 2i32;
            let mut a_median: i32 = 4i32;
            let mut a_modd: i32 = 3i32;
            dist(&mut ctx, &a_ideg, &mut a_hist, &mut a_median, &mut a_modd);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 3));
            for (idx0, &val) in a_hist.iter().enumerate() {
                if val == 0i32 { continue; }
                out.push_str(&format!("    HIST({:4})={:08X}\n", idx0 + 1, val as u32));
            }
            out.push_str(&format!("  MEDIAN({:4})={:08X}\n", 1, a_median as u32));
            out.push_str(&format!("    MODD({:4})={:08X}\n", 1, a_modd as u32));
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
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/dist.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
