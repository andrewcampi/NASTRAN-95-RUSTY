//! Port of `vendor/nastran95/mis/apdf.f` (`FUNCTION APDF`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

#[allow(unused_mut, unused_variables, unused_assignments, clippy::all)]
/// Port of Fortran `FUNCTION APDF`.
pub fn apdf(f: &[f32], f_in: i32, ns: i32) -> f32 {
    let mut apdf: f32 = 0.0f32;
    // IF (NS .EQ. 0) GO TO 10
    // APDF = FLOAT(IN-1)/FLOAT(NS)
    // RETURN
    // 10 APDF = F(IN)
    // RETURN
    apdf = f[etch_f77_rt::f_idx(f_in)];
    if ns != 0 {
        apdf = ((f_in-1) as f32)/((ns) as f32);
    }
    return apdf;
}

#[cfg(test)]
#[allow(unused_mut)]
mod rusty_parity_tests {
    use super::*;

    #[test]
    fn apdf_matches_gfortran_oracle_bit_exact() {
        let mut out = String::new();
        // ---- CASE 1 ----
        {
            let mut a_f: Vec<f32> = vec![0.0f32; 2048];
            a_f[0] = -2.750000_f32;
            a_f[1] = -1.750000_f32;
            a_f[2] = 2.000000_f32;
            a_f[3] = -3.000000_f32;
            a_f[4] = 0.250000_f32;
            a_f[5] = 1.750000_f32;
            a_f[6] = -1.500000_f32;
            a_f[7] = -0.500000_f32;
            a_f[8] = -2.500000_f32;
            a_f[9] = 3.500000_f32;
            a_f[10] = 3.000000_f32;
            a_f[11] = -2.250000_f32;
            a_f[12] = -0.250000_f32;
            a_f[13] = -1.000000_f32;
            a_f[14] = 3.750000_f32;
            a_f[15] = -1.750000_f32;
            a_f[16] = 0.500000_f32;
            a_f[17] = 1.500000_f32;
            a_f[18] = -0.500000_f32;
            a_f[19] = 3.500000_f32;
            a_f[20] = 1.000000_f32;
            a_f[21] = -3.750000_f32;
            a_f[22] = -1.500000_f32;
            a_f[23] = -0.250000_f32;
            a_f[24] = -1.250000_f32;
            a_f[25] = 1.000000_f32;
            a_f[26] = 2.500000_f32;
            a_f[27] = 0.750000_f32;
            a_f[28] = -3.000000_f32;
            a_f[29] = 0.250000_f32;
            a_f[30] = 3.250000_f32;
            a_f[31] = 3.250000_f32;
            let mut a_f_in: i32 = 1i32;
            let mut a_ns: i32 = 4i32;
            let res_val = apdf(&a_f, a_f_in, a_ns);
            out.push_str(&format!("CASE {:2}\n", 1));
            out.push_str(&format!("     RET({:4})={:08X}\n", 1, res_val.to_bits()));
        }
        // ---- CASE 2 ----
        {
            let mut a_f: Vec<f32> = vec![0.0f32; 2048];
            a_f[0] = 0.000000_f32;
            a_f[1] = 0.000000_f32;
            a_f[2] = 0.000000_f32;
            a_f[3] = -3.000000_f32;
            a_f[4] = 3.250000_f32;
            a_f[5] = -2.500000_f32;
            a_f[6] = 1.250000_f32;
            a_f[7] = 1.250000_f32;
            a_f[8] = -2.000000_f32;
            a_f[9] = 2.750000_f32;
            a_f[10] = 2.000000_f32;
            a_f[11] = 0.250000_f32;
            a_f[12] = 2.250000_f32;
            a_f[13] = 2.000000_f32;
            a_f[14] = 1.250000_f32;
            a_f[15] = -2.000000_f32;
            a_f[16] = -2.500000_f32;
            a_f[17] = -3.250000_f32;
            a_f[18] = -2.500000_f32;
            a_f[19] = 1.000000_f32;
            a_f[20] = 2.000000_f32;
            a_f[21] = 1.750000_f32;
            a_f[22] = -3.250000_f32;
            a_f[23] = 1.000000_f32;
            a_f[24] = 3.500000_f32;
            a_f[25] = 0.000000_f32;
            a_f[26] = 1.000000_f32;
            a_f[27] = 1.250000_f32;
            a_f[28] = 2.000000_f32;
            a_f[29] = 1.000000_f32;
            a_f[30] = 3.250000_f32;
            a_f[31] = 0.000000_f32;
            let mut a_f_in: i32 = 1i32;
            let mut a_ns: i32 = 1i32;
            let res_val = apdf(&a_f, a_f_in, a_ns);
            out.push_str(&format!("CASE {:2}\n", 2));
            out.push_str(&format!("     RET({:4})={:08X}\n", 1, res_val.to_bits()));
        }
        // ---- CASE 3 ----
        {
            let mut a_f: Vec<f32> = vec![0.0f32; 2048];
            a_f[0] = -0.250000_f32;
            a_f[1] = 0.750000_f32;
            a_f[2] = -3.000000_f32;
            a_f[3] = -2.000000_f32;
            a_f[4] = -3.750000_f32;
            a_f[5] = -0.500000_f32;
            a_f[6] = 0.750000_f32;
            a_f[7] = 1.500000_f32;
            a_f[8] = 3.750000_f32;
            a_f[9] = -1.000000_f32;
            a_f[10] = 3.500000_f32;
            a_f[11] = -1.250000_f32;
            a_f[12] = 3.250000_f32;
            a_f[13] = 0.250000_f32;
            a_f[14] = 0.500000_f32;
            a_f[15] = 0.750000_f32;
            a_f[16] = -3.000000_f32;
            a_f[17] = -2.750000_f32;
            a_f[18] = 1.500000_f32;
            a_f[19] = 2.000000_f32;
            a_f[20] = -2.500000_f32;
            a_f[21] = -3.250000_f32;
            a_f[22] = 2.000000_f32;
            a_f[23] = -3.500000_f32;
            a_f[24] = 1.750000_f32;
            a_f[25] = 3.250000_f32;
            a_f[26] = 2.000000_f32;
            a_f[27] = 3.500000_f32;
            a_f[28] = 1.500000_f32;
            a_f[29] = -1.000000_f32;
            a_f[30] = 0.500000_f32;
            a_f[31] = -3.750000_f32;
            let mut a_f_in: i32 = 3i32;
            let mut a_ns: i32 = 4i32;
            let res_val = apdf(&a_f, a_f_in, a_ns);
            out.push_str(&format!("CASE {:2}\n", 3));
            out.push_str(&format!("     RET({:4})={:08X}\n", 1, res_val.to_bits()));
        }
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/apdf.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
