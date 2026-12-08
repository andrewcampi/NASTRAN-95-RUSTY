//! Port of `vendor/nastran95/mis/cxtrny.f` (`SUBROUTINE CXTRNY`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

#[allow(unused_mut, unused_variables, unused_assignments, unused_parens, clippy::all)]
/// Port of Fortran `SUBROUTINE CXTRNY`.
pub fn cxtrny(ctx: &mut crate::commons::Context, x: &[f64], y: &[f64], alpha: &mut [f64]) {
    let mut i: i32 = 0i32;
    let mut ncol2: i32 = 0i32;
    ncol2 = ctx.cinvpx.get_i32(2)+ctx.cinvpx.get_i32(2);
    alpha[etch_f77_rt::f_idx(1)] = 0.0e0_f64;
    alpha[etch_f77_rt::f_idx(2)] = 0.0e0_f64;
    i = 1;
    let __do_end_11 = ncol2;
    let __do_step_11 = 2;
    while (__do_step_11 > 0 && i <= __do_end_11) || (__do_step_11 < 0 && i >= __do_end_11) {
        alpha[etch_f77_rt::f_idx(1)] = alpha[etch_f77_rt::f_idx(1)]+x[etch_f77_rt::f_idx(i)]*y[etch_f77_rt::f_idx(i)]-x[etch_f77_rt::f_idx(i+1)]*y[etch_f77_rt::f_idx(i+1)];
        alpha[etch_f77_rt::f_idx(2)] = alpha[etch_f77_rt::f_idx(2)]+x[etch_f77_rt::f_idx(i)]*y[etch_f77_rt::f_idx(i+1)]+x[etch_f77_rt::f_idx(i+1)]*y[etch_f77_rt::f_idx(i)];
        i = i + __do_step_11;
    }
    return;
}

#[cfg(test)]
#[allow(unused_mut)]
mod rusty_parity_tests {
    use super::*;

    #[test]
    fn cxtrny_matches_gfortran_oracle_bit_exact() {
        let mut out = String::new();
        // ---- CASE 1 ----
        {
            let mut ctx = crate::commons::Context::new();
            ctx.cinvpx = etch_f77_rt::WordBuf::new_filled(2048, 0);
            ctx.cinvpx.set_i32(1, 2);
            ctx.cinvpx.set_i32(2, 3);
            ctx.cinvpx.set_i32(3, 4);
            ctx.cinvpx.set_i32(4, 1);
            ctx.cinvpx.set_i32(5, 2);
            ctx.cinvpx.set_i32(6, 3);
            ctx.cinvpx.set_i32(7, 4);
            ctx.cinvpx.set_i32(8, 1);
            ctx.cinvpx.set_i32(9, 2);
            ctx.cinvpx.set_i32(10, 3);
            ctx.cinvpx.set_i32(11, 4);
            ctx.cinvpx.set_i32(12, 1);
            ctx.cinvpx.set_i32(13, 2);
            ctx.cinvpx.set_i32(14, 3);
            ctx.cinvpx.set_i32(15, 4);
            ctx.cinvpx.set_i32(16, 1);
            let mut a_x: Vec<f64> = vec![0.0f64; 2048];
            a_x[0] = -1.750000_f64;
            a_x[1] = 2.250000_f64;
            a_x[2] = 2.500000_f64;
            a_x[3] = -1.750000_f64;
            a_x[4] = 1.250000_f64;
            a_x[5] = 1.750000_f64;
            a_x[6] = 0.250000_f64;
            a_x[7] = -1.250000_f64;
            a_x[8] = 2.250000_f64;
            a_x[9] = 0.250000_f64;
            a_x[10] = 0.500000_f64;
            a_x[11] = 2.000000_f64;
            a_x[12] = 2.000000_f64;
            a_x[13] = -1.250000_f64;
            a_x[14] = 0.750000_f64;
            a_x[15] = 3.250000_f64;
            a_x[16] = 0.500000_f64;
            a_x[17] = 0.250000_f64;
            a_x[18] = -2.000000_f64;
            a_x[19] = -0.750000_f64;
            a_x[20] = 0.750000_f64;
            a_x[21] = 3.000000_f64;
            a_x[22] = 1.750000_f64;
            a_x[23] = 3.750000_f64;
            a_x[24] = -3.250000_f64;
            a_x[25] = -3.500000_f64;
            a_x[26] = 2.000000_f64;
            a_x[27] = -3.500000_f64;
            a_x[28] = -2.750000_f64;
            a_x[29] = -3.000000_f64;
            a_x[30] = 0.250000_f64;
            a_x[31] = 3.000000_f64;
            let mut a_y: Vec<f64> = vec![0.0f64; 2048];
            a_y[0] = 0.750000_f64;
            a_y[1] = 1.000000_f64;
            a_y[2] = 1.250000_f64;
            a_y[3] = -0.250000_f64;
            a_y[4] = -0.250000_f64;
            a_y[5] = -1.000000_f64;
            a_y[6] = 2.750000_f64;
            a_y[7] = 3.000000_f64;
            a_y[8] = -1.500000_f64;
            a_y[9] = 1.750000_f64;
            a_y[10] = -1.750000_f64;
            a_y[11] = 0.500000_f64;
            a_y[12] = 1.250000_f64;
            a_y[13] = 0.500000_f64;
            a_y[14] = -0.500000_f64;
            a_y[15] = 1.250000_f64;
            a_y[16] = 2.500000_f64;
            a_y[17] = 2.250000_f64;
            a_y[18] = -2.250000_f64;
            a_y[19] = 3.500000_f64;
            a_y[20] = -2.000000_f64;
            a_y[21] = 0.750000_f64;
            a_y[22] = 0.500000_f64;
            a_y[23] = -1.750000_f64;
            a_y[24] = 3.750000_f64;
            a_y[25] = 0.500000_f64;
            a_y[26] = -3.000000_f64;
            a_y[27] = 1.500000_f64;
            a_y[28] = 2.000000_f64;
            a_y[29] = -0.750000_f64;
            a_y[30] = -3.750000_f64;
            a_y[31] = 3.000000_f64;
            let mut a_alpha: Vec<f64> = vec![0.0f64; 2048];
            a_alpha[0] = -2.750000_f64;
            a_alpha[1] = 1.750000_f64;
            a_alpha[2] = 0.250000_f64;
            a_alpha[3] = -3.500000_f64;
            a_alpha[4] = -2.250000_f64;
            a_alpha[5] = 2.250000_f64;
            a_alpha[6] = -1.750000_f64;
            a_alpha[7] = -0.500000_f64;
            a_alpha[8] = 0.250000_f64;
            a_alpha[9] = -1.750000_f64;
            a_alpha[10] = 0.250000_f64;
            a_alpha[11] = -3.000000_f64;
            a_alpha[12] = -2.250000_f64;
            a_alpha[13] = -1.250000_f64;
            a_alpha[14] = 3.500000_f64;
            a_alpha[15] = -0.250000_f64;
            a_alpha[16] = 0.250000_f64;
            a_alpha[17] = 3.750000_f64;
            a_alpha[18] = -1.750000_f64;
            a_alpha[19] = 0.750000_f64;
            a_alpha[20] = -2.000000_f64;
            a_alpha[21] = 1.750000_f64;
            a_alpha[22] = 1.000000_f64;
            a_alpha[23] = -2.500000_f64;
            a_alpha[24] = -1.250000_f64;
            a_alpha[25] = -0.500000_f64;
            a_alpha[26] = -2.000000_f64;
            a_alpha[27] = 2.500000_f64;
            a_alpha[28] = 0.750000_f64;
            a_alpha[29] = 2.500000_f64;
            a_alpha[30] = -2.000000_f64;
            a_alpha[31] = -2.250000_f64;
            cxtrny(&mut ctx, &a_x, &a_y, &mut a_alpha);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 1));
            for (idx0, &val) in a_alpha.iter().enumerate() {
                if val == 0.0_f64 { continue; }
                out.push_str(&format!("   ALPHA({:4})={:016X}\n", idx0 + 1, val.to_bits()));
            }
            for w in 1..=2048i32 {
                let v = ctx.cinvpx.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  CINVPX({:4})={:08X}\n", w, v as u32));
                }
            }
        }
        // ---- CASE 2 ----
        {
            let mut ctx = crate::commons::Context::new();
            ctx.cinvpx = etch_f77_rt::WordBuf::new_filled(2048, 0);
            ctx.cinvpx.set_i32(1, 1);
            ctx.cinvpx.set_i32(2, 2);
            ctx.cinvpx.set_i32(3, 3);
            ctx.cinvpx.set_i32(4, 4);
            ctx.cinvpx.set_i32(5, 1);
            ctx.cinvpx.set_i32(6, 2);
            ctx.cinvpx.set_i32(7, 3);
            ctx.cinvpx.set_i32(8, 4);
            ctx.cinvpx.set_i32(9, 1);
            ctx.cinvpx.set_i32(10, 2);
            ctx.cinvpx.set_i32(11, 3);
            ctx.cinvpx.set_i32(12, 4);
            ctx.cinvpx.set_i32(13, 1);
            ctx.cinvpx.set_i32(14, 2);
            ctx.cinvpx.set_i32(15, 3);
            ctx.cinvpx.set_i32(16, 4);
            let mut a_x: Vec<f64> = vec![0.0f64; 2048];
            a_x[0] = 0.000000_f64;
            a_x[1] = 0.000000_f64;
            a_x[2] = 0.000000_f64;
            a_x[3] = -1.250000_f64;
            a_x[4] = -0.750000_f64;
            a_x[5] = 1.000000_f64;
            a_x[6] = -2.500000_f64;
            a_x[7] = -1.750000_f64;
            a_x[8] = 1.750000_f64;
            a_x[9] = -2.000000_f64;
            a_x[10] = -3.000000_f64;
            a_x[11] = -2.750000_f64;
            a_x[12] = -1.250000_f64;
            a_x[13] = 2.250000_f64;
            a_x[14] = -1.500000_f64;
            a_x[15] = 2.750000_f64;
            a_x[16] = -2.750000_f64;
            a_x[17] = 3.000000_f64;
            a_x[18] = 3.750000_f64;
            a_x[19] = -3.750000_f64;
            a_x[20] = -2.000000_f64;
            a_x[21] = -3.250000_f64;
            a_x[22] = 2.750000_f64;
            a_x[23] = 1.500000_f64;
            a_x[24] = -2.000000_f64;
            a_x[25] = 3.250000_f64;
            a_x[26] = 1.500000_f64;
            a_x[27] = -1.500000_f64;
            a_x[28] = -1.500000_f64;
            a_x[29] = -1.750000_f64;
            a_x[30] = 0.500000_f64;
            a_x[31] = -2.500000_f64;
            let mut a_y: Vec<f64> = vec![0.0f64; 2048];
            a_y[0] = 0.000000_f64;
            a_y[1] = 0.000000_f64;
            a_y[2] = 0.000000_f64;
            a_y[3] = -3.500000_f64;
            a_y[4] = -0.750000_f64;
            a_y[5] = 2.500000_f64;
            a_y[6] = 3.250000_f64;
            a_y[7] = -1.250000_f64;
            a_y[8] = 1.750000_f64;
            a_y[9] = -1.250000_f64;
            a_y[10] = -2.250000_f64;
            a_y[11] = 2.250000_f64;
            a_y[12] = 3.500000_f64;
            a_y[13] = -3.000000_f64;
            a_y[14] = -3.250000_f64;
            a_y[15] = 0.000000_f64;
            a_y[16] = -2.750000_f64;
            a_y[17] = -2.500000_f64;
            a_y[18] = 3.250000_f64;
            a_y[19] = -2.250000_f64;
            a_y[20] = 2.250000_f64;
            a_y[21] = -2.250000_f64;
            a_y[22] = 2.000000_f64;
            a_y[23] = -0.750000_f64;
            a_y[24] = -3.000000_f64;
            a_y[25] = 2.750000_f64;
            a_y[26] = -0.500000_f64;
            a_y[27] = 1.250000_f64;
            a_y[28] = -3.250000_f64;
            a_y[29] = -0.250000_f64;
            a_y[30] = -2.500000_f64;
            a_y[31] = -3.000000_f64;
            let mut a_alpha: Vec<f64> = vec![0.0f64; 2048];
            a_alpha[0] = 0.000000_f64;
            a_alpha[1] = 0.000000_f64;
            a_alpha[2] = 0.000000_f64;
            a_alpha[3] = 3.500000_f64;
            a_alpha[4] = -1.500000_f64;
            a_alpha[5] = -0.750000_f64;
            a_alpha[6] = 2.750000_f64;
            a_alpha[7] = 1.750000_f64;
            a_alpha[8] = -0.500000_f64;
            a_alpha[9] = -3.500000_f64;
            a_alpha[10] = -0.250000_f64;
            a_alpha[11] = 2.250000_f64;
            a_alpha[12] = 3.250000_f64;
            a_alpha[13] = 1.000000_f64;
            a_alpha[14] = 3.750000_f64;
            a_alpha[15] = 3.750000_f64;
            a_alpha[16] = 1.500000_f64;
            a_alpha[17] = -2.500000_f64;
            a_alpha[18] = -0.250000_f64;
            a_alpha[19] = -1.500000_f64;
            a_alpha[20] = -0.750000_f64;
            a_alpha[21] = -3.000000_f64;
            a_alpha[22] = -0.750000_f64;
            a_alpha[23] = 1.500000_f64;
            a_alpha[24] = 0.000000_f64;
            a_alpha[25] = 2.750000_f64;
            a_alpha[26] = -1.500000_f64;
            a_alpha[27] = 1.250000_f64;
            a_alpha[28] = -3.750000_f64;
            a_alpha[29] = -1.500000_f64;
            a_alpha[30] = 0.250000_f64;
            a_alpha[31] = -0.250000_f64;
            cxtrny(&mut ctx, &a_x, &a_y, &mut a_alpha);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 2));
            for (idx0, &val) in a_alpha.iter().enumerate() {
                if val == 0.0_f64 { continue; }
                out.push_str(&format!("   ALPHA({:4})={:016X}\n", idx0 + 1, val.to_bits()));
            }
            for w in 1..=2048i32 {
                let v = ctx.cinvpx.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  CINVPX({:4})={:08X}\n", w, v as u32));
                }
            }
        }
        // ---- CASE 3 ----
        {
            let mut ctx = crate::commons::Context::new();
            ctx.cinvpx = etch_f77_rt::WordBuf::new_filled(2048, 0);
            ctx.cinvpx.set_i32(1, 4);
            ctx.cinvpx.set_i32(2, 1);
            ctx.cinvpx.set_i32(3, 2);
            ctx.cinvpx.set_i32(4, 3);
            ctx.cinvpx.set_i32(5, 4);
            ctx.cinvpx.set_i32(6, 1);
            ctx.cinvpx.set_i32(7, 2);
            ctx.cinvpx.set_i32(8, 3);
            ctx.cinvpx.set_i32(9, 4);
            ctx.cinvpx.set_i32(10, 1);
            ctx.cinvpx.set_i32(11, 2);
            ctx.cinvpx.set_i32(12, 3);
            ctx.cinvpx.set_i32(13, 4);
            ctx.cinvpx.set_i32(14, 1);
            ctx.cinvpx.set_i32(15, 2);
            ctx.cinvpx.set_i32(16, 3);
            let mut a_x: Vec<f64> = vec![0.0f64; 2048];
            a_x[0] = -1.250000_f64;
            a_x[1] = 3.250000_f64;
            a_x[2] = -0.250000_f64;
            a_x[3] = -1.750000_f64;
            a_x[4] = -1.250000_f64;
            a_x[5] = -2.000000_f64;
            a_x[6] = -2.000000_f64;
            a_x[7] = 2.000000_f64;
            a_x[8] = -1.500000_f64;
            a_x[9] = 3.000000_f64;
            a_x[10] = 2.750000_f64;
            a_x[11] = 0.250000_f64;
            a_x[12] = -2.250000_f64;
            a_x[13] = 2.250000_f64;
            a_x[14] = 1.000000_f64;
            a_x[15] = -0.750000_f64;
            a_x[16] = 0.500000_f64;
            a_x[17] = -1.250000_f64;
            a_x[18] = -3.250000_f64;
            a_x[19] = 1.000000_f64;
            a_x[20] = 1.000000_f64;
            a_x[21] = 3.750000_f64;
            a_x[22] = -1.750000_f64;
            a_x[23] = -0.250000_f64;
            a_x[24] = -1.750000_f64;
            a_x[25] = -1.500000_f64;
            a_x[26] = -2.250000_f64;
            a_x[27] = 1.250000_f64;
            a_x[28] = -1.250000_f64;
            a_x[29] = -2.750000_f64;
            a_x[30] = -2.250000_f64;
            a_x[31] = -2.250000_f64;
            let mut a_y: Vec<f64> = vec![0.0f64; 2048];
            a_y[0] = 0.750000_f64;
            a_y[1] = 3.500000_f64;
            a_y[2] = 0.750000_f64;
            a_y[3] = -3.250000_f64;
            a_y[4] = 1.250000_f64;
            a_y[5] = 3.750000_f64;
            a_y[6] = 3.000000_f64;
            a_y[7] = 3.250000_f64;
            a_y[8] = 3.250000_f64;
            a_y[9] = 3.750000_f64;
            a_y[10] = -3.500000_f64;
            a_y[11] = 0.250000_f64;
            a_y[12] = -2.750000_f64;
            a_y[13] = 0.500000_f64;
            a_y[14] = -3.500000_f64;
            a_y[15] = 2.500000_f64;
            a_y[16] = 3.500000_f64;
            a_y[17] = -1.750000_f64;
            a_y[18] = 1.000000_f64;
            a_y[19] = 2.750000_f64;
            a_y[20] = -1.500000_f64;
            a_y[21] = 2.000000_f64;
            a_y[22] = 0.500000_f64;
            a_y[23] = 0.750000_f64;
            a_y[24] = -2.250000_f64;
            a_y[25] = 0.750000_f64;
            a_y[26] = 0.500000_f64;
            a_y[27] = -2.500000_f64;
            a_y[28] = -3.500000_f64;
            a_y[29] = -3.000000_f64;
            a_y[30] = -1.000000_f64;
            a_y[31] = -2.500000_f64;
            let mut a_alpha: Vec<f64> = vec![0.0f64; 2048];
            a_alpha[0] = 0.250000_f64;
            a_alpha[1] = -3.250000_f64;
            a_alpha[2] = 0.750000_f64;
            a_alpha[3] = 1.250000_f64;
            a_alpha[4] = -3.250000_f64;
            a_alpha[5] = -2.750000_f64;
            a_alpha[6] = 0.500000_f64;
            a_alpha[7] = 1.250000_f64;
            a_alpha[8] = 3.000000_f64;
            a_alpha[9] = 1.250000_f64;
            a_alpha[10] = -1.500000_f64;
            a_alpha[11] = -3.000000_f64;
            a_alpha[12] = -1.750000_f64;
            a_alpha[13] = -2.750000_f64;
            a_alpha[14] = -1.000000_f64;
            a_alpha[15] = 3.250000_f64;
            a_alpha[16] = -3.000000_f64;
            a_alpha[17] = 2.000000_f64;
            a_alpha[18] = 1.000000_f64;
            a_alpha[19] = -0.750000_f64;
            a_alpha[20] = -3.500000_f64;
            a_alpha[21] = -1.500000_f64;
            a_alpha[22] = -1.500000_f64;
            a_alpha[23] = 0.750000_f64;
            a_alpha[24] = -2.250000_f64;
            a_alpha[25] = -3.250000_f64;
            a_alpha[26] = 0.500000_f64;
            a_alpha[27] = 0.500000_f64;
            a_alpha[28] = -1.750000_f64;
            a_alpha[29] = -1.000000_f64;
            a_alpha[30] = -0.500000_f64;
            a_alpha[31] = -0.250000_f64;
            cxtrny(&mut ctx, &a_x, &a_y, &mut a_alpha);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 3));
            for (idx0, &val) in a_alpha.iter().enumerate() {
                if val == 0.0_f64 { continue; }
                out.push_str(&format!("   ALPHA({:4})={:016X}\n", idx0 + 1, val.to_bits()));
            }
            for w in 1..=2048i32 {
                let v = ctx.cinvpx.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  CINVPX({:4})={:08X}\n", w, v as u32));
                }
            }
        }
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/cxtrny.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
