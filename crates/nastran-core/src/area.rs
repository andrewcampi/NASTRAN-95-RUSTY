//! Port of `vendor/nastran95/mis/area.f` (`FUNCTION AREA`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

#[allow(unused_mut, unused_variables, unused_assignments, clippy::all)]
/// Port of Fortran `FUNCTION AREA`.
pub fn area(g: &[f32], i: i32, j: i32, k: i32) -> f32 {
    let mut area: f32 = 0.0f32;
    area = 0.5_f32*f32::sqrt((((g[etch_f77_rt::f_idx(j+2)]-g[etch_f77_rt::f_idx(i+2)])*(g[etch_f77_rt::f_idx(k+3)]-g[etch_f77_rt::f_idx(i+3)])-(g[etch_f77_rt::f_idx(j+3)]-g[etch_f77_rt::f_idx(i+3)])*(g[etch_f77_rt::f_idx(k+2)]-g[etch_f77_rt::f_idx(i+2)]))).powi(2)+(((g[etch_f77_rt::f_idx(j+3)]-g[etch_f77_rt::f_idx(i+3)])*(g[etch_f77_rt::f_idx(k+1)]-g[etch_f77_rt::f_idx(i+1)])-(g[etch_f77_rt::f_idx(j+1)]-g[etch_f77_rt::f_idx(i+1)])*(g[etch_f77_rt::f_idx(k+3)]-g[etch_f77_rt::f_idx(i+3)]))).powi(2)+(((g[etch_f77_rt::f_idx(j+1)]-g[etch_f77_rt::f_idx(i+1)])*(g[etch_f77_rt::f_idx(k+2)]-g[etch_f77_rt::f_idx(i+2)])-(g[etch_f77_rt::f_idx(j+2)]-g[etch_f77_rt::f_idx(i+2)])*(g[etch_f77_rt::f_idx(k+1)]-g[etch_f77_rt::f_idx(i+1)]))).powi(2));
    return area;
}

#[cfg(test)]
#[allow(unused_mut)]
mod rusty_parity_tests {
    use super::*;

    #[test]
    fn area_matches_gfortran_oracle_bit_exact() {
        let mut out = String::new();
        // ---- CASE 1 ----
        {
            let mut a_g: Vec<f32> = vec![0.0f32; 2048];
            a_g[0] = 2.500000_f32;
            a_g[1] = 1.500000_f32;
            a_g[2] = 1.250000_f32;
            a_g[3] = 1.500000_f32;
            a_g[4] = -2.250000_f32;
            a_g[5] = 3.250000_f32;
            a_g[6] = 2.250000_f32;
            a_g[7] = 2.250000_f32;
            a_g[8] = 2.250000_f32;
            a_g[9] = -1.500000_f32;
            a_g[10] = -1.500000_f32;
            a_g[11] = 2.750000_f32;
            a_g[12] = 3.500000_f32;
            a_g[13] = 2.750000_f32;
            a_g[14] = -0.750000_f32;
            a_g[15] = -2.000000_f32;
            a_g[16] = 0.250000_f32;
            a_g[17] = -1.750000_f32;
            a_g[18] = 2.000000_f32;
            a_g[19] = 2.500000_f32;
            a_g[20] = 3.250000_f32;
            a_g[21] = 0.750000_f32;
            a_g[22] = -1.500000_f32;
            a_g[23] = 0.500000_f32;
            a_g[24] = -1.000000_f32;
            a_g[25] = 3.500000_f32;
            a_g[26] = 2.750000_f32;
            a_g[27] = 1.000000_f32;
            a_g[28] = -2.500000_f32;
            a_g[29] = 2.500000_f32;
            a_g[30] = -1.750000_f32;
            a_g[31] = 3.500000_f32;
            let mut a_i: i32 = 3i32;
            let mut a_j: i32 = 3i32;
            let mut a_k: i32 = 4i32;
            let res_val = area(&a_g, a_i, a_j, a_k);
            out.push_str(&format!("CASE {:2}\n", 1));
            out.push_str(&format!("     RET({:4})={:08X}\n", 1, res_val.to_bits()));
        }
        // ---- CASE 2 ----
        {
            let mut a_g: Vec<f32> = vec![0.0f32; 2048];
            a_g[0] = 0.000000_f32;
            a_g[1] = 0.000000_f32;
            a_g[2] = 0.000000_f32;
            a_g[3] = 1.750000_f32;
            a_g[4] = 2.750000_f32;
            a_g[5] = 3.500000_f32;
            a_g[6] = 3.250000_f32;
            a_g[7] = -3.000000_f32;
            a_g[8] = 2.250000_f32;
            a_g[9] = 0.750000_f32;
            a_g[10] = -3.250000_f32;
            a_g[11] = 1.500000_f32;
            a_g[12] = 3.500000_f32;
            a_g[13] = -0.500000_f32;
            a_g[14] = -3.750000_f32;
            a_g[15] = -3.250000_f32;
            a_g[16] = 0.750000_f32;
            a_g[17] = -3.500000_f32;
            a_g[18] = 3.500000_f32;
            a_g[19] = 3.000000_f32;
            a_g[20] = 3.750000_f32;
            a_g[21] = -0.500000_f32;
            a_g[22] = 2.750000_f32;
            a_g[23] = 3.250000_f32;
            a_g[24] = 0.250000_f32;
            a_g[25] = 2.250000_f32;
            a_g[26] = -3.000000_f32;
            a_g[27] = -0.750000_f32;
            a_g[28] = 1.750000_f32;
            a_g[29] = 2.250000_f32;
            a_g[30] = -1.750000_f32;
            a_g[31] = -0.250000_f32;
            let mut a_i: i32 = 1i32;
            let mut a_j: i32 = 1i32;
            let mut a_k: i32 = 1i32;
            let res_val = area(&a_g, a_i, a_j, a_k);
            out.push_str(&format!("CASE {:2}\n", 2));
            out.push_str(&format!("     RET({:4})={:08X}\n", 1, res_val.to_bits()));
        }
        // ---- CASE 3 ----
        {
            let mut a_g: Vec<f32> = vec![0.0f32; 2048];
            a_g[0] = 1.250000_f32;
            a_g[1] = -1.500000_f32;
            a_g[2] = 0.250000_f32;
            a_g[3] = 0.750000_f32;
            a_g[4] = 3.000000_f32;
            a_g[5] = 0.500000_f32;
            a_g[6] = -0.250000_f32;
            a_g[7] = 2.250000_f32;
            a_g[8] = -2.250000_f32;
            a_g[9] = 0.750000_f32;
            a_g[10] = -2.250000_f32;
            a_g[11] = -0.500000_f32;
            a_g[12] = -2.500000_f32;
            a_g[13] = 0.250000_f32;
            a_g[14] = -2.250000_f32;
            a_g[15] = -1.250000_f32;
            a_g[16] = 3.500000_f32;
            a_g[17] = -2.250000_f32;
            a_g[18] = 2.750000_f32;
            a_g[19] = -2.750000_f32;
            a_g[20] = -2.750000_f32;
            a_g[21] = -1.500000_f32;
            a_g[22] = 3.750000_f32;
            a_g[23] = -3.000000_f32;
            a_g[24] = 3.250000_f32;
            a_g[25] = 3.750000_f32;
            a_g[26] = -2.500000_f32;
            a_g[27] = 3.750000_f32;
            a_g[28] = -2.750000_f32;
            a_g[29] = -0.500000_f32;
            a_g[30] = -0.750000_f32;
            a_g[31] = -0.500000_f32;
            let mut a_i: i32 = 3i32;
            let mut a_j: i32 = 3i32;
            let mut a_k: i32 = 4i32;
            let res_val = area(&a_g, a_i, a_j, a_k);
            out.push_str(&format!("CASE {:2}\n", 3));
            out.push_str(&format!("     RET({:4})={:08X}\n", 1, res_val.to_bits()));
        }
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/area.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
