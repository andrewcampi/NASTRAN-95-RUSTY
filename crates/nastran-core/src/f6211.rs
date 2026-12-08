//! Port of `vendor/nastran95/mis/f6211.f` (`FUNCTION F6211`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

#[allow(unused_mut, unused_variables, unused_assignments, clippy::all)]
/// Port of Fortran `FUNCTION F6211`.
pub fn f6211(i: i32, a: f32, b: f32, x: &[f32]) -> f32 {
    let mut f6211: f32 = 0.0f32;
    let mut aaj: f32 = 0.0f32;
    let mut c1: f32 = 0.0f32;
    let mut c2: f32 = 0.0f32;
    let mut c3: f32 = 0.0f32;
    let mut j: i32 = 0i32;
    let mut xx: f32 = 0.0f32;
    let mut __label: i32 = 0;
    'dispatch: loop {
        match __label {
            0 => {
                xx = x[etch_f77_rt::f_idx(i)];
                match etch_f77_rt::arith_cmp(((b * xx)).powi(2) - (a).powi(2)) {
                    -1 => { __label = 100; }
                    0 => { __label = 1; }
                    _ => { __label = 200; }
                }
                continue 'dispatch;
            }
            1 => {
                if a != b * xx {
                    __label = 50;
                    continue 'dispatch;
                }
                f6211 = 0.5_f32* ((f32::ln(f32::abs(2.0_f32 * b * xx)))).powi(2);
                return f6211;
            }
            50 => {
                f6211 = 0.0_f32;
                return f6211;
            }
            100 => {
                f6211 = f32::ln(f32::abs(a)) * f32::ln(f32::abs(xx));
                c1 = -b * xx / a;
                c2 = 1.0_f32;
                j = 0;
                __label = 110;
            }
            110 => {
                j = j + 1;
                aaj = (j) as f32;
                c2 = c2 * c1;
                c3 = c2 / ((aaj).powi(2));
                f6211 = f6211 - c3;
                if f32::abs(c3) > 0.000001 {
                    __label = 110;
                    continue 'dispatch;
                }
                return f6211;
            }
            200 => {
                f6211 = ((f32::ln(f32::abs(b * xx))).powi(2)) / 2.0_f32;
                c1 = -a / (b * xx);
                c2 = 1.0_f32;
                j = 0;
                __label = 210;
            }
            210 => {
                j = j + 1;
                aaj = (j) as f32;
                c2 = c2 * c1;
                c3 = c2 / ((aaj).powi(2));
                f6211 = f6211 + c3;
                if f32::abs(c3) > 0.000001 {
                    __label = 210;
                    continue 'dispatch;
                }
                return f6211;
            }
            _ => break,
        }
    }
    f6211
}

#[cfg(test)]
#[allow(unused_mut)]
mod rusty_parity_tests {
    use super::*;

    #[test]
    fn f6211_matches_gfortran_oracle_bit_exact() {
        let mut out = String::new();
        // ---- CASE 1 ----
        {
            let mut a_i: i32 = 1i32;
            let mut a_a: f32 = -3.000000_f32;
            let mut a_b: f32 = 0.750000_f32;
            let mut a_x: Vec<f32> = vec![0.0f32; 2048];
            a_x[0] = 0.750000_f32;
            a_x[1] = 0.250000_f32;
            a_x[2] = -0.750000_f32;
            a_x[3] = 3.750000_f32;
            a_x[4] = 0.750000_f32;
            a_x[5] = -3.000000_f32;
            a_x[6] = -0.500000_f32;
            a_x[7] = -1.750000_f32;
            a_x[8] = 3.000000_f32;
            a_x[9] = -2.500000_f32;
            a_x[10] = -3.000000_f32;
            a_x[11] = 0.750000_f32;
            a_x[12] = -0.750000_f32;
            a_x[13] = -2.000000_f32;
            a_x[14] = 3.750000_f32;
            a_x[15] = 1.250000_f32;
            a_x[16] = 2.750000_f32;
            a_x[17] = -0.750000_f32;
            a_x[18] = -2.000000_f32;
            a_x[19] = 0.250000_f32;
            a_x[20] = 0.250000_f32;
            a_x[21] = -3.000000_f32;
            a_x[22] = 2.750000_f32;
            a_x[23] = 1.500000_f32;
            a_x[24] = -0.750000_f32;
            a_x[25] = 2.000000_f32;
            a_x[26] = 3.000000_f32;
            a_x[27] = 2.250000_f32;
            a_x[28] = 3.750000_f32;
            a_x[29] = 0.500000_f32;
            a_x[30] = 1.750000_f32;
            a_x[31] = 3.250000_f32;
            let res_val = f6211(a_i, a_a, a_b, &a_x);
            out.push_str(&format!("CASE {:2}\n", 1));
            out.push_str(&format!("     RET({:4})={:08X}\n", 1, res_val.to_bits()));
        }
        // ---- CASE 2 ----
        {
            let mut a_i: i32 = 1i32;
            let mut a_a: f32 = -0.750000_f32;
            let mut a_b: f32 = -1.000000_f32;
            let mut a_x: Vec<f32> = vec![0.0f32; 2048];
            a_x[0] = 0.000000_f32;
            a_x[1] = 0.000000_f32;
            a_x[2] = 0.000000_f32;
            a_x[3] = -3.000000_f32;
            a_x[4] = 3.750000_f32;
            a_x[5] = -1.750000_f32;
            a_x[6] = 2.500000_f32;
            a_x[7] = -1.000000_f32;
            a_x[8] = -0.250000_f32;
            a_x[9] = -2.000000_f32;
            a_x[10] = -0.500000_f32;
            a_x[11] = 2.000000_f32;
            a_x[12] = 0.250000_f32;
            a_x[13] = 2.500000_f32;
            a_x[14] = -3.750000_f32;
            a_x[15] = -1.000000_f32;
            a_x[16] = -2.750000_f32;
            a_x[17] = 1.000000_f32;
            a_x[18] = 0.500000_f32;
            a_x[19] = -1.750000_f32;
            a_x[20] = 0.000000_f32;
            a_x[21] = 1.500000_f32;
            a_x[22] = 0.500000_f32;
            a_x[23] = -0.250000_f32;
            a_x[24] = -2.250000_f32;
            a_x[25] = -2.000000_f32;
            a_x[26] = -1.750000_f32;
            a_x[27] = 0.750000_f32;
            a_x[28] = -1.750000_f32;
            a_x[29] = 1.500000_f32;
            a_x[30] = 1.750000_f32;
            a_x[31] = 0.250000_f32;
            let res_val = f6211(a_i, a_a, a_b, &a_x);
            out.push_str(&format!("CASE {:2}\n", 2));
            out.push_str(&format!("     RET({:4})={:08X}\n", 1, res_val.to_bits()));
        }
        // ---- CASE 3 ----
        {
            let mut a_i: i32 = 5i32;
            let mut a_a: f32 = -0.750000_f32;
            let mut a_b: f32 = -0.250000_f32;
            let mut a_x: Vec<f32> = vec![0.0f32; 2048];
            a_x[0] = 0.250000_f32;
            a_x[1] = 1.000000_f32;
            a_x[2] = 0.500000_f32;
            a_x[3] = -1.000000_f32;
            a_x[4] = -2.000000_f32;
            a_x[5] = -2.000000_f32;
            a_x[6] = 1.000000_f32;
            a_x[7] = 0.750000_f32;
            a_x[8] = 0.750000_f32;
            a_x[9] = 0.500000_f32;
            a_x[10] = -1.500000_f32;
            a_x[11] = -1.500000_f32;
            a_x[12] = -2.750000_f32;
            a_x[13] = 2.250000_f32;
            a_x[14] = 3.750000_f32;
            a_x[15] = 1.750000_f32;
            a_x[16] = 0.250000_f32;
            a_x[17] = -0.750000_f32;
            a_x[18] = 2.250000_f32;
            a_x[19] = 0.750000_f32;
            a_x[20] = 3.000000_f32;
            a_x[21] = 2.750000_f32;
            a_x[22] = -2.000000_f32;
            a_x[23] = 3.750000_f32;
            a_x[24] = -0.500000_f32;
            a_x[25] = 1.250000_f32;
            a_x[26] = -1.500000_f32;
            a_x[27] = 0.500000_f32;
            a_x[28] = -2.250000_f32;
            a_x[29] = 3.250000_f32;
            a_x[30] = -0.250000_f32;
            a_x[31] = -3.500000_f32;
            let res_val = f6211(a_i, a_a, a_b, &a_x);
            out.push_str(&format!("CASE {:2}\n", 3));
            out.push_str(&format!("     RET({:4})={:08X}\n", 1, res_val.to_bits()));
        }
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/f6211.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
