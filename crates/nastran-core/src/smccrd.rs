//! Port of `vendor/nastran95/mis/smccrd.f` (`SUBROUTINE SMCCRD`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

#[allow(unused_mut, unused_variables, unused_assignments, clippy::all)]
/// Port of Fortran `SUBROUTINE SMCCRD`.
pub fn smccrd(dtemp: &mut [f64], zil: &[f64], ilim: i32, zol: f64) {
    let mut i: i32 = 0i32;
    i = 1;
    let __do_end_3 = ilim;
    let __do_step_3 = 1;
    while (__do_step_3 > 0 && i <= __do_end_3) || (__do_step_3 < 0 && i >= __do_end_3) {
        dtemp[etch_f77_rt::f_idx(i)] = dtemp[etch_f77_rt::f_idx(i)] + zil[etch_f77_rt::f_idx(i)] * zol;
        i = i + __do_step_3;
    }
    return;
}

#[cfg(test)]
#[allow(unused_mut)]
mod rusty_parity_tests {
    use super::*;

    #[test]
    fn smccrd_matches_gfortran_oracle_bit_exact() {
        let mut out = String::new();
        // ---- CASE 1 ----
        {
            let mut a_dtemp: Vec<f64> = vec![0.0f64; 2048];
            a_dtemp[0] = 0.250000_f64;
            a_dtemp[1] = 2.750000_f64;
            a_dtemp[2] = -1.750000_f64;
            a_dtemp[3] = 0.750000_f64;
            a_dtemp[4] = 0.500000_f64;
            a_dtemp[5] = 0.250000_f64;
            a_dtemp[6] = 1.250000_f64;
            a_dtemp[7] = 1.000000_f64;
            a_dtemp[8] = 3.000000_f64;
            a_dtemp[9] = -0.250000_f64;
            a_dtemp[10] = -2.500000_f64;
            a_dtemp[11] = -3.250000_f64;
            a_dtemp[12] = -0.750000_f64;
            a_dtemp[13] = -1.000000_f64;
            a_dtemp[14] = -1.000000_f64;
            a_dtemp[15] = 0.250000_f64;
            a_dtemp[16] = 1.750000_f64;
            a_dtemp[17] = -1.750000_f64;
            a_dtemp[18] = 0.250000_f64;
            a_dtemp[19] = 2.250000_f64;
            a_dtemp[20] = 1.250000_f64;
            a_dtemp[21] = -0.500000_f64;
            a_dtemp[22] = -2.000000_f64;
            a_dtemp[23] = 0.750000_f64;
            a_dtemp[24] = 1.500000_f64;
            a_dtemp[25] = -3.000000_f64;
            a_dtemp[26] = -0.750000_f64;
            a_dtemp[27] = -2.500000_f64;
            a_dtemp[28] = 1.750000_f64;
            a_dtemp[29] = -0.250000_f64;
            a_dtemp[30] = -1.250000_f64;
            a_dtemp[31] = 3.500000_f64;
            let mut a_zil: Vec<f64> = vec![0.0f64; 2048];
            a_zil[0] = 2.750000_f64;
            a_zil[1] = 0.250000_f64;
            a_zil[2] = 1.750000_f64;
            a_zil[3] = -0.750000_f64;
            a_zil[4] = -1.000000_f64;
            a_zil[5] = -0.250000_f64;
            a_zil[6] = 1.250000_f64;
            a_zil[7] = 1.500000_f64;
            a_zil[8] = -3.250000_f64;
            a_zil[9] = 3.250000_f64;
            a_zil[10] = -2.750000_f64;
            a_zil[11] = -1.250000_f64;
            a_zil[12] = 2.250000_f64;
            a_zil[13] = 0.750000_f64;
            a_zil[14] = -2.250000_f64;
            a_zil[15] = 2.750000_f64;
            a_zil[16] = 1.000000_f64;
            a_zil[17] = -1.500000_f64;
            a_zil[18] = -3.500000_f64;
            a_zil[19] = 3.000000_f64;
            a_zil[20] = -0.750000_f64;
            a_zil[21] = -3.000000_f64;
            a_zil[22] = -3.250000_f64;
            a_zil[23] = 0.750000_f64;
            a_zil[24] = -1.500000_f64;
            a_zil[25] = -1.250000_f64;
            a_zil[26] = 3.250000_f64;
            a_zil[27] = -0.250000_f64;
            a_zil[28] = 3.250000_f64;
            a_zil[29] = -1.500000_f64;
            a_zil[30] = -1.250000_f64;
            a_zil[31] = 0.750000_f64;
            let mut a_ilim: i32 = 2i32;
            let mut a_zol: f64 = 0.250000_f64;
            smccrd(&mut a_dtemp, &a_zil, a_ilim, a_zol);
            out.push_str(&format!("CASE {:2}\n", 1));
            for (idx0, &val) in a_dtemp.iter().enumerate() {
                if val == 0.0_f64 { continue; }
                out.push_str(&format!("   DTEMP({:4})={:016X}\n", idx0 + 1, val.to_bits()));
            }
        }
        // ---- CASE 2 ----
        {
            let mut a_dtemp: Vec<f64> = vec![0.0f64; 2048];
            a_dtemp[0] = 0.000000_f64;
            a_dtemp[1] = 0.000000_f64;
            a_dtemp[2] = 0.000000_f64;
            a_dtemp[3] = 2.000000_f64;
            a_dtemp[4] = -3.250000_f64;
            a_dtemp[5] = 1.250000_f64;
            a_dtemp[6] = 3.250000_f64;
            a_dtemp[7] = 0.250000_f64;
            a_dtemp[8] = 0.250000_f64;
            a_dtemp[9] = -1.750000_f64;
            a_dtemp[10] = 1.250000_f64;
            a_dtemp[11] = 2.500000_f64;
            a_dtemp[12] = -2.500000_f64;
            a_dtemp[13] = -3.500000_f64;
            a_dtemp[14] = -3.000000_f64;
            a_dtemp[15] = 3.750000_f64;
            a_dtemp[16] = -1.000000_f64;
            a_dtemp[17] = -1.750000_f64;
            a_dtemp[18] = -1.750000_f64;
            a_dtemp[19] = -3.250000_f64;
            a_dtemp[20] = 0.750000_f64;
            a_dtemp[21] = 3.750000_f64;
            a_dtemp[22] = 2.000000_f64;
            a_dtemp[23] = -3.500000_f64;
            a_dtemp[24] = -2.500000_f64;
            a_dtemp[25] = 1.750000_f64;
            a_dtemp[26] = 3.250000_f64;
            a_dtemp[27] = -1.000000_f64;
            a_dtemp[28] = -3.250000_f64;
            a_dtemp[29] = -2.500000_f64;
            a_dtemp[30] = -2.750000_f64;
            a_dtemp[31] = -2.500000_f64;
            let mut a_zil: Vec<f64> = vec![0.0f64; 2048];
            a_zil[0] = 0.000000_f64;
            a_zil[1] = 0.000000_f64;
            a_zil[2] = 0.000000_f64;
            a_zil[3] = -1.000000_f64;
            a_zil[4] = 2.750000_f64;
            a_zil[5] = 2.500000_f64;
            a_zil[6] = -2.250000_f64;
            a_zil[7] = -2.250000_f64;
            a_zil[8] = 1.500000_f64;
            a_zil[9] = -0.500000_f64;
            a_zil[10] = 2.750000_f64;
            a_zil[11] = 0.000000_f64;
            a_zil[12] = 3.500000_f64;
            a_zil[13] = -3.500000_f64;
            a_zil[14] = -0.250000_f64;
            a_zil[15] = 0.500000_f64;
            a_zil[16] = 0.000000_f64;
            a_zil[17] = -1.250000_f64;
            a_zil[18] = -2.750000_f64;
            a_zil[19] = 3.000000_f64;
            a_zil[20] = 3.000000_f64;
            a_zil[21] = 0.750000_f64;
            a_zil[22] = 0.500000_f64;
            a_zil[23] = -2.250000_f64;
            a_zil[24] = 1.000000_f64;
            a_zil[25] = 3.250000_f64;
            a_zil[26] = -1.750000_f64;
            a_zil[27] = 2.500000_f64;
            a_zil[28] = -2.500000_f64;
            a_zil[29] = -1.000000_f64;
            a_zil[30] = 2.750000_f64;
            a_zil[31] = -1.500000_f64;
            let mut a_ilim: i32 = 1i32;
            let mut a_zol: f64 = 3.750000_f64;
            smccrd(&mut a_dtemp, &a_zil, a_ilim, a_zol);
            out.push_str(&format!("CASE {:2}\n", 2));
            for (idx0, &val) in a_dtemp.iter().enumerate() {
                if val == 0.0_f64 { continue; }
                out.push_str(&format!("   DTEMP({:4})={:016X}\n", idx0 + 1, val.to_bits()));
            }
        }
        // ---- CASE 3 ----
        {
            let mut a_dtemp: Vec<f64> = vec![0.0f64; 2048];
            a_dtemp[0] = -0.750000_f64;
            a_dtemp[1] = -2.500000_f64;
            a_dtemp[2] = -1.000000_f64;
            a_dtemp[3] = -3.000000_f64;
            a_dtemp[4] = -3.000000_f64;
            a_dtemp[5] = 3.250000_f64;
            a_dtemp[6] = 0.750000_f64;
            a_dtemp[7] = 1.250000_f64;
            a_dtemp[8] = -0.500000_f64;
            a_dtemp[9] = -1.000000_f64;
            a_dtemp[10] = -2.500000_f64;
            a_dtemp[11] = 1.500000_f64;
            a_dtemp[12] = 3.500000_f64;
            a_dtemp[13] = 2.250000_f64;
            a_dtemp[14] = 0.750000_f64;
            a_dtemp[15] = -1.750000_f64;
            a_dtemp[16] = -2.000000_f64;
            a_dtemp[17] = -2.250000_f64;
            a_dtemp[18] = -3.750000_f64;
            a_dtemp[19] = -1.500000_f64;
            a_dtemp[20] = -0.500000_f64;
            a_dtemp[21] = 1.000000_f64;
            a_dtemp[22] = -3.500000_f64;
            a_dtemp[23] = -3.250000_f64;
            a_dtemp[24] = -2.000000_f64;
            a_dtemp[25] = 3.750000_f64;
            a_dtemp[26] = 2.500000_f64;
            a_dtemp[27] = -1.000000_f64;
            a_dtemp[28] = -2.750000_f64;
            a_dtemp[29] = 0.750000_f64;
            a_dtemp[30] = -0.500000_f64;
            a_dtemp[31] = 0.500000_f64;
            let mut a_zil: Vec<f64> = vec![0.0f64; 2048];
            a_zil[0] = -3.250000_f64;
            a_zil[1] = -2.750000_f64;
            a_zil[2] = 2.750000_f64;
            a_zil[3] = -1.750000_f64;
            a_zil[4] = 3.250000_f64;
            a_zil[5] = -2.250000_f64;
            a_zil[6] = 3.250000_f64;
            a_zil[7] = -1.250000_f64;
            a_zil[8] = -1.750000_f64;
            a_zil[9] = 3.250000_f64;
            a_zil[10] = -3.500000_f64;
            a_zil[11] = -2.750000_f64;
            a_zil[12] = -3.750000_f64;
            a_zil[13] = 3.250000_f64;
            a_zil[14] = -2.000000_f64;
            a_zil[15] = 2.250000_f64;
            a_zil[16] = 2.000000_f64;
            a_zil[17] = -0.500000_f64;
            a_zil[18] = -0.250000_f64;
            a_zil[19] = 2.000000_f64;
            a_zil[20] = 1.250000_f64;
            a_zil[21] = 1.500000_f64;
            a_zil[22] = 2.250000_f64;
            a_zil[23] = 1.500000_f64;
            a_zil[24] = 3.000000_f64;
            a_zil[25] = -1.250000_f64;
            a_zil[26] = -1.750000_f64;
            a_zil[27] = 1.000000_f64;
            a_zil[28] = -1.250000_f64;
            a_zil[29] = -0.250000_f64;
            a_zil[30] = -2.000000_f64;
            a_zil[31] = 1.000000_f64;
            let mut a_ilim: i32 = 1i32;
            let mut a_zol: f64 = 1.000000_f64;
            smccrd(&mut a_dtemp, &a_zil, a_ilim, a_zol);
            out.push_str(&format!("CASE {:2}\n", 3));
            for (idx0, &val) in a_dtemp.iter().enumerate() {
                if val == 0.0_f64 { continue; }
                out.push_str(&format!("   DTEMP({:4})={:016X}\n", idx0 + 1, val.to_bits()));
            }
        }
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/smccrd.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
