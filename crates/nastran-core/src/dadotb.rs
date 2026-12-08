//! Port of `vendor/nastran95/mis/dadotb.f` (`FUNCTION DADOTB`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

#[allow(unused_mut, unused_variables, unused_assignments, clippy::all)]
/// Port of Fortran `FUNCTION DADOTB`.
pub fn dadotb(a: &[f64], b: &[f64]) -> f64 {
    let mut dadotb: f64 = 0.0f64;
    // *****
    // DOUBLE PRECISION VERSION
    // DOT PRODUCT  A . B
    // *****
    dadotb = a[etch_f77_rt::f_idx(1)]*b[etch_f77_rt::f_idx(1)] + a[etch_f77_rt::f_idx(2)]*b[etch_f77_rt::f_idx(2)] + a[etch_f77_rt::f_idx(3)]*b[etch_f77_rt::f_idx(3)];
    return dadotb;
}

#[cfg(test)]
#[allow(unused_mut)]
mod rusty_parity_tests {
    use super::*;

    #[test]
    fn dadotb_matches_gfortran_oracle_bit_exact() {
        let mut out = String::new();
        // ---- CASE 1 ----
        {
            let mut a_a: [f64; 3] = [0.0f64; 3];
            a_a[0] = -0.500000_f64;
            a_a[1] = -2.000000_f64;
            a_a[2] = -3.500000_f64;
            let mut a_b: [f64; 3] = [0.0f64; 3];
            a_b[0] = 0.750000_f64;
            a_b[1] = 1.250000_f64;
            a_b[2] = -1.250000_f64;
            let res_val = dadotb(&a_a, &a_b);
            out.push_str(&format!("CASE {:2}\n", 1));
            out.push_str(&format!("     RET({:4})={:016X}\n", 1, res_val.to_bits()));
        }
        // ---- CASE 2 ----
        {
            let mut a_a: [f64; 3] = [0.0f64; 3];
            a_a[0] = 0.000000_f64;
            a_a[1] = 0.000000_f64;
            a_a[2] = 0.000000_f64;
            let mut a_b: [f64; 3] = [0.0f64; 3];
            a_b[0] = 0.000000_f64;
            a_b[1] = 0.000000_f64;
            a_b[2] = 0.000000_f64;
            let res_val = dadotb(&a_a, &a_b);
            out.push_str(&format!("CASE {:2}\n", 2));
            out.push_str(&format!("     RET({:4})={:016X}\n", 1, res_val.to_bits()));
        }
        // ---- CASE 3 ----
        {
            let mut a_a: [f64; 3] = [0.0f64; 3];
            a_a[0] = -3.750000_f64;
            a_a[1] = 0.750000_f64;
            a_a[2] = -1.500000_f64;
            let mut a_b: [f64; 3] = [0.0f64; 3];
            a_b[0] = 0.250000_f64;
            a_b[1] = 1.500000_f64;
            a_b[2] = 1.500000_f64;
            let res_val = dadotb(&a_a, &a_b);
            out.push_str(&format!("CASE {:2}\n", 3));
            out.push_str(&format!("     RET({:4})={:016X}\n", 1, res_val.to_bits()));
        }
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/dadotb.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
