//! Port of `vendor/nastran95/mis/zj.f` (`FUNCTION ZJ`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

#[allow(unused_mut, unused_variables, unused_assignments, clippy::all)]
/// Port of Fortran `FUNCTION ZJ`.
pub fn zj(arg: f32) -> f32 {
    let mut zj: f32 = 0.0f32;
    let mut a: f32 = 0.0f32;
    let mut an: f32 = 0.0f32;
    let mut dbslj: f32 = 0.0f32;
    let mut i: i32 = 0i32;
    let mut pf: f32 = 0.0f32;
    // ZERO ORDER BESSEL FUNCTION OF FIRST KIND
    dbslj = 1.0e-10_f32;
    a = - (( arg / 2.0_f32 )).powi(2);
    zj = 1.0_f32;
    pf = 1.0_f32;
    an = 1.0_f32;
    i = 1;
    let __do_end_10 = 20;
    let __do_step_10 = 1;
    while (__do_step_10 > 0 && i <= __do_end_10) || (__do_step_10 < 0 && i >= __do_end_10) {
        an = an * a / (pf).powi(2);
        pf = pf + 1.0_f32;
        if f32::abs(an) <= dbslj {
            return zj;
        }
        zj = zj + an;
        i = i + __do_step_10;
    }
    return zj;
}

#[cfg(test)]
#[allow(unused_mut)]
mod rusty_parity_tests {
    use super::*;

    #[test]
    fn zj_matches_gfortran_oracle_bit_exact() {
        let mut out = String::new();
        // ---- CASE 1 ----
        {
            let mut a_arg: f32 = -0.500000_f32;
            let res_val = zj(a_arg);
            out.push_str(&format!("CASE {:2}\n", 1));
            out.push_str(&format!("     RET({:4})={:08X}\n", 1, res_val.to_bits()));
        }
        // ---- CASE 2 ----
        {
            let mut a_arg: f32 = -2.500000_f32;
            let res_val = zj(a_arg);
            out.push_str(&format!("CASE {:2}\n", 2));
            out.push_str(&format!("     RET({:4})={:08X}\n", 1, res_val.to_bits()));
        }
        // ---- CASE 3 ----
        {
            let mut a_arg: f32 = 1.750000_f32;
            let res_val = zj(a_arg);
            out.push_str(&format!("CASE {:2}\n", 3));
            out.push_str(&format!("     RET({:4})={:08X}\n", 1, res_val.to_bits()));
        }
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/zj.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
