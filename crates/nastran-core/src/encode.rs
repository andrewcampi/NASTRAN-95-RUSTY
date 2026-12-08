//! Port of `vendor/nastran95/mis/encode.f` (`SUBROUTINE ENCODE`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

#[allow(unused_mut, unused_variables, unused_assignments, clippy::all)]
/// Port of Fortran `SUBROUTINE ENCODE`.
pub fn encode(ii: &mut i32) {
    let mut i: i32 = 0i32;
    let mut idiv: [i32; 6] = [100000i32, 10000i32, 1000i32, 100i32, 10i32, 1i32];
    let mut isum: i32 = 0i32;
    let mut j: i32 = 0i32;
    isum = 0;
    i = 1;
    let __do_end_11 = 6;
    let __do_step_11 = 1;
    while (__do_step_11 > 0 && i <= __do_end_11) || (__do_step_11 < 0 && i >= __do_end_11) {
        j = *ii/idiv[etch_f77_rt::f_idx(i)];
        if j == 0 {
            // [rusty:unhandled] L13: GO TO 1
        }
        isum = isum + etch_f77_rt::pow_i32(2, (j-1));
        *ii = *ii - j*idiv[etch_f77_rt::f_idx(i)];
        i = i + __do_step_11;
    }
    *ii = isum;
    return;
}

#[cfg(test)]
#[allow(unused_mut)]
mod rusty_parity_tests {
    use super::*;

    #[test]
    fn encode_matches_gfortran_oracle_bit_exact() {
        let mut out = String::new();
        // ---- CASE 1 ----
        {
            let mut a_ii: i32 = 3i32;
            encode(&mut a_ii);
            out.push_str(&format!("CASE {:2}\n", 1));
            out.push_str(&format!("      II({:4})={:08X}\n", 1, a_ii as u32));
        }
        // ---- CASE 2 ----
        {
            let mut a_ii: i32 = 0i32;
            encode(&mut a_ii);
            out.push_str(&format!("CASE {:2}\n", 2));
            out.push_str(&format!("      II({:4})={:08X}\n", 1, a_ii as u32));
        }
        // ---- CASE 3 ----
        {
            let mut a_ii: i32 = -4i32;
            encode(&mut a_ii);
            out.push_str(&format!("CASE {:2}\n", 3));
            out.push_str(&format!("      II({:4})={:08X}\n", 1, a_ii as u32));
        }
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/encode.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
