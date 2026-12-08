//! Port of `vendor/nastran95/mis/smccrs.f` (`SUBROUTINE SMCCRS`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

#[allow(unused_mut, unused_variables, unused_assignments, clippy::all)]
/// Port of Fortran `SUBROUTINE SMCCRS`.
pub fn smccrs(temp: &mut [f32], zil: &[f32], ilim: i32, zol: f32) {
    let mut i: i32 = 0i32;
    i = 1;
    let __do_end_3 = ilim;
    let __do_step_3 = 1;
    while (__do_step_3 > 0 && i <= __do_end_3) || (__do_step_3 < 0 && i >= __do_end_3) {
        temp[etch_f77_rt::f_idx(i)] = temp[etch_f77_rt::f_idx(i)] + zil[etch_f77_rt::f_idx(i)] * zol;
        i = i + __do_step_3;
    }
    return;
}

#[cfg(test)]
#[allow(unused_mut)]
mod rusty_parity_tests {
    use super::*;

    #[test]
    fn smccrs_matches_gfortran_oracle_bit_exact() {
        let mut out = String::new();
        // ---- CASE 1 ----
        {
            let mut a_temp: Vec<f32> = vec![0.0f32; 2048];
            a_temp[0] = -3.000000_f32;
            a_temp[1] = 0.500000_f32;
            a_temp[2] = 1.000000_f32;
            a_temp[3] = -2.500000_f32;
            a_temp[4] = -2.750000_f32;
            a_temp[5] = -3.750000_f32;
            a_temp[6] = -2.250000_f32;
            a_temp[7] = -0.250000_f32;
            a_temp[8] = 2.750000_f32;
            a_temp[9] = 0.750000_f32;
            a_temp[10] = 1.500000_f32;
            a_temp[11] = 3.750000_f32;
            a_temp[12] = -2.750000_f32;
            a_temp[13] = -3.750000_f32;
            a_temp[14] = -2.000000_f32;
            a_temp[15] = 0.250000_f32;
            a_temp[16] = -1.500000_f32;
            a_temp[17] = -3.500000_f32;
            a_temp[18] = -3.000000_f32;
            a_temp[19] = -2.250000_f32;
            a_temp[20] = 3.500000_f32;
            a_temp[21] = -1.250000_f32;
            a_temp[22] = 1.500000_f32;
            a_temp[23] = 0.500000_f32;
            a_temp[24] = 2.250000_f32;
            a_temp[25] = 1.750000_f32;
            a_temp[26] = -3.000000_f32;
            a_temp[27] = 1.000000_f32;
            a_temp[28] = 3.250000_f32;
            a_temp[29] = 0.500000_f32;
            a_temp[30] = 3.750000_f32;
            a_temp[31] = 2.750000_f32;
            let mut a_zil: Vec<f32> = vec![0.0f32; 2048];
            a_zil[0] = -0.750000_f32;
            a_zil[1] = -3.750000_f32;
            a_zil[2] = 2.000000_f32;
            a_zil[3] = -3.750000_f32;
            a_zil[4] = -3.250000_f32;
            a_zil[5] = -2.000000_f32;
            a_zil[6] = 2.000000_f32;
            a_zil[7] = 3.500000_f32;
            a_zil[8] = -2.500000_f32;
            a_zil[9] = -1.500000_f32;
            a_zil[10] = 1.750000_f32;
            a_zil[11] = 0.500000_f32;
            a_zil[12] = -0.250000_f32;
            a_zil[13] = -2.250000_f32;
            a_zil[14] = -1.250000_f32;
            a_zil[15] = -2.250000_f32;
            a_zil[16] = -3.000000_f32;
            a_zil[17] = 2.750000_f32;
            a_zil[18] = -1.000000_f32;
            a_zil[19] = 3.250000_f32;
            a_zil[20] = 2.750000_f32;
            a_zil[21] = 0.250000_f32;
            a_zil[22] = -3.750000_f32;
            a_zil[23] = -1.250000_f32;
            a_zil[24] = 2.250000_f32;
            a_zil[25] = 1.750000_f32;
            a_zil[26] = -2.500000_f32;
            a_zil[27] = -2.000000_f32;
            a_zil[28] = -0.500000_f32;
            a_zil[29] = 2.500000_f32;
            a_zil[30] = -2.000000_f32;
            a_zil[31] = -3.500000_f32;
            let mut a_ilim: i32 = 1i32;
            let mut a_zol: f32 = -1.000000_f32;
            smccrs(&mut a_temp, &a_zil, a_ilim, a_zol);
            out.push_str(&format!("CASE {:2}\n", 1));
            for (idx0, &val) in a_temp.iter().enumerate() {
                if val == 0.0_f32 { continue; }
                out.push_str(&format!("    TEMP({:4})={:08X}\n", idx0 + 1, val.to_bits()));
            }
        }
        // ---- CASE 2 ----
        {
            let mut a_temp: Vec<f32> = vec![0.0f32; 2048];
            a_temp[0] = 0.000000_f32;
            a_temp[1] = 0.000000_f32;
            a_temp[2] = 0.000000_f32;
            a_temp[3] = -2.750000_f32;
            a_temp[4] = 2.750000_f32;
            a_temp[5] = -3.500000_f32;
            a_temp[6] = -2.750000_f32;
            a_temp[7] = -1.500000_f32;
            a_temp[8] = 1.250000_f32;
            a_temp[9] = -0.500000_f32;
            a_temp[10] = -0.500000_f32;
            a_temp[11] = 2.250000_f32;
            a_temp[12] = 0.000000_f32;
            a_temp[13] = 0.250000_f32;
            a_temp[14] = 1.500000_f32;
            a_temp[15] = -0.750000_f32;
            a_temp[16] = -3.750000_f32;
            a_temp[17] = -2.500000_f32;
            a_temp[18] = -1.750000_f32;
            a_temp[19] = -3.500000_f32;
            a_temp[20] = -2.500000_f32;
            a_temp[21] = 0.500000_f32;
            a_temp[22] = 0.750000_f32;
            a_temp[23] = -2.750000_f32;
            a_temp[24] = 2.750000_f32;
            a_temp[25] = 1.750000_f32;
            a_temp[26] = 3.500000_f32;
            a_temp[27] = -3.750000_f32;
            a_temp[28] = 0.000000_f32;
            a_temp[29] = -3.500000_f32;
            a_temp[30] = 1.500000_f32;
            a_temp[31] = 0.250000_f32;
            let mut a_zil: Vec<f32> = vec![0.0f32; 2048];
            a_zil[0] = 0.000000_f32;
            a_zil[1] = 0.000000_f32;
            a_zil[2] = 0.000000_f32;
            a_zil[3] = 2.250000_f32;
            a_zil[4] = -2.750000_f32;
            a_zil[5] = 0.250000_f32;
            a_zil[6] = 1.500000_f32;
            a_zil[7] = -1.250000_f32;
            a_zil[8] = 2.000000_f32;
            a_zil[9] = -1.000000_f32;
            a_zil[10] = 1.750000_f32;
            a_zil[11] = 3.500000_f32;
            a_zil[12] = 1.250000_f32;
            a_zil[13] = 3.000000_f32;
            a_zil[14] = -2.750000_f32;
            a_zil[15] = 3.250000_f32;
            a_zil[16] = 3.750000_f32;
            a_zil[17] = -1.750000_f32;
            a_zil[18] = 2.750000_f32;
            a_zil[19] = 1.500000_f32;
            a_zil[20] = -3.000000_f32;
            a_zil[21] = -1.750000_f32;
            a_zil[22] = 0.750000_f32;
            a_zil[23] = -1.750000_f32;
            a_zil[24] = 2.500000_f32;
            a_zil[25] = -3.000000_f32;
            a_zil[26] = -2.250000_f32;
            a_zil[27] = 1.250000_f32;
            a_zil[28] = 0.000000_f32;
            a_zil[29] = 0.250000_f32;
            a_zil[30] = -2.250000_f32;
            a_zil[31] = 0.750000_f32;
            let mut a_ilim: i32 = 1i32;
            let mut a_zol: f32 = -2.250000_f32;
            smccrs(&mut a_temp, &a_zil, a_ilim, a_zol);
            out.push_str(&format!("CASE {:2}\n", 2));
            for (idx0, &val) in a_temp.iter().enumerate() {
                if val == 0.0_f32 { continue; }
                out.push_str(&format!("    TEMP({:4})={:08X}\n", idx0 + 1, val.to_bits()));
            }
        }
        // ---- CASE 3 ----
        {
            let mut a_temp: Vec<f32> = vec![0.0f32; 2048];
            a_temp[0] = 0.250000_f32;
            a_temp[1] = -3.000000_f32;
            a_temp[2] = -3.000000_f32;
            a_temp[3] = 3.750000_f32;
            a_temp[4] = 1.750000_f32;
            a_temp[5] = -3.750000_f32;
            a_temp[6] = -2.500000_f32;
            a_temp[7] = 1.250000_f32;
            a_temp[8] = -3.250000_f32;
            a_temp[9] = 3.250000_f32;
            a_temp[10] = 3.000000_f32;
            a_temp[11] = -3.500000_f32;
            a_temp[12] = 3.750000_f32;
            a_temp[13] = 1.500000_f32;
            a_temp[14] = 1.000000_f32;
            a_temp[15] = 2.500000_f32;
            a_temp[16] = 3.500000_f32;
            a_temp[17] = 3.250000_f32;
            a_temp[18] = -0.750000_f32;
            a_temp[19] = 1.000000_f32;
            a_temp[20] = -3.750000_f32;
            a_temp[21] = 2.250000_f32;
            a_temp[22] = 1.750000_f32;
            a_temp[23] = -0.250000_f32;
            a_temp[24] = -2.250000_f32;
            a_temp[25] = -2.250000_f32;
            a_temp[26] = -2.000000_f32;
            a_temp[27] = 3.250000_f32;
            a_temp[28] = -0.500000_f32;
            a_temp[29] = 1.750000_f32;
            a_temp[30] = -2.250000_f32;
            a_temp[31] = 3.000000_f32;
            let mut a_zil: Vec<f32> = vec![0.0f32; 2048];
            a_zil[0] = -3.250000_f32;
            a_zil[1] = -2.500000_f32;
            a_zil[2] = -1.500000_f32;
            a_zil[3] = -2.000000_f32;
            a_zil[4] = -0.500000_f32;
            a_zil[5] = -1.250000_f32;
            a_zil[6] = 3.000000_f32;
            a_zil[7] = 2.000000_f32;
            a_zil[8] = 0.250000_f32;
            a_zil[9] = -1.250000_f32;
            a_zil[10] = -0.750000_f32;
            a_zil[11] = -0.750000_f32;
            a_zil[12] = -2.250000_f32;
            a_zil[13] = 3.750000_f32;
            a_zil[14] = 3.750000_f32;
            a_zil[15] = 1.000000_f32;
            a_zil[16] = -3.250000_f32;
            a_zil[17] = -2.500000_f32;
            a_zil[18] = 0.500000_f32;
            a_zil[19] = 1.000000_f32;
            a_zil[20] = -0.250000_f32;
            a_zil[21] = 2.750000_f32;
            a_zil[22] = 0.500000_f32;
            a_zil[23] = 2.500000_f32;
            a_zil[24] = -0.750000_f32;
            a_zil[25] = 1.000000_f32;
            a_zil[26] = 2.000000_f32;
            a_zil[27] = -3.000000_f32;
            a_zil[28] = 0.750000_f32;
            a_zil[29] = -3.500000_f32;
            a_zil[30] = -3.750000_f32;
            a_zil[31] = 2.250000_f32;
            let mut a_ilim: i32 = 5i32;
            let mut a_zol: f32 = 3.250000_f32;
            smccrs(&mut a_temp, &a_zil, a_ilim, a_zol);
            out.push_str(&format!("CASE {:2}\n", 3));
            for (idx0, &val) in a_temp.iter().enumerate() {
                if val == 0.0_f32 { continue; }
                out.push_str(&format!("    TEMP({:4})={:08X}\n", idx0 + 1, val.to_bits()));
            }
        }
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/smccrs.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
