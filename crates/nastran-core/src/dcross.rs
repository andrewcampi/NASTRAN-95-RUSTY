//! Port of `vendor/nastran95/mis/dcross.f` (`SUBROUTINE DCROSS`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

#[allow(unused_mut, unused_variables, unused_assignments, clippy::all)]
/// Port of Fortran `SUBROUTINE DCROSS`.
pub fn dcross(x: &[f64; 3], y: &[f64; 3], z: &mut [f64; 3]) {
    z[etch_f77_rt::f_idx(1)] = x[etch_f77_rt::f_idx(2)]*y[etch_f77_rt::f_idx(3)] - x[etch_f77_rt::f_idx(3)]*y[etch_f77_rt::f_idx(2)];
    z[etch_f77_rt::f_idx(2)] = y[etch_f77_rt::f_idx(1)]*x[etch_f77_rt::f_idx(3)] - y[etch_f77_rt::f_idx(3)]*x[etch_f77_rt::f_idx(1)];
    z[etch_f77_rt::f_idx(3)] = x[etch_f77_rt::f_idx(1)]*y[etch_f77_rt::f_idx(2)] - x[etch_f77_rt::f_idx(2)]*y[etch_f77_rt::f_idx(1)];
    return;
}

#[cfg(test)]
#[allow(unused_mut)]
mod rusty_parity_tests {
    use super::*;

    #[test]
    fn dcross_matches_gfortran_oracle_bit_exact() {
        let mut out = String::new();
        // ---- CASE 1 ----
        {
            let mut a_x: [f64; 3] = [0.0f64; 3];
            a_x[0] = -0.500000_f64;
            a_x[1] = -2.000000_f64;
            a_x[2] = -2.750000_f64;
            let mut a_y: [f64; 3] = [0.0f64; 3];
            a_y[0] = 0.500000_f64;
            a_y[1] = 3.750000_f64;
            a_y[2] = 0.750000_f64;
            let mut a_z: [f64; 3] = [0.0f64; 3];
            a_z[0] = -2.500000_f64;
            a_z[1] = 3.000000_f64;
            a_z[2] = 0.750000_f64;
            dcross(&a_x, &a_y, &mut a_z);
            out.push_str(&format!("CASE {:2}\n", 1));
            for (idx0, &val) in a_z.iter().enumerate() {
                out.push_str(&format!("       Z({:4})={:016X}\n", idx0 + 1, val.to_bits()));
            }
        }
        // ---- CASE 2 ----
        {
            let mut a_x: [f64; 3] = [0.0f64; 3];
            a_x[0] = 0.000000_f64;
            a_x[1] = 0.000000_f64;
            a_x[2] = 0.000000_f64;
            let mut a_y: [f64; 3] = [0.0f64; 3];
            a_y[0] = 0.000000_f64;
            a_y[1] = 0.000000_f64;
            a_y[2] = 0.000000_f64;
            let mut a_z: [f64; 3] = [0.0f64; 3];
            a_z[0] = 0.000000_f64;
            a_z[1] = 0.000000_f64;
            a_z[2] = 0.000000_f64;
            dcross(&a_x, &a_y, &mut a_z);
            out.push_str(&format!("CASE {:2}\n", 2));
            for (idx0, &val) in a_z.iter().enumerate() {
                out.push_str(&format!("       Z({:4})={:016X}\n", idx0 + 1, val.to_bits()));
            }
        }
        // ---- CASE 3 ----
        {
            let mut a_x: [f64; 3] = [0.0f64; 3];
            a_x[0] = -1.750000_f64;
            a_x[1] = -0.750000_f64;
            a_x[2] = 0.500000_f64;
            let mut a_y: [f64; 3] = [0.0f64; 3];
            a_y[0] = -0.250000_f64;
            a_y[1] = -0.500000_f64;
            a_y[2] = 1.500000_f64;
            let mut a_z: [f64; 3] = [0.0f64; 3];
            a_z[0] = -0.500000_f64;
            a_z[1] = -3.500000_f64;
            a_z[2] = -2.250000_f64;
            dcross(&a_x, &a_y, &mut a_z);
            out.push_str(&format!("CASE {:2}\n", 3));
            for (idx0, &val) in a_z.iter().enumerate() {
                out.push_str(&format!("       Z({:4})={:016X}\n", idx0 + 1, val.to_bits()));
            }
        }
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/dcross.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
