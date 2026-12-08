//! Port of `vendor/nastran95/mis/dnorm.f` (`SUBROUTINE DNORM`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

#[allow(unused_mut, unused_variables, unused_assignments, clippy::all)]
/// Port of Fortran `SUBROUTINE DNORM`.
pub fn dnorm(x: &mut [f64; 3], mag: &mut f64) {
    let mut a: f64 = 0.0f64;
    *mag = 0.0e0_f64;
    a = x[etch_f77_rt::f_idx(1)]*x[etch_f77_rt::f_idx(1)] + x[etch_f77_rt::f_idx(2)]*x[etch_f77_rt::f_idx(2)] +x[etch_f77_rt::f_idx(3)]*x[etch_f77_rt::f_idx(3)];
    if a > 0.0e0_f64 {
        *mag = f64::sqrt(a);
    }
    if *mag == 0.0e0_f64 {
        return;
    }
    x[etch_f77_rt::f_idx(1)] = x[etch_f77_rt::f_idx(1)] / *mag;
    x[etch_f77_rt::f_idx(2)] = x[etch_f77_rt::f_idx(2)] / *mag;
    x[etch_f77_rt::f_idx(3)] = x[etch_f77_rt::f_idx(3)] / *mag;
    return;
}

#[cfg(test)]
#[allow(unused_mut)]
mod rusty_parity_tests {
    use super::*;

    #[test]
    fn dnorm_matches_gfortran_oracle_bit_exact() {
        let mut out = String::new();
        // ---- CASE 1 ----
        {
            let mut a_x: [f64; 3] = [0.0f64; 3];
            a_x[0] = 2.000000_f64;
            a_x[1] = 0.250000_f64;
            a_x[2] = 3.250000_f64;
            let mut a_mag: f64 = -1.500000_f64;
            dnorm(&mut a_x, &mut a_mag);
            out.push_str(&format!("CASE {:2}\n", 1));
            for (idx0, &val) in a_x.iter().enumerate() {
                out.push_str(&format!("       X({:4})={:016X}\n", idx0 + 1, val.to_bits()));
            }
            out.push_str(&format!("     MAG({:4})={:016X}\n", 1, a_mag.to_bits()));
        }
        // ---- CASE 2 ----
        {
            let mut a_x: [f64; 3] = [0.0f64; 3];
            a_x[0] = 0.000000_f64;
            a_x[1] = 0.000000_f64;
            a_x[2] = 0.000000_f64;
            let mut a_mag: f64 = 0.000000_f64;
            dnorm(&mut a_x, &mut a_mag);
            out.push_str(&format!("CASE {:2}\n", 2));
            for (idx0, &val) in a_x.iter().enumerate() {
                out.push_str(&format!("       X({:4})={:016X}\n", idx0 + 1, val.to_bits()));
            }
            out.push_str(&format!("     MAG({:4})={:016X}\n", 1, a_mag.to_bits()));
        }
        // ---- CASE 3 ----
        {
            let mut a_x: [f64; 3] = [0.0f64; 3];
            a_x[0] = -2.750000_f64;
            a_x[1] = 2.000000_f64;
            a_x[2] = 3.000000_f64;
            let mut a_mag: f64 = -2.250000_f64;
            dnorm(&mut a_x, &mut a_mag);
            out.push_str(&format!("CASE {:2}\n", 3));
            for (idx0, &val) in a_x.iter().enumerate() {
                out.push_str(&format!("       X({:4})={:016X}\n", idx0 + 1, val.to_bits()));
            }
            out.push_str(&format!("     MAG({:4})={:016X}\n", 1, a_mag.to_bits()));
        }
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/dnorm.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
