//! Port of `vendor/nastran95/mis/angtrs.f` (`SUBROUTINE ANGTRS`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

#[allow(unused_mut, unused_variables, unused_assignments, unused_parens, clippy::all)]
fn angtrs_impl(__entry: i32, theta: f32, k: i32, trans: &mut [f32], thetad: f64, trand: &mut [f64]) {
    let mut i: i32 = 0i32;
    let mut __label: i32 = __entry;
    'dispatch: loop {
        match __label {
            0 => {
                i = 1;
                let __do_end_14 = 9;
                let __do_step_14 = 1;
                while (__do_step_14 > 0 && i <= __do_end_14) || (__do_step_14 < 0 && i >= __do_end_14) {
                    trans[etch_f77_rt::f_idx(i)] = 0.0_f32;
                    i = i + __do_step_14;
                }
                trans[etch_f77_rt::f_idx(1)] = f32::cos(theta);
                trans[etch_f77_rt::f_idx(2)] = f32::sin(theta);
                trans[etch_f77_rt::f_idx(4)] = -trans[etch_f77_rt::f_idx(2)];
                trans[etch_f77_rt::f_idx(5)] = trans[etch_f77_rt::f_idx(1)];
                trans[etch_f77_rt::f_idx(9)] = 1.0_f32;
                if k != 1 {
                    __label = 30;
                    continue 'dispatch;
                }
                trans[etch_f77_rt::f_idx(2)] = -trans[etch_f77_rt::f_idx(2)];
                trans[etch_f77_rt::f_idx(4)] = -trans[etch_f77_rt::f_idx(4)];
                return;
            }
            3000000 => {
                i = 1;
                let __do_end_33 = 9;
                let __do_step_33 = 1;
                while (__do_step_33 > 0 && i <= __do_end_33) || (__do_step_33 < 0 && i >= __do_end_33) {
                    trand[etch_f77_rt::f_idx(i)] = 0.0e0_f64;
                    i = i + __do_step_33;
                }
                trand[etch_f77_rt::f_idx(1)] = f64::cos(thetad);
                trand[etch_f77_rt::f_idx(2)] = f64::sin(thetad);
                trand[etch_f77_rt::f_idx(4)] = -trand[etch_f77_rt::f_idx(2)];
                trand[etch_f77_rt::f_idx(5)] = trand[etch_f77_rt::f_idx(1)];
                trand[etch_f77_rt::f_idx(9)] = 1.0e0_f64;
                if k != 1 {
                    __label = 30;
                    continue 'dispatch;
                }
                trand[etch_f77_rt::f_idx(2)] = -trand[etch_f77_rt::f_idx(2)];
                trand[etch_f77_rt::f_idx(4)] = -trand[etch_f77_rt::f_idx(4)];
                __label = 30;
            }
            30 => {
                return;
            }
            _ => break,
        }
    }
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_parens, clippy::all)]
/// Port of Fortran `SUBROUTINE ANGTRS`.
pub fn angtrs(theta: f32, k: i32, trans: &mut [f32]) {
    let mut _unused_trand: [f64; 1] = [0.0f64; 1];
    angtrs_impl(0, theta, k, trans, 0.0f64, &mut _unused_trand)
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_parens, clippy::all)]
/// Port of Fortran `ENTRY ANGTRD` (inside `ANGTRS`).
pub fn angtrd(thetad: f64, k: i32, trand: &mut [f64]) {
    let mut _unused_trans: [f32; 1] = [0.0f32; 1];
    angtrs_impl(3000000, 0.0f32, k, &mut _unused_trans, thetad, trand)
}

#[cfg(test)]
#[allow(unused_mut)]
mod rusty_parity_tests {
    use super::*;

    #[test]
    fn angtrs_matches_gfortran_oracle_bit_exact() {
        let mut out = String::new();
        // ---- CASE 1 ----
        {
            let mut a_theta: f32 = 2.500000_f32;
            let mut a_k: i32 = 3i32;
            let mut a_trans: Vec<f32> = vec![0.0f32; 2048];
            a_trans[0] = -3.250000_f32;
            a_trans[1] = 0.750000_f32;
            a_trans[2] = -2.250000_f32;
            a_trans[3] = -0.750000_f32;
            a_trans[4] = -1.250000_f32;
            a_trans[5] = 0.500000_f32;
            a_trans[6] = -3.500000_f32;
            a_trans[7] = 2.250000_f32;
            a_trans[8] = 0.750000_f32;
            a_trans[9] = 2.500000_f32;
            a_trans[10] = -0.500000_f32;
            a_trans[11] = 3.250000_f32;
            a_trans[12] = 1.500000_f32;
            a_trans[13] = 1.750000_f32;
            a_trans[14] = 1.500000_f32;
            a_trans[15] = -3.000000_f32;
            a_trans[16] = 2.000000_f32;
            a_trans[17] = 0.500000_f32;
            a_trans[18] = -0.250000_f32;
            a_trans[19] = 2.250000_f32;
            a_trans[20] = 0.250000_f32;
            a_trans[21] = 2.750000_f32;
            a_trans[22] = 1.500000_f32;
            a_trans[23] = -0.250000_f32;
            a_trans[24] = -0.250000_f32;
            a_trans[25] = 1.250000_f32;
            a_trans[26] = 0.750000_f32;
            a_trans[27] = 0.500000_f32;
            a_trans[28] = 3.000000_f32;
            a_trans[29] = -2.000000_f32;
            a_trans[30] = -3.500000_f32;
            a_trans[31] = 0.250000_f32;
            angtrs(a_theta, a_k, &mut a_trans);
            out.push_str(&format!("CASE {:2}\n", 1));
            for (idx0, &val) in a_trans.iter().enumerate() {
                if val == 0.0_f32 { continue; }
                out.push_str(&format!("   TRANS({:4})={:08X}\n", idx0 + 1, val.to_bits()));
            }
        }
        // ---- CASE 2 ----
        {
            let mut a_theta: f32 = 0.250000_f32;
            let mut a_k: i32 = 1i32;
            let mut a_trans: Vec<f32> = vec![0.0f32; 2048];
            a_trans[0] = 0.000000_f32;
            a_trans[1] = 0.000000_f32;
            a_trans[2] = 0.000000_f32;
            a_trans[3] = -0.500000_f32;
            a_trans[4] = 2.500000_f32;
            a_trans[5] = -3.250000_f32;
            a_trans[6] = 2.250000_f32;
            a_trans[7] = 2.500000_f32;
            a_trans[8] = 1.500000_f32;
            a_trans[9] = -2.500000_f32;
            a_trans[10] = 1.500000_f32;
            a_trans[11] = 1.000000_f32;
            a_trans[12] = 3.500000_f32;
            a_trans[13] = -0.750000_f32;
            a_trans[14] = 0.000000_f32;
            a_trans[15] = -3.000000_f32;
            a_trans[16] = 2.750000_f32;
            a_trans[17] = -0.500000_f32;
            a_trans[18] = 1.250000_f32;
            a_trans[19] = 3.000000_f32;
            a_trans[20] = -1.000000_f32;
            a_trans[21] = 1.000000_f32;
            a_trans[22] = -3.000000_f32;
            a_trans[23] = 0.250000_f32;
            a_trans[24] = -3.000000_f32;
            a_trans[25] = -2.750000_f32;
            a_trans[26] = 1.000000_f32;
            a_trans[27] = 0.500000_f32;
            a_trans[28] = 3.500000_f32;
            a_trans[29] = 0.500000_f32;
            a_trans[30] = -2.500000_f32;
            a_trans[31] = -3.000000_f32;
            angtrs(a_theta, a_k, &mut a_trans);
            out.push_str(&format!("CASE {:2}\n", 2));
            for (idx0, &val) in a_trans.iter().enumerate() {
                if val == 0.0_f32 { continue; }
                out.push_str(&format!("   TRANS({:4})={:08X}\n", idx0 + 1, val.to_bits()));
            }
        }
        // ---- CASE 3 ----
        {
            let mut a_theta: f32 = 0.750000_f32;
            let mut a_k: i32 = 1i32;
            let mut a_trans: Vec<f32> = vec![0.0f32; 2048];
            a_trans[0] = -2.750000_f32;
            a_trans[1] = -3.750000_f32;
            a_trans[2] = 0.750000_f32;
            a_trans[3] = -2.000000_f32;
            a_trans[4] = 3.000000_f32;
            a_trans[5] = -1.500000_f32;
            a_trans[6] = -1.000000_f32;
            a_trans[7] = -2.750000_f32;
            a_trans[8] = -0.500000_f32;
            a_trans[9] = -3.250000_f32;
            a_trans[10] = -3.000000_f32;
            a_trans[11] = -3.000000_f32;
            a_trans[12] = -3.500000_f32;
            a_trans[13] = -3.000000_f32;
            a_trans[14] = -2.750000_f32;
            a_trans[15] = -0.250000_f32;
            a_trans[16] = -2.750000_f32;
            a_trans[17] = 3.500000_f32;
            a_trans[18] = 3.500000_f32;
            a_trans[19] = 3.750000_f32;
            a_trans[20] = 2.500000_f32;
            a_trans[21] = 1.750000_f32;
            a_trans[22] = 0.750000_f32;
            a_trans[23] = 1.250000_f32;
            a_trans[24] = -2.000000_f32;
            a_trans[25] = -3.250000_f32;
            a_trans[26] = -2.750000_f32;
            a_trans[27] = -2.500000_f32;
            a_trans[28] = 2.750000_f32;
            a_trans[29] = -3.500000_f32;
            a_trans[30] = 3.500000_f32;
            a_trans[31] = 2.000000_f32;
            angtrs(a_theta, a_k, &mut a_trans);
            out.push_str(&format!("CASE {:2}\n", 3));
            for (idx0, &val) in a_trans.iter().enumerate() {
                if val == 0.0_f32 { continue; }
                out.push_str(&format!("   TRANS({:4})={:08X}\n", idx0 + 1, val.to_bits()));
            }
        }
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/angtrs.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
