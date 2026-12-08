//! Port of `vendor/nastran95/mis/sadotb.f` (`FUNCTION SADOTB`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

#[allow(unused_mut, unused_variables, unused_assignments, clippy::all)]
/// Port of Fortran `FUNCTION SADOTB`.
pub fn sadotb(a: &[f32], b: &[f32]) -> f32 {
    let mut sadotb: f32 = 0.0f32;
    // *****
    // SINGLE-PRECISION VERSION
    // DOT PRODUCT A . B
    // *****
    sadotb = a[etch_f77_rt::f_idx(1)]*b[etch_f77_rt::f_idx(1)] + a[etch_f77_rt::f_idx(2)]*b[etch_f77_rt::f_idx(2)] + a[etch_f77_rt::f_idx(3)]*b[etch_f77_rt::f_idx(3)];
    return sadotb;
}

#[cfg(test)]
#[allow(unused_mut)]
mod rusty_parity_tests {
    use super::*;

    #[test]
    fn sadotb_matches_gfortran_oracle_bit_exact() {
        let mut out = String::new();
        // ---- CASE 1 ----
        {
            let mut a_a: [f32; 3] = [0.0f32; 3];
            a_a[0] = -0.750000_f32;
            a_a[1] = 1.750000_f32;
            a_a[2] = 0.750000_f32;
            let mut a_b: [f32; 3] = [0.0f32; 3];
            a_b[0] = 2.000000_f32;
            a_b[1] = 3.500000_f32;
            a_b[2] = -2.750000_f32;
            let res_val = sadotb(&a_a, &a_b);
            out.push_str(&format!("CASE {:2}\n", 1));
            out.push_str(&format!("     RET({:4})={:08X}\n", 1, res_val.to_bits()));
        }
        // ---- CASE 2 ----
        {
            let mut a_a: [f32; 3] = [0.0f32; 3];
            a_a[0] = 0.000000_f32;
            a_a[1] = 0.000000_f32;
            a_a[2] = 0.000000_f32;
            let mut a_b: [f32; 3] = [0.0f32; 3];
            a_b[0] = 0.000000_f32;
            a_b[1] = 0.000000_f32;
            a_b[2] = 0.000000_f32;
            let res_val = sadotb(&a_a, &a_b);
            out.push_str(&format!("CASE {:2}\n", 2));
            out.push_str(&format!("     RET({:4})={:08X}\n", 1, res_val.to_bits()));
        }
        // ---- CASE 3 ----
        {
            let mut a_a: [f32; 3] = [0.0f32; 3];
            a_a[0] = 0.750000_f32;
            a_a[1] = -2.250000_f32;
            a_a[2] = -0.250000_f32;
            let mut a_b: [f32; 3] = [0.0f32; 3];
            a_b[0] = 3.250000_f32;
            a_b[1] = -0.250000_f32;
            a_b[2] = 3.000000_f32;
            let res_val = sadotb(&a_a, &a_b);
            out.push_str(&format!("CASE {:2}\n", 3));
            out.push_str(&format!("     RET({:4})={:08X}\n", 1, res_val.to_bits()));
        }
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/sadotb.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
