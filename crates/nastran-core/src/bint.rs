//! Port of `vendor/nastran95/mis/bint.f` (`FUNCTION BINT`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

#[allow(unused_mut, unused_variables, unused_assignments, clippy::all)]
/// Port of Fortran `FUNCTION BINT`.
pub fn bint(i: i32, j: i32, a: f32, b: f32, iv: i32, iw: i32, r: &[f32], z: &[f32]) -> f32 {
    let mut bint: f32 = 0.0f32;
    let mut aj: f32 = 0.0f32;
    let mut aw: f32 = 0.0f32;
    let mut c1: f32 = 0.0f32;
    let mut c1p: f32 = 0.0f32;
    let mut c2: f32 = 0.0f32;
    let mut c2p: f32 = 0.0f32;
    let mut coef: f32 = 0.0f32;
    let mut ic: i32 = 0i32;
    let mut id: i32 = 0i32;
    let mut f_in: i32 = 0i32;
    let mut is1: i32 = 0i32;
    let mut is10: i32 = 0i32;
    let mut it: i32 = 0i32;
    let mut iw1: i32 = 0i32;
    let mut k: i32 = 0i32;
    let mut sp1: f32 = 0.0f32;
    let mut __do_end_8: i32 = 0;
    let mut __do_step_8: i32 = 1;
    let mut __label: i32 = 0;
    'dispatch: loop {
        match __label {
            0 => {
                bint = 0.0_f32;
                iw1 = iw + 1;
                c1p = b;
                c2p = a;
                c1 = c1p;
                c2 = c2p;
                aw = 0.0_f32;
                if r[etch_f77_rt::f_idx(i)] != 0.0e0_f32 && r[etch_f77_rt::f_idx(j)] != 0.0e0_f32 {
                    aw = f32::ln(r[etch_f77_rt::f_idx(j)]/r[etch_f77_rt::f_idx(i)]);
                }
                it = 1;
                __do_end_8 = iw1;
                __do_step_8 = 1;
                if (__do_step_8 > 0 && it <= __do_end_8) || (__do_step_8 < 0 && it >= __do_end_8) {
                    __label = 1000008;
                } else {
                    __label = 2000008;
                }
            }
            1000008 => {
                ic = iw - it + 1;
                if ic == 0 {
                    c1 = 1.0_f32;
                }
                if it == 1 {
                    c2 = 1.0_f32;
                }
                // +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
                // THE FOLLOWING CODE REPLACES REAL FUNCTION COEF
                if it == 1 {
                    __label = 20;
                    continue 'dispatch;
                }
                f_in = 1;
                id = 1;
                k = 2;
                let __do_end_23 = it;
                let __do_step_23 = 1;
                while (__do_step_23 > 0 && k <= __do_end_23) || (__do_step_23 < 0 && k >= __do_end_23) {
                    f_in = f_in*(iw-k+2);
                    id = id*(k-1);
                    k += __do_step_23;
                }
                coef = (f_in/id) as f32;
                __label = 30;
                continue 'dispatch;
            }
            20 => {
                coef = 1.0_f32;
                __label = 30;
            }
            30 => {
                // +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
                // +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
                // THE FOLLOWING CODE REPLACES REAL FUNCTION AJ
                is1 = ic+iv+1;
                if is1 == 0 {
                    __label = 60;
                    continue 'dispatch;
                }
                sp1 = (is1) as f32;
                aj = ((r[etch_f77_rt::f_idx(j)]).powi(is1)-(r[etch_f77_rt::f_idx(i)]).powi(is1)) / sp1;
                __label = 70;
                continue 'dispatch;
            }
            60 => {
                aj = aw;
                __label = 70;
            }
            70 => {
                // +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
                bint = bint + (c1).powi(ic) * aj * (c2).powi((it - 1)) * coef;
                c1 = c1p;
                c2 = c2p;
                it += __do_step_8;
                if (__do_step_8 > 0 && it <= __do_end_8) || (__do_step_8 < 0 && it >= __do_end_8) {
                    __label = 1000008;
                    continue 'dispatch;
                }
                __label = 2000008;
            }
            2000008 => {
                aw = (iw) as f32;
                bint = bint / aw;
                return bint;
            }
            _ => break,
        }
    }
    bint
}

#[cfg(test)]
#[allow(unused_mut)]
mod rusty_parity_tests {
    use super::*;

    #[test]
    fn bint_matches_gfortran_oracle_bit_exact() {
        let mut out = String::new();
        // ---- CASE 1 ----
        {
            let mut a_i: i32 = 3i32;
            let mut a_j: i32 = 1i32;
            let mut a_a: f32 = -2.250000_f32;
            let mut a_b: f32 = 0.250000_f32;
            let mut a_iv: i32 = 4i32;
            let mut a_iw: i32 = 2i32;
            let mut a_r: Vec<f32> = vec![0.0f32; 2048];
            a_r[0] = 0.750000_f32;
            a_r[1] = 1.000000_f32;
            a_r[2] = -2.500000_f32;
            a_r[3] = -3.250000_f32;
            a_r[4] = 3.500000_f32;
            a_r[5] = -1.250000_f32;
            a_r[6] = -0.500000_f32;
            a_r[7] = 3.750000_f32;
            a_r[8] = 2.000000_f32;
            a_r[9] = -2.500000_f32;
            a_r[10] = -0.500000_f32;
            a_r[11] = 2.750000_f32;
            a_r[12] = 2.000000_f32;
            a_r[13] = 3.250000_f32;
            a_r[14] = 0.250000_f32;
            a_r[15] = 3.250000_f32;
            a_r[16] = -1.500000_f32;
            a_r[17] = -1.500000_f32;
            a_r[18] = 3.250000_f32;
            a_r[19] = 2.500000_f32;
            a_r[20] = 3.750000_f32;
            a_r[21] = -3.500000_f32;
            a_r[22] = 3.250000_f32;
            a_r[23] = 3.750000_f32;
            a_r[24] = -3.250000_f32;
            a_r[25] = -2.500000_f32;
            a_r[26] = 2.750000_f32;
            a_r[27] = 1.000000_f32;
            a_r[28] = -1.750000_f32;
            a_r[29] = 0.750000_f32;
            a_r[30] = -1.250000_f32;
            a_r[31] = -1.500000_f32;
            let mut a_z: Vec<f32> = vec![0.0f32; 2048];
            a_z[0] = -2.750000_f32;
            a_z[1] = -3.500000_f32;
            a_z[2] = 1.500000_f32;
            a_z[3] = -2.500000_f32;
            a_z[4] = 2.500000_f32;
            a_z[5] = 2.000000_f32;
            a_z[6] = 2.250000_f32;
            a_z[7] = 3.000000_f32;
            a_z[8] = -0.750000_f32;
            a_z[9] = -2.000000_f32;
            a_z[10] = 3.000000_f32;
            a_z[11] = 0.750000_f32;
            a_z[12] = 1.000000_f32;
            a_z[13] = -0.750000_f32;
            a_z[14] = 0.500000_f32;
            a_z[15] = 1.000000_f32;
            a_z[16] = -2.000000_f32;
            a_z[17] = 3.000000_f32;
            a_z[18] = -2.750000_f32;
            a_z[19] = -1.500000_f32;
            a_z[20] = -0.250000_f32;
            a_z[21] = 2.500000_f32;
            a_z[22] = -0.750000_f32;
            a_z[23] = 0.750000_f32;
            a_z[24] = -3.500000_f32;
            a_z[25] = 2.500000_f32;
            a_z[26] = -0.500000_f32;
            a_z[27] = -2.000000_f32;
            a_z[28] = 0.750000_f32;
            a_z[29] = -3.750000_f32;
            a_z[30] = -0.750000_f32;
            a_z[31] = 1.000000_f32;
            let res_val = bint(a_i, a_j, a_a, a_b, a_iv, a_iw, &a_r, &a_z);
            out.push_str(&format!("CASE {:2}\n", 1));
            out.push_str(&format!("     RET({:4})={:08X}\n", 1, res_val.to_bits()));
        }
        // ---- CASE 2 ----
        {
            let mut a_i: i32 = 1i32;
            let mut a_j: i32 = 1i32;
            let mut a_a: f32 = -1.750000_f32;
            let mut a_b: f32 = -1.750000_f32;
            let mut a_iv: i32 = 1i32;
            let mut a_iw: i32 = 1i32;
            let mut a_r: Vec<f32> = vec![0.0f32; 2048];
            a_r[0] = 0.000000_f32;
            a_r[1] = 0.000000_f32;
            a_r[2] = 0.000000_f32;
            a_r[3] = 0.250000_f32;
            a_r[4] = -3.750000_f32;
            a_r[5] = -1.500000_f32;
            a_r[6] = 1.750000_f32;
            a_r[7] = 0.750000_f32;
            a_r[8] = 1.750000_f32;
            a_r[9] = -0.750000_f32;
            a_r[10] = 1.250000_f32;
            a_r[11] = -1.000000_f32;
            a_r[12] = 2.000000_f32;
            a_r[13] = -3.250000_f32;
            a_r[14] = 1.750000_f32;
            a_r[15] = -0.250000_f32;
            a_r[16] = 1.500000_f32;
            a_r[17] = 1.750000_f32;
            a_r[18] = -3.000000_f32;
            a_r[19] = -1.750000_f32;
            a_r[20] = 0.500000_f32;
            a_r[21] = -3.500000_f32;
            a_r[22] = -1.000000_f32;
            a_r[23] = 1.000000_f32;
            a_r[24] = -3.250000_f32;
            a_r[25] = -3.250000_f32;
            a_r[26] = 0.750000_f32;
            a_r[27] = 3.250000_f32;
            a_r[28] = 3.500000_f32;
            a_r[29] = 2.250000_f32;
            a_r[30] = -1.250000_f32;
            a_r[31] = 3.750000_f32;
            let mut a_z: Vec<f32> = vec![0.0f32; 2048];
            a_z[0] = 0.000000_f32;
            a_z[1] = 0.000000_f32;
            a_z[2] = 0.000000_f32;
            a_z[3] = -3.250000_f32;
            a_z[4] = -3.750000_f32;
            a_z[5] = -2.000000_f32;
            a_z[6] = 3.250000_f32;
            a_z[7] = -1.250000_f32;
            a_z[8] = 0.500000_f32;
            a_z[9] = 3.250000_f32;
            a_z[10] = -1.000000_f32;
            a_z[11] = -0.250000_f32;
            a_z[12] = -3.500000_f32;
            a_z[13] = 2.250000_f32;
            a_z[14] = -1.000000_f32;
            a_z[15] = -3.500000_f32;
            a_z[16] = 0.500000_f32;
            a_z[17] = -2.500000_f32;
            a_z[18] = 0.500000_f32;
            a_z[19] = 3.250000_f32;
            a_z[20] = -0.250000_f32;
            a_z[21] = -3.500000_f32;
            a_z[22] = -1.000000_f32;
            a_z[23] = -0.250000_f32;
            a_z[24] = -1.500000_f32;
            a_z[25] = 1.750000_f32;
            a_z[26] = -3.500000_f32;
            a_z[27] = -3.500000_f32;
            a_z[28] = -3.000000_f32;
            a_z[29] = 3.500000_f32;
            a_z[30] = 0.500000_f32;
            a_z[31] = 1.750000_f32;
            let res_val = bint(a_i, a_j, a_a, a_b, a_iv, a_iw, &a_r, &a_z);
            out.push_str(&format!("CASE {:2}\n", 2));
            out.push_str(&format!("     RET({:4})={:08X}\n", 1, res_val.to_bits()));
        }
        // ---- CASE 3 ----
        {
            let mut a_i: i32 = 5i32;
            let mut a_j: i32 = 1i32;
            let mut a_a: f32 = 3.750000_f32;
            let mut a_b: f32 = 0.500000_f32;
            let mut a_iv: i32 = 1i32;
            let mut a_iw: i32 = 2i32;
            let mut a_r: Vec<f32> = vec![0.0f32; 2048];
            a_r[0] = -1.750000_f32;
            a_r[1] = 2.500000_f32;
            a_r[2] = -0.750000_f32;
            a_r[3] = 1.500000_f32;
            a_r[4] = -0.250000_f32;
            a_r[5] = -2.000000_f32;
            a_r[6] = -3.750000_f32;
            a_r[7] = -3.250000_f32;
            a_r[8] = -3.500000_f32;
            a_r[9] = 2.750000_f32;
            a_r[10] = 3.750000_f32;
            a_r[11] = -0.750000_f32;
            a_r[12] = -0.500000_f32;
            a_r[13] = 2.750000_f32;
            a_r[14] = -1.750000_f32;
            a_r[15] = 2.000000_f32;
            a_r[16] = -2.250000_f32;
            a_r[17] = -0.750000_f32;
            a_r[18] = 1.750000_f32;
            a_r[19] = -2.000000_f32;
            a_r[20] = 3.750000_f32;
            a_r[21] = 1.500000_f32;
            a_r[22] = -2.750000_f32;
            a_r[23] = 1.000000_f32;
            a_r[24] = 0.750000_f32;
            a_r[25] = -1.750000_f32;
            a_r[26] = -2.750000_f32;
            a_r[27] = -1.500000_f32;
            a_r[28] = -0.750000_f32;
            a_r[29] = -1.750000_f32;
            a_r[30] = 2.000000_f32;
            a_r[31] = -1.250000_f32;
            let mut a_z: Vec<f32> = vec![0.0f32; 2048];
            a_z[0] = -2.750000_f32;
            a_z[1] = -2.500000_f32;
            a_z[2] = -3.750000_f32;
            a_z[3] = 1.250000_f32;
            a_z[4] = -2.000000_f32;
            a_z[5] = 2.250000_f32;
            a_z[6] = -3.750000_f32;
            a_z[7] = 1.000000_f32;
            a_z[8] = -0.750000_f32;
            a_z[9] = -2.500000_f32;
            a_z[10] = -0.500000_f32;
            a_z[11] = -3.250000_f32;
            a_z[12] = 0.250000_f32;
            a_z[13] = 3.000000_f32;
            a_z[14] = 2.250000_f32;
            a_z[15] = -0.250000_f32;
            a_z[16] = 0.250000_f32;
            a_z[17] = 2.500000_f32;
            a_z[18] = -3.000000_f32;
            a_z[19] = 0.750000_f32;
            a_z[20] = -1.500000_f32;
            a_z[21] = 3.250000_f32;
            a_z[22] = -0.750000_f32;
            a_z[23] = 0.500000_f32;
            a_z[24] = 0.750000_f32;
            a_z[25] = 2.250000_f32;
            a_z[26] = 2.000000_f32;
            a_z[27] = 3.750000_f32;
            a_z[28] = 3.250000_f32;
            a_z[29] = -3.750000_f32;
            a_z[30] = -2.750000_f32;
            a_z[31] = 1.250000_f32;
            let res_val = bint(a_i, a_j, a_a, a_b, a_iv, a_iw, &a_r, &a_z);
            out.push_str(&format!("CASE {:2}\n", 3));
            out.push_str(&format!("     RET({:4})={:08X}\n", 1, res_val.to_bits()));
        }
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/bint.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
