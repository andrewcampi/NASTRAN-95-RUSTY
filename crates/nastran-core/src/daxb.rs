//! Port of `vendor/nastran95/mis/daxb.f` (`SUBROUTINE DAXB`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

#[allow(unused_mut, unused_variables, unused_assignments, clippy::all)]
/// Port of Fortran `SUBROUTINE DAXB`.
pub fn daxb(a: &[f64; 3], b: &[f64; 3], c: &mut [f64; 3]) {
    let mut d: [f64; 3] = [0.0f64; 3];
    // *****
    // DOUBLE PRECISION VERSION
    // THIS ROUTINE PERFORMS A X B INTO C  (C MAY OVERLAP A OR B IN CORE)
    // *****
    d[etch_f77_rt::f_idx(1)] = a[etch_f77_rt::f_idx(2)]*b[etch_f77_rt::f_idx(3)] - a[etch_f77_rt::f_idx(3)]*b[etch_f77_rt::f_idx(2)];
    d[etch_f77_rt::f_idx(2)] = a[etch_f77_rt::f_idx(3)]*b[etch_f77_rt::f_idx(1)] - a[etch_f77_rt::f_idx(1)]*b[etch_f77_rt::f_idx(3)];
    d[etch_f77_rt::f_idx(3)] = a[etch_f77_rt::f_idx(1)]*b[etch_f77_rt::f_idx(2)] - a[etch_f77_rt::f_idx(2)]*b[etch_f77_rt::f_idx(1)];
    c[etch_f77_rt::f_idx(1)] = d[etch_f77_rt::f_idx(1)];
    c[etch_f77_rt::f_idx(2)] = d[etch_f77_rt::f_idx(2)];
    c[etch_f77_rt::f_idx(3)] = d[etch_f77_rt::f_idx(3)];
    return;
}

#[cfg(test)]
#[allow(unused_mut)]
mod rusty_parity_tests {
    use super::*;

    #[test]
    fn daxb_matches_gfortran_oracle_bit_exact() {
        let mut out = String::new();
        // ---- CASE 1 ----
        {
            let mut a_a: [f64; 3] = [0.0f64; 3];
            a_a[0] = 3.750000_f64;
            a_a[1] = -2.500000_f64;
            a_a[2] = -3.750000_f64;
            let mut a_b: [f64; 3] = [0.0f64; 3];
            a_b[0] = -1.250000_f64;
            a_b[1] = 1.750000_f64;
            a_b[2] = -1.000000_f64;
            let mut a_c: [f64; 3] = [0.0f64; 3];
            a_c[0] = -1.250000_f64;
            a_c[1] = 3.500000_f64;
            a_c[2] = 2.250000_f64;
            daxb(&a_a, &a_b, &mut a_c);
            out.push_str(&format!("CASE {:2}\n", 1));
            for (idx0, &val) in a_c.iter().enumerate() {
                out.push_str(&format!("       C({:4})={:016X}\n", idx0 + 1, val.to_bits()));
            }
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
            let mut a_c: [f64; 3] = [0.0f64; 3];
            a_c[0] = 0.000000_f64;
            a_c[1] = 0.000000_f64;
            a_c[2] = 0.000000_f64;
            daxb(&a_a, &a_b, &mut a_c);
            out.push_str(&format!("CASE {:2}\n", 2));
            for (idx0, &val) in a_c.iter().enumerate() {
                out.push_str(&format!("       C({:4})={:016X}\n", idx0 + 1, val.to_bits()));
            }
        }
        // ---- CASE 3 ----
        {
            let mut a_a: [f64; 3] = [0.0f64; 3];
            a_a[0] = 2.000000_f64;
            a_a[1] = -2.000000_f64;
            a_a[2] = 1.000000_f64;
            let mut a_b: [f64; 3] = [0.0f64; 3];
            a_b[0] = 2.000000_f64;
            a_b[1] = 0.250000_f64;
            a_b[2] = 0.500000_f64;
            let mut a_c: [f64; 3] = [0.0f64; 3];
            a_c[0] = -2.750000_f64;
            a_c[1] = 1.500000_f64;
            a_c[2] = 0.250000_f64;
            daxb(&a_a, &a_b, &mut a_c);
            out.push_str(&format!("CASE {:2}\n", 3));
            for (idx0, &val) in a_c.iter().enumerate() {
                out.push_str(&format!("       C({:4})={:016X}\n", idx0 + 1, val.to_bits()));
            }
        }
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/daxb.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
