//! Port of `vendor/nastran95/mis/dvmag.f` (`FUNCTION DVMAG`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

#[allow(unused_mut, unused_variables, unused_assignments, unused_parens, clippy::all)]
/// Port of Fortran `FUNCTION DVMAG`.
pub fn dvmag(v1: &[f64], eps: f64) -> f64 {
    let mut dvmag: f64 = 0.0f64;
    let mut a: f64 = 0.0f64;
    dvmag = 0.0e0_f64;
    a = { let __alias_pre_0: Vec<f64> = v1.to_vec(); let mut __alias_0: Vec<f64> = __alias_pre_0.clone(); let __alias_pre_1: Vec<f64> = v1.to_vec(); let mut __alias_1: Vec<f64> = __alias_pre_1.clone(); let __fn_ret = crate::dadotb::dadotb(&__alias_0, &__alias_1); __fn_ret };
    if a > 0.0e0_f64 {
        dvmag = f64::sqrt(a);
    }
    if dvmag <= eps {
        dvmag = 0.0e0_f64;
    }
    return dvmag;
}

#[cfg(test)]
#[allow(unused_mut)]
mod rusty_parity_tests {
    use super::*;

    #[test]
    fn dvmag_matches_gfortran_oracle_bit_exact() {
        let mut out = String::new();
        // ---- CASE 1 ----
        {
            let mut a_v1: [f64; 3] = [0.0f64; 3];
            a_v1[0] = -2.500000_f64;
            a_v1[1] = 2.750000_f64;
            a_v1[2] = -1.000000_f64;
            let mut a_eps: f64 = -1.500000_f64;
            let res_val = dvmag(&a_v1, a_eps);
            out.push_str(&format!("CASE {:2}\n", 1));
            out.push_str(&format!("     RET({:4})={:016X}\n", 1, res_val.to_bits()));
        }
        // ---- CASE 2 ----
        {
            let mut a_v1: [f64; 3] = [0.0f64; 3];
            a_v1[0] = 0.000000_f64;
            a_v1[1] = 0.000000_f64;
            a_v1[2] = 0.000000_f64;
            let mut a_eps: f64 = 0.250000_f64;
            let res_val = dvmag(&a_v1, a_eps);
            out.push_str(&format!("CASE {:2}\n", 2));
            out.push_str(&format!("     RET({:4})={:016X}\n", 1, res_val.to_bits()));
        }
        // ---- CASE 3 ----
        {
            let mut a_v1: [f64; 3] = [0.0f64; 3];
            a_v1[0] = -3.000000_f64;
            a_v1[1] = -2.500000_f64;
            a_v1[2] = -0.500000_f64;
            let mut a_eps: f64 = -1.750000_f64;
            let res_val = dvmag(&a_v1, a_eps);
            out.push_str(&format!("CASE {:2}\n", 3));
            out.push_str(&format!("     RET({:4})={:016X}\n", 1, res_val.to_bits()));
        }
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/dvmag.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
