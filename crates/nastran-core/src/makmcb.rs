//! Port of `vendor/nastran95/mis/makmcb.f` (`SUBROUTINE MAKMCB`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

#[allow(unused_mut, unused_variables, unused_assignments, clippy::all)]
/// Port of Fortran `SUBROUTINE MAKMCB`.
pub fn makmcb(mcb: &mut [i32; 7], ifile: i32, irow: i32, f_if: i32, it: i32) {
    mcb[etch_f77_rt::f_idx(1)] = ifile;
    mcb[etch_f77_rt::f_idx(2)] = 0;
    mcb[etch_f77_rt::f_idx(3)] = irow;
    mcb[etch_f77_rt::f_idx(4)] = f_if;
    mcb[etch_f77_rt::f_idx(5)] = it;
    mcb[etch_f77_rt::f_idx(6)] = 0;
    mcb[etch_f77_rt::f_idx(7)] = 0;
    return;
}

#[cfg(test)]
#[allow(unused_mut)]
mod rusty_parity_tests {
    use super::*;

    #[test]
    fn makmcb_matches_gfortran_oracle_bit_exact() {
        let mut out = String::new();
        // ---- CASE 1 ----
        {
            let mut a_mcb: [i32; 7] = [0i32; 7];
            a_mcb[0] = -3i32;
            a_mcb[1] = -7i32;
            a_mcb[2] = 3i32;
            a_mcb[3] = 2i32;
            a_mcb[4] = 6i32;
            a_mcb[5] = 5i32;
            a_mcb[6] = 3i32;
            let mut a_ifile: i32 = 5i32;
            let mut a_irow: i32 = 1i32;
            let mut a_f_if: i32 = 1i32;
            let mut a_it: i32 = 5i32;
            makmcb(&mut a_mcb, a_ifile, a_irow, a_f_if, a_it);
            out.push_str(&format!("CASE {:2}\n", 1));
            for (idx0, &val) in a_mcb.iter().enumerate() {
                out.push_str(&format!("     MCB({:4})={:08X}\n", idx0 + 1, val as u32));
            }
        }
        // ---- CASE 2 ----
        {
            let mut a_mcb: [i32; 7] = [0i32; 7];
            a_mcb[0] = -7i32;
            a_mcb[1] = 6i32;
            a_mcb[2] = 2i32;
            a_mcb[3] = 0i32;
            a_mcb[4] = -4i32;
            a_mcb[5] = 1i32;
            a_mcb[6] = 6i32;
            let mut a_ifile: i32 = 0i32;
            let mut a_irow: i32 = 2i32;
            let mut a_f_if: i32 = 0i32;
            let mut a_it: i32 = 0i32;
            makmcb(&mut a_mcb, a_ifile, a_irow, a_f_if, a_it);
            out.push_str(&format!("CASE {:2}\n", 2));
            for (idx0, &val) in a_mcb.iter().enumerate() {
                out.push_str(&format!("     MCB({:4})={:08X}\n", idx0 + 1, val as u32));
            }
        }
        // ---- CASE 3 ----
        {
            let mut a_mcb: [i32; 7] = [0i32; 7];
            a_mcb[0] = 13i32;
            a_mcb[1] = -3i32;
            a_mcb[2] = -6i32;
            a_mcb[3] = 4i32;
            a_mcb[4] = -1i32;
            a_mcb[5] = 12i32;
            a_mcb[6] = -8i32;
            let mut a_ifile: i32 = -2i32;
            let mut a_irow: i32 = 2i32;
            let mut a_f_if: i32 = -3i32;
            let mut a_it: i32 = -1i32;
            makmcb(&mut a_mcb, a_ifile, a_irow, a_f_if, a_it);
            out.push_str(&format!("CASE {:2}\n", 3));
            for (idx0, &val) in a_mcb.iter().enumerate() {
                out.push_str(&format!("     MCB({:4})={:08X}\n", idx0 + 1, val as u32));
            }
        }
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/makmcb.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
