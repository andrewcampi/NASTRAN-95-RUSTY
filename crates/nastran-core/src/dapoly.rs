//! Port of `vendor/nastran95/mis/dapoly.f` (`FUNCTION DAPOLY`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

#[allow(unused_mut, unused_variables, unused_assignments, clippy::all)]
/// Port of Fortran `FUNCTION DAPOLY`.
pub fn dapoly(n: i32, p: &[f64]) -> f64 {
    let mut dapoly: f64 = 0.0f64;
    let mut i: i32 = 0i32;
    let mut j: i32 = 0i32;
    let mut k: [i32; 20] = [0i32; 20];
    let mut k1: i32 = 0i32;
    let mut k2: i32 = 0i32;
    let mut kedge: [i32; 20] = [1i32, 2i32, 2i32, 3i32, 3i32, 4i32, 4i32, 5i32, 5i32, 6i32, 6i32, 7i32, 7i32, 8i32, 8i32, 9i32, 9i32, 10i32, 10i32, 1i32];
    let mut nn: i32 = 0i32;
    i = 1;
    let __do_end_17 = 2;
    let __do_step_17 = 1;
    while (__do_step_17 > 0 && i <= __do_end_17) || (__do_step_17 < 0 && i >= __do_end_17) {
        j = 1;
        let __do_end_18 = n;
        let __do_step_18 = 1;
        while (__do_step_18 > 0 && j <= __do_end_18) || (__do_step_18 < 0 && j >= __do_end_18) {
            k[etch_f77_rt::f_idx2(i, j, 2)] = kedge[etch_f77_rt::f_idx2(i, j, 2)];
            j += __do_step_18;
        }
        i += __do_step_17;
    }
    k[etch_f77_rt::f_idx2(2, n, 2)] = 1;
    dapoly = 0.0_f64;
    nn = 1;
    let __do_end_23 = n;
    let __do_step_23 = 1;
    while (__do_step_23 > 0 && nn <= __do_end_23) || (__do_step_23 < 0 && nn >= __do_end_23) {
        k1 = k[etch_f77_rt::f_idx2(1, nn, 2)];
        k2 = k[etch_f77_rt::f_idx2(2, nn, 2)];
        dapoly = dapoly +5.0e-1_f64 * (p[etch_f77_rt::f_idx2(2, k1, 2)]+p[etch_f77_rt::f_idx2(2, k2, 2)]) * (p[etch_f77_rt::f_idx2(1, k1, 2)]-p[etch_f77_rt::f_idx2(1, k2, 2)]);
        nn += __do_step_23;
    }
    return dapoly;
    dapoly
}

#[cfg(test)]
#[allow(unused_mut)]
mod rusty_parity_tests {
    use super::*;

    #[test]
    fn dapoly_matches_gfortran_oracle_bit_exact() {
        let mut out = String::new();
        // ---- CASE 1 ----
        {
            let mut a_n: i32 = 4i32;
            let mut a_p: Vec<f64> = vec![0.0f64; 2048];
            a_p[0] = -3.500000_f64;
            a_p[1] = -1.250000_f64;
            a_p[2] = 3.500000_f64;
            a_p[3] = -2.000000_f64;
            a_p[4] = 0.750000_f64;
            a_p[5] = -0.500000_f64;
            a_p[6] = 1.250000_f64;
            a_p[7] = -2.500000_f64;
            a_p[8] = -1.000000_f64;
            a_p[9] = -0.750000_f64;
            a_p[10] = -2.250000_f64;
            a_p[11] = 2.250000_f64;
            a_p[12] = -2.750000_f64;
            a_p[13] = 3.750000_f64;
            a_p[14] = -1.250000_f64;
            a_p[15] = 0.500000_f64;
            a_p[16] = -3.500000_f64;
            a_p[17] = -2.250000_f64;
            a_p[18] = 0.250000_f64;
            a_p[19] = 3.250000_f64;
            a_p[20] = -2.750000_f64;
            a_p[21] = -2.750000_f64;
            a_p[22] = -2.750000_f64;
            a_p[23] = 1.750000_f64;
            a_p[24] = 2.000000_f64;
            a_p[25] = -2.000000_f64;
            a_p[26] = -1.500000_f64;
            a_p[27] = -1.250000_f64;
            a_p[28] = -3.500000_f64;
            a_p[29] = -3.500000_f64;
            a_p[30] = -1.000000_f64;
            a_p[31] = -3.250000_f64;
            let res_val = dapoly(a_n, &a_p);
            out.push_str(&format!("CASE {:2}\n", 1));
            out.push_str(&format!("     RET({:4})={:016X}\n", 1, res_val.to_bits()));
        }
        // ---- CASE 2 ----
        {
            let mut a_n: i32 = 3i32;
            let mut a_p: Vec<f64> = vec![0.0f64; 2048];
            a_p[0] = 0.000000_f64;
            a_p[1] = 0.000000_f64;
            a_p[2] = 0.000000_f64;
            a_p[3] = 3.750000_f64;
            a_p[4] = -2.500000_f64;
            a_p[5] = 1.250000_f64;
            a_p[6] = -1.750000_f64;
            a_p[7] = -3.000000_f64;
            a_p[8] = 1.500000_f64;
            a_p[9] = 1.750000_f64;
            a_p[10] = -0.750000_f64;
            a_p[11] = 2.250000_f64;
            a_p[12] = -3.000000_f64;
            a_p[13] = 1.500000_f64;
            a_p[14] = -2.750000_f64;
            a_p[15] = -2.250000_f64;
            a_p[16] = -1.000000_f64;
            a_p[17] = 2.250000_f64;
            a_p[18] = -3.000000_f64;
            a_p[19] = 2.750000_f64;
            a_p[20] = -1.500000_f64;
            a_p[21] = 2.500000_f64;
            a_p[22] = 1.750000_f64;
            a_p[23] = 2.000000_f64;
            a_p[24] = -3.250000_f64;
            a_p[25] = -3.250000_f64;
            a_p[26] = 3.250000_f64;
            a_p[27] = 1.750000_f64;
            a_p[28] = 3.750000_f64;
            a_p[29] = -3.250000_f64;
            a_p[30] = 0.000000_f64;
            a_p[31] = 0.750000_f64;
            let res_val = dapoly(a_n, &a_p);
            out.push_str(&format!("CASE {:2}\n", 2));
            out.push_str(&format!("     RET({:4})={:016X}\n", 1, res_val.to_bits()));
        }
        // ---- CASE 3 ----
        {
            let mut a_n: i32 = 6i32;
            let mut a_p: Vec<f64> = vec![0.0f64; 2048];
            a_p[0] = 3.000000_f64;
            a_p[1] = -2.250000_f64;
            a_p[2] = 3.500000_f64;
            a_p[3] = -1.500000_f64;
            a_p[4] = -3.000000_f64;
            a_p[5] = 3.000000_f64;
            a_p[6] = -1.750000_f64;
            a_p[7] = -1.500000_f64;
            a_p[8] = 0.750000_f64;
            a_p[9] = 3.000000_f64;
            a_p[10] = -1.500000_f64;
            a_p[11] = 1.000000_f64;
            a_p[12] = 2.250000_f64;
            a_p[13] = 0.500000_f64;
            a_p[14] = -3.250000_f64;
            a_p[15] = -3.750000_f64;
            a_p[16] = 1.250000_f64;
            a_p[17] = -3.500000_f64;
            a_p[18] = 2.250000_f64;
            a_p[19] = 3.250000_f64;
            a_p[20] = 0.750000_f64;
            a_p[21] = -3.250000_f64;
            a_p[22] = -0.750000_f64;
            a_p[23] = 1.750000_f64;
            a_p[24] = -2.000000_f64;
            a_p[25] = -3.500000_f64;
            a_p[26] = -3.000000_f64;
            a_p[27] = -0.750000_f64;
            a_p[28] = -1.000000_f64;
            a_p[29] = 0.250000_f64;
            a_p[30] = 3.250000_f64;
            a_p[31] = 3.750000_f64;
            let res_val = dapoly(a_n, &a_p);
            out.push_str(&format!("CASE {:2}\n", 3));
            out.push_str(&format!("     RET({:4})={:016X}\n", 1, res_val.to_bits()));
        }
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/dapoly.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
