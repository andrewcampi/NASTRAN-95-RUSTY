//! Port of `vendor/nastran95/mis/traile.f` (`FUNCTION TRAILE`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

#[allow(unused_mut, unused_variables, unused_assignments, unused_parens, clippy::all)]
/// Port of Fortran `FUNCTION TRAILE`.
pub fn traile(x: f32, j: i32, n: &[i32], p: &[etch_f77_rt::Complex32], m: i32, boxl: f32) -> etch_f77_rt::Complex32 {
    let mut traile: etch_f77_rt::Complex32 = etch_f77_rt::Complex32::new(0.0f32, 0.0f32);
    let mut xa: f32 = 0.0f32;
    let mut __label: i32 = 0;
    'dispatch: loop {
        match __label {
            0 => {
                // CHECK TO SEE IF TRAILING EDGE HAS BEEN COMPUTED
                if n[etch_f77_rt::f_idx(j)] >= 0 {
                    __label = 300;
                    continue 'dispatch;
                }
                __label = 200;
            }
            200 => {
                traile = p[etch_f77_rt::f_idx2(1, j, 3)];
                return traile;
            }
            300 => {
                xa = x/boxl + 0.5_f32 - ((n[etch_f77_rt::f_idx(j)]) as f32);
                if ((p[etch_f77_rt::f_idx2(2, j, 3)]).re as f32) == 0.0 {
                    __label = 200;
                    continue 'dispatch;
                }
                traile = p[etch_f77_rt::f_idx2(1, j, 3)] + xa*(p[etch_f77_rt::f_idx2(1, j, 3)] - p[etch_f77_rt::f_idx2(2, j, 3)]);
                return traile;
            }
            _ => break,
        }
    }
    traile
}

#[cfg(test)]
#[allow(unused_mut)]
mod rusty_parity_tests {
    use super::*;

    #[test]
    fn traile_matches_gfortran_oracle_bit_exact() {
        let mut out = String::new();
        // ---- CASE 1 ----
        {
            let mut a_x: f32 = 3.750000_f32;
            let mut a_j: i32 = 3i32;
            let mut a_n: Vec<i32> = vec![0i32; 2048];
            a_n[0] = 1i32;
            a_n[1] = 2i32;
            a_n[2] = 3i32;
            a_n[3] = 4i32;
            a_n[4] = 1i32;
            a_n[5] = 2i32;
            a_n[6] = 3i32;
            a_n[7] = 4i32;
            a_n[8] = 1i32;
            a_n[9] = 2i32;
            a_n[10] = 3i32;
            a_n[11] = 4i32;
            a_n[12] = 1i32;
            a_n[13] = 2i32;
            a_n[14] = 3i32;
            a_n[15] = 4i32;
            a_n[16] = 1i32;
            a_n[17] = 2i32;
            a_n[18] = 3i32;
            a_n[19] = 4i32;
            a_n[20] = 1i32;
            a_n[21] = 2i32;
            a_n[22] = 3i32;
            a_n[23] = 4i32;
            a_n[24] = 1i32;
            a_n[25] = 2i32;
            a_n[26] = 3i32;
            a_n[27] = 4i32;
            a_n[28] = 1i32;
            a_n[29] = 2i32;
            a_n[30] = 3i32;
            a_n[31] = 4i32;
            let mut a_p: Vec<etch_f77_rt::Complex32> = vec![etch_f77_rt::Complex32::new(0.0f32, 0.0f32); 2048];
            a_p[0] = etch_f77_rt::Complex32::new(0.250000_f32, -1.500000_f32);
            a_p[1] = etch_f77_rt::Complex32::new(0.500000_f32, 0.250000_f32);
            a_p[2] = etch_f77_rt::Complex32::new(-2.250000_f32, 2.000000_f32);
            a_p[3] = etch_f77_rt::Complex32::new(2.500000_f32, 0.750000_f32);
            a_p[4] = etch_f77_rt::Complex32::new(1.000000_f32, -2.250000_f32);
            a_p[5] = etch_f77_rt::Complex32::new(-3.000000_f32, -0.250000_f32);
            a_p[6] = etch_f77_rt::Complex32::new(-3.500000_f32, 0.750000_f32);
            a_p[7] = etch_f77_rt::Complex32::new(-0.500000_f32, 3.000000_f32);
            a_p[8] = etch_f77_rt::Complex32::new(3.500000_f32, -0.500000_f32);
            a_p[9] = etch_f77_rt::Complex32::new(-0.500000_f32, 3.250000_f32);
            a_p[10] = etch_f77_rt::Complex32::new(3.500000_f32, 1.750000_f32);
            a_p[11] = etch_f77_rt::Complex32::new(2.250000_f32, 3.500000_f32);
            a_p[12] = etch_f77_rt::Complex32::new(-1.500000_f32, 1.250000_f32);
            a_p[13] = etch_f77_rt::Complex32::new(-0.500000_f32, 3.250000_f32);
            a_p[14] = etch_f77_rt::Complex32::new(0.750000_f32, 3.750000_f32);
            a_p[15] = etch_f77_rt::Complex32::new(-1.000000_f32, -0.500000_f32);
            a_p[16] = etch_f77_rt::Complex32::new(-0.250000_f32, 3.000000_f32);
            a_p[17] = etch_f77_rt::Complex32::new(-0.500000_f32, 3.500000_f32);
            a_p[18] = etch_f77_rt::Complex32::new(-0.750000_f32, 0.750000_f32);
            a_p[19] = etch_f77_rt::Complex32::new(-1.750000_f32, 3.000000_f32);
            a_p[20] = etch_f77_rt::Complex32::new(-2.750000_f32, -3.750000_f32);
            a_p[21] = etch_f77_rt::Complex32::new(2.750000_f32, 3.500000_f32);
            a_p[22] = etch_f77_rt::Complex32::new(-0.500000_f32, -1.250000_f32);
            a_p[23] = etch_f77_rt::Complex32::new(2.250000_f32, 2.000000_f32);
            a_p[24] = etch_f77_rt::Complex32::new(-3.500000_f32, 0.750000_f32);
            a_p[25] = etch_f77_rt::Complex32::new(3.250000_f32, -1.000000_f32);
            a_p[26] = etch_f77_rt::Complex32::new(3.000000_f32, -0.250000_f32);
            a_p[27] = etch_f77_rt::Complex32::new(1.500000_f32, -3.750000_f32);
            a_p[28] = etch_f77_rt::Complex32::new(-1.250000_f32, 3.500000_f32);
            a_p[29] = etch_f77_rt::Complex32::new(-0.250000_f32, 2.000000_f32);
            a_p[30] = etch_f77_rt::Complex32::new(2.500000_f32, 3.000000_f32);
            a_p[31] = etch_f77_rt::Complex32::new(-0.750000_f32, 3.750000_f32);
            let mut a_m: i32 = 3i32;
            let mut a_boxl: f32 = 1.000000_f32;
            let res_val = traile(a_x, a_j, &a_n, &a_p, a_m, a_boxl);
            out.push_str(&format!("CASE {:2}\n", 1));
            out.push_str(&format!("     RET({:4})={:08X},{:08X}\n", 1, res_val.re.to_bits(), res_val.im.to_bits()));
        }
        // ---- CASE 2 ----
        {
            let mut a_x: f32 = -0.250000_f32;
            let mut a_j: i32 = 1i32;
            let mut a_n: Vec<i32> = vec![0i32; 2048];
            a_n[0] = 4i32;
            a_n[1] = 1i32;
            a_n[2] = 2i32;
            a_n[3] = 3i32;
            a_n[4] = 4i32;
            a_n[5] = 1i32;
            a_n[6] = 2i32;
            a_n[7] = 3i32;
            a_n[8] = 4i32;
            a_n[9] = 1i32;
            a_n[10] = 2i32;
            a_n[11] = 3i32;
            a_n[12] = 4i32;
            a_n[13] = 1i32;
            a_n[14] = 2i32;
            a_n[15] = 3i32;
            a_n[16] = 4i32;
            a_n[17] = 1i32;
            a_n[18] = 2i32;
            a_n[19] = 3i32;
            a_n[20] = 4i32;
            a_n[21] = 1i32;
            a_n[22] = 2i32;
            a_n[23] = 3i32;
            a_n[24] = 4i32;
            a_n[25] = 1i32;
            a_n[26] = 2i32;
            a_n[27] = 3i32;
            a_n[28] = 4i32;
            a_n[29] = 1i32;
            a_n[30] = 2i32;
            a_n[31] = 3i32;
            let mut a_p: Vec<etch_f77_rt::Complex32> = vec![etch_f77_rt::Complex32::new(0.0f32, 0.0f32); 2048];
            a_p[0] = etch_f77_rt::Complex32::new(-0.500000_f32, 0.500000_f32);
            a_p[1] = etch_f77_rt::Complex32::new(-0.250000_f32, 1.750000_f32);
            a_p[2] = etch_f77_rt::Complex32::new(3.500000_f32, -2.000000_f32);
            a_p[3] = etch_f77_rt::Complex32::new(-1.750000_f32, -2.500000_f32);
            a_p[4] = etch_f77_rt::Complex32::new(3.250000_f32, -2.000000_f32);
            a_p[5] = etch_f77_rt::Complex32::new(-2.500000_f32, -2.750000_f32);
            a_p[6] = etch_f77_rt::Complex32::new(0.750000_f32, -0.250000_f32);
            a_p[7] = etch_f77_rt::Complex32::new(2.000000_f32, 1.000000_f32);
            a_p[8] = etch_f77_rt::Complex32::new(1.250000_f32, -3.250000_f32);
            a_p[9] = etch_f77_rt::Complex32::new(-0.250000_f32, -2.250000_f32);
            a_p[10] = etch_f77_rt::Complex32::new(-1.750000_f32, 1.250000_f32);
            a_p[11] = etch_f77_rt::Complex32::new(2.250000_f32, -2.500000_f32);
            a_p[12] = etch_f77_rt::Complex32::new(-3.000000_f32, 2.750000_f32);
            a_p[13] = etch_f77_rt::Complex32::new(1.000000_f32, 3.750000_f32);
            a_p[14] = etch_f77_rt::Complex32::new(1.500000_f32, -0.250000_f32);
            a_p[15] = etch_f77_rt::Complex32::new(0.500000_f32, 0.250000_f32);
            a_p[16] = etch_f77_rt::Complex32::new(2.250000_f32, 3.000000_f32);
            a_p[17] = etch_f77_rt::Complex32::new(-2.500000_f32, 0.250000_f32);
            a_p[18] = etch_f77_rt::Complex32::new(-3.750000_f32, 0.750000_f32);
            a_p[19] = etch_f77_rt::Complex32::new(-2.500000_f32, 2.250000_f32);
            a_p[20] = etch_f77_rt::Complex32::new(1.500000_f32, 3.000000_f32);
            a_p[21] = etch_f77_rt::Complex32::new(1.500000_f32, 3.750000_f32);
            a_p[22] = etch_f77_rt::Complex32::new(2.250000_f32, -1.750000_f32);
            a_p[23] = etch_f77_rt::Complex32::new(3.250000_f32, -3.000000_f32);
            a_p[24] = etch_f77_rt::Complex32::new(-2.250000_f32, -2.000000_f32);
            a_p[25] = etch_f77_rt::Complex32::new(2.000000_f32, -1.500000_f32);
            a_p[26] = etch_f77_rt::Complex32::new(-2.250000_f32, 0.500000_f32);
            a_p[27] = etch_f77_rt::Complex32::new(-1.500000_f32, 0.750000_f32);
            a_p[28] = etch_f77_rt::Complex32::new(3.500000_f32, 2.750000_f32);
            a_p[29] = etch_f77_rt::Complex32::new(0.500000_f32, -2.500000_f32);
            a_p[30] = etch_f77_rt::Complex32::new(-0.750000_f32, 2.250000_f32);
            a_p[31] = etch_f77_rt::Complex32::new(1.750000_f32, -3.750000_f32);
            let mut a_m: i32 = 1i32;
            let mut a_boxl: f32 = -0.750000_f32;
            let res_val = traile(a_x, a_j, &a_n, &a_p, a_m, a_boxl);
            out.push_str(&format!("CASE {:2}\n", 2));
            out.push_str(&format!("     RET({:4})={:08X},{:08X}\n", 1, res_val.re.to_bits(), res_val.im.to_bits()));
        }
        // ---- CASE 3 ----
        {
            let mut a_x: f32 = -3.500000_f32;
            let mut a_j: i32 = 1i32;
            let mut a_n: Vec<i32> = vec![0i32; 2048];
            a_n[0] = 3i32;
            a_n[1] = 4i32;
            a_n[2] = 1i32;
            a_n[3] = 2i32;
            a_n[4] = 3i32;
            a_n[5] = 4i32;
            a_n[6] = 1i32;
            a_n[7] = 2i32;
            a_n[8] = 3i32;
            a_n[9] = 4i32;
            a_n[10] = 1i32;
            a_n[11] = 2i32;
            a_n[12] = 3i32;
            a_n[13] = 4i32;
            a_n[14] = 1i32;
            a_n[15] = 2i32;
            a_n[16] = 3i32;
            a_n[17] = 4i32;
            a_n[18] = 1i32;
            a_n[19] = 2i32;
            a_n[20] = 3i32;
            a_n[21] = 4i32;
            a_n[22] = 1i32;
            a_n[23] = 2i32;
            a_n[24] = 3i32;
            a_n[25] = 4i32;
            a_n[26] = 1i32;
            a_n[27] = 2i32;
            a_n[28] = 3i32;
            a_n[29] = 4i32;
            a_n[30] = 1i32;
            a_n[31] = 2i32;
            let mut a_p: Vec<etch_f77_rt::Complex32> = vec![etch_f77_rt::Complex32::new(0.0f32, 0.0f32); 2048];
            a_p[0] = etch_f77_rt::Complex32::new(3.750000_f32, 2.000000_f32);
            a_p[1] = etch_f77_rt::Complex32::new(-0.500000_f32, 1.500000_f32);
            a_p[2] = etch_f77_rt::Complex32::new(-1.750000_f32, -2.500000_f32);
            a_p[3] = etch_f77_rt::Complex32::new(-2.000000_f32, -1.750000_f32);
            a_p[4] = etch_f77_rt::Complex32::new(-2.250000_f32, 0.750000_f32);
            a_p[5] = etch_f77_rt::Complex32::new(-0.500000_f32, -3.250000_f32);
            a_p[6] = etch_f77_rt::Complex32::new(-3.500000_f32, -0.500000_f32);
            a_p[7] = etch_f77_rt::Complex32::new(2.500000_f32, 3.250000_f32);
            a_p[8] = etch_f77_rt::Complex32::new(2.250000_f32, -0.500000_f32);
            a_p[9] = etch_f77_rt::Complex32::new(0.750000_f32, 1.000000_f32);
            a_p[10] = etch_f77_rt::Complex32::new(-2.000000_f32, 3.250000_f32);
            a_p[11] = etch_f77_rt::Complex32::new(-2.250000_f32, 2.750000_f32);
            a_p[12] = etch_f77_rt::Complex32::new(-3.250000_f32, -1.250000_f32);
            a_p[13] = etch_f77_rt::Complex32::new(1.250000_f32, 0.250000_f32);
            a_p[14] = etch_f77_rt::Complex32::new(-0.500000_f32, -1.750000_f32);
            a_p[15] = etch_f77_rt::Complex32::new(3.750000_f32, -3.750000_f32);
            a_p[16] = etch_f77_rt::Complex32::new(1.000000_f32, -2.000000_f32);
            a_p[17] = etch_f77_rt::Complex32::new(3.000000_f32, 3.500000_f32);
            a_p[18] = etch_f77_rt::Complex32::new(0.500000_f32, -1.000000_f32);
            a_p[19] = etch_f77_rt::Complex32::new(0.250000_f32, 3.500000_f32);
            a_p[20] = etch_f77_rt::Complex32::new(-0.250000_f32, 1.000000_f32);
            a_p[21] = etch_f77_rt::Complex32::new(0.250000_f32, -3.500000_f32);
            a_p[22] = etch_f77_rt::Complex32::new(-1.250000_f32, -0.750000_f32);
            a_p[23] = etch_f77_rt::Complex32::new(0.750000_f32, -1.000000_f32);
            a_p[24] = etch_f77_rt::Complex32::new(0.250000_f32, 1.500000_f32);
            a_p[25] = etch_f77_rt::Complex32::new(2.500000_f32, -0.250000_f32);
            a_p[26] = etch_f77_rt::Complex32::new(-1.500000_f32, -3.000000_f32);
            a_p[27] = etch_f77_rt::Complex32::new(2.250000_f32, 2.250000_f32);
            a_p[28] = etch_f77_rt::Complex32::new(-0.750000_f32, -0.250000_f32);
            a_p[29] = etch_f77_rt::Complex32::new(0.750000_f32, -2.500000_f32);
            a_p[30] = etch_f77_rt::Complex32::new(-1.500000_f32, -1.000000_f32);
            a_p[31] = etch_f77_rt::Complex32::new(2.250000_f32, 0.250000_f32);
            let mut a_m: i32 = 2i32;
            let mut a_boxl: f32 = 2.750000_f32;
            let res_val = traile(a_x, a_j, &a_n, &a_p, a_m, a_boxl);
            out.push_str(&format!("CASE {:2}\n", 3));
            out.push_str(&format!("     RET({:4})={:08X},{:08X}\n", 1, res_val.re.to_bits(), res_val.im.to_bits()));
        }
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/traile.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
