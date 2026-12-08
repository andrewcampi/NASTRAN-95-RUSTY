//! Port of `vendor/nastran95/mds/waltim.f` (`SUBROUTINE WALTIM`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

#[allow(unused_mut, unused_variables, unused_assignments, unused_parens, clippy::all)]
/// Port of Fortran `SUBROUTINE WALTIM`.
pub fn waltim(walsec: &mut i32) {
    let mut time: [i32; 3] = [0i32; 3];
    let _ = etch_f77_rt::f_itime(&mut time);
    (*walsec) = time[etch_f77_rt::f_idx(1)] * 3600 + time[etch_f77_rt::f_idx(2)] * 60 + time[etch_f77_rt::f_idx(3)];
    return;
}

#[cfg(test)]
#[allow(unused_mut)]
mod rusty_parity_tests {
    use super::*;

    #[test]
    fn waltim_matches_gfortran_oracle_bit_exact() {
        let mut out = String::new();
        // ---- CASE 1 ----
        {
            let mut a_walsec: i32 = 2i32;
            waltim(&mut a_walsec);
            out.push_str(&format!("CASE {:2}\n", 1));
            out.push_str(&format!("  WALSEC({:4})={:08X}\n", 1, a_walsec as u32));
        }
        // ---- CASE 2 ----
        {
            let mut a_walsec: i32 = 0i32;
            waltim(&mut a_walsec);
            out.push_str(&format!("CASE {:2}\n", 2));
            out.push_str(&format!("  WALSEC({:4})={:08X}\n", 1, a_walsec as u32));
        }
        // ---- CASE 3 ----
        {
            let mut a_walsec: i32 = -1i32;
            waltim(&mut a_walsec);
            out.push_str(&format!("CASE {:2}\n", 3));
            out.push_str(&format!("  WALSEC({:4})={:08X}\n", 1, a_walsec as u32));
        }
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/waltim.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
