//! Port of `vendor/nastran95/mis/curvps.f` (`SUBROUTINE CURVPS`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

#[allow(unused_mut, unused_variables, unused_assignments, clippy::all)]
/// Port of Fortran `SUBROUTINE CURVPS`.
pub fn curvps(sigs: &[f32; 3], prin: &mut [f32; 4]) {
    let mut delta: f32 = 0.0f32;
    let mut temp: f32 = 0.0f32;
    let mut __label: i32 = 0;
    'dispatch: loop {
        match __label {
            0 => {
                temp = sigs[etch_f77_rt::f_idx(1)] - sigs[etch_f77_rt::f_idx(2)];
                prin[etch_f77_rt::f_idx(4)] = f32::sqrt(((temp/2.0_f32)).powi(2) + (sigs[etch_f77_rt::f_idx(3)]).powi(2));
                delta = ( sigs[etch_f77_rt::f_idx(1)] + sigs[etch_f77_rt::f_idx(2)] ) / 2.0_f32;
                prin[etch_f77_rt::f_idx(2)] = delta + prin[etch_f77_rt::f_idx(4)];
                prin[etch_f77_rt::f_idx(3)] = delta - prin[etch_f77_rt::f_idx(4)];
                delta = 2.0_f32 * sigs[etch_f77_rt::f_idx(3)];
                if f32::abs(delta) < 1.0e-15_f32 && f32::abs(temp) < 1.0e-15_f32 {
                    __label = 100;
                    continue 'dispatch;
                }
                prin[etch_f77_rt::f_idx(1)] = f32::atan2(delta, temp)*28.6478898e0_f32;
                return;
            }
            100 => {
                prin[etch_f77_rt::f_idx(1)] = 0.0_f32;
                return;
            }
            _ => break,
        }
    }
}

#[cfg(test)]
#[allow(unused_mut)]
mod rusty_parity_tests {
    use super::*;

    #[test]
    fn curvps_matches_gfortran_oracle_bit_exact() {
        let mut out = String::new();
        // ---- CASE 1 ----
        {
            let mut a_sigs: [f32; 3] = [0.0f32; 3];
            a_sigs[0] = 2.500000_f32;
            a_sigs[1] = -2.750000_f32;
            a_sigs[2] = 1.000000_f32;
            let mut a_prin: [f32; 4] = [0.0f32; 4];
            a_prin[0] = 2.500000_f32;
            a_prin[1] = -3.250000_f32;
            a_prin[2] = 2.000000_f32;
            a_prin[3] = 1.000000_f32;
            curvps(&a_sigs, &mut a_prin);
            out.push_str(&format!("CASE {:2}\n", 1));
            for (idx0, &val) in a_prin.iter().enumerate() {
                out.push_str(&format!("    PRIN({:4})={:08X}\n", idx0 + 1, val.to_bits()));
            }
        }
        // ---- CASE 2 ----
        {
            let mut a_sigs: [f32; 3] = [0.0f32; 3];
            a_sigs[0] = 0.000000_f32;
            a_sigs[1] = 0.000000_f32;
            a_sigs[2] = 0.000000_f32;
            let mut a_prin: [f32; 4] = [0.0f32; 4];
            a_prin[0] = 0.000000_f32;
            a_prin[1] = 0.000000_f32;
            a_prin[2] = 0.000000_f32;
            a_prin[3] = 2.250000_f32;
            curvps(&a_sigs, &mut a_prin);
            out.push_str(&format!("CASE {:2}\n", 2));
            for (idx0, &val) in a_prin.iter().enumerate() {
                out.push_str(&format!("    PRIN({:4})={:08X}\n", idx0 + 1, val.to_bits()));
            }
        }
        // ---- CASE 3 ----
        {
            let mut a_sigs: [f32; 3] = [0.0f32; 3];
            a_sigs[0] = -1.500000_f32;
            a_sigs[1] = 2.750000_f32;
            a_sigs[2] = -2.750000_f32;
            let mut a_prin: [f32; 4] = [0.0f32; 4];
            a_prin[0] = -0.250000_f32;
            a_prin[1] = -0.500000_f32;
            a_prin[2] = -0.500000_f32;
            a_prin[3] = -3.750000_f32;
            curvps(&a_sigs, &mut a_prin);
            out.push_str(&format!("CASE {:2}\n", 3));
            for (idx0, &val) in a_prin.iter().enumerate() {
                out.push_str(&format!("    PRIN({:4})={:08X}\n", idx0 + 1, val.to_bits()));
            }
        }
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/curvps.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
