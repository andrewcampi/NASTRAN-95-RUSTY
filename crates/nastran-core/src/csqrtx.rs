//! Port of `vendor/nastran95/mis/csqrtx.f` (`SUBROUTINE CSQRTX`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

#[allow(unused_mut, unused_variables, unused_assignments, clippy::all)]
/// Port of Fortran `SUBROUTINE CSQRTX`.
pub fn csqrtx(xx: &[f64; 2], y: &mut [f64; 2]) {
    let mut r: f64 = 0.0f64;
    let mut x: [f64; 2] = [0.0f64; 2];
    x[etch_f77_rt::f_idx(1)] = xx[etch_f77_rt::f_idx(1)];
    x[etch_f77_rt::f_idx(2)] = xx[etch_f77_rt::f_idx(2)];
    r = f64::sqrt((x[etch_f77_rt::f_idx(1)]).powi(2)+(x[etch_f77_rt::f_idx(2)]).powi(2));
    y[etch_f77_rt::f_idx(1)] = f64::sqrt(f64::abs(x[etch_f77_rt::f_idx(1)]+r)/2.0_f64);
    y[etch_f77_rt::f_idx(2)] = f64::sqrt(f64::abs(-x[etch_f77_rt::f_idx(1)]+r)/2.0_f64);
    if x[etch_f77_rt::f_idx(2)] == 0.0e0_f64 {
        return;
    }
    y[etch_f77_rt::f_idx(2)] = etch_f77_rt::f_dsign(y[etch_f77_rt::f_idx(2)], x[etch_f77_rt::f_idx(2)]);
    return;
}

#[cfg(test)]
#[allow(unused_mut)]
mod rusty_parity_tests {
    use super::*;

    #[test]
    fn csqrtx_matches_gfortran_oracle_bit_exact() {
        let mut out = String::new();
        // ---- CASE 1 ----
        {
            let mut a_xx: [f64; 2] = [0.0f64; 2];
            a_xx[0] = -0.500000_f64;
            a_xx[1] = -1.250000_f64;
            let mut a_y: [f64; 2] = [0.0f64; 2];
            a_y[0] = -2.750000_f64;
            a_y[1] = 3.750000_f64;
            csqrtx(&a_xx, &mut a_y);
            out.push_str(&format!("CASE {:2}\n", 1));
            for (idx0, &val) in a_y.iter().enumerate() {
                out.push_str(&format!("       Y({:4})={:016X}\n", idx0 + 1, val.to_bits()));
            }
        }
        // ---- CASE 2 ----
        {
            let mut a_xx: [f64; 2] = [0.0f64; 2];
            a_xx[0] = 0.000000_f64;
            a_xx[1] = 0.000000_f64;
            let mut a_y: [f64; 2] = [0.0f64; 2];
            a_y[0] = 0.000000_f64;
            a_y[1] = 0.000000_f64;
            csqrtx(&a_xx, &mut a_y);
            out.push_str(&format!("CASE {:2}\n", 2));
            for (idx0, &val) in a_y.iter().enumerate() {
                out.push_str(&format!("       Y({:4})={:016X}\n", idx0 + 1, val.to_bits()));
            }
        }
        // ---- CASE 3 ----
        {
            let mut a_xx: [f64; 2] = [0.0f64; 2];
            a_xx[0] = -2.500000_f64;
            a_xx[1] = 1.500000_f64;
            let mut a_y: [f64; 2] = [0.0f64; 2];
            a_y[0] = 1.000000_f64;
            a_y[1] = 0.750000_f64;
            csqrtx(&a_xx, &mut a_y);
            out.push_str(&format!("CASE {:2}\n", 3));
            for (idx0, &val) in a_y.iter().enumerate() {
                out.push_str(&format!("       Y({:4})={:016X}\n", idx0 + 1, val.to_bits()));
            }
        }
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/csqrtx.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
