//! Port of `vendor/nastran95/mis/zeroc.f` (`SUBROUTINE ZEROC`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

#[allow(unused_mut, unused_variables, unused_assignments, clippy::all)]
/// Port of Fortran `SUBROUTINE ZEROC`.
pub fn zeroc(iz: &mut [i32], n: i32) {
    let mut i: i32 = 0i32;
    i = 1;
    let __do_end_7 = n;
    let __do_step_7 = 1;
    while (__do_step_7 > 0 && i <= __do_end_7) || (__do_step_7 < 0 && i >= __do_end_7) {
        iz[etch_f77_rt::f_idx(i)] = 0;
        i += __do_step_7;
    }
    return;
}

#[cfg(test)]
#[allow(unused_mut)]
mod rusty_parity_tests {
    use super::*;

    #[test]
    fn zeroc_matches_gfortran_oracle_bit_exact() {
        let mut out = String::new();
        // ---- CASE 1 ----
        {
            let mut a_iz: Vec<i32> = vec![0i32; 2048];
            a_iz[0] = 4i32;
            a_iz[1] = -8i32;
            a_iz[2] = 4i32;
            a_iz[3] = -10i32;
            a_iz[4] = 1i32;
            a_iz[5] = 7i32;
            a_iz[6] = 14i32;
            a_iz[7] = 20i32;
            a_iz[8] = 10i32;
            a_iz[9] = -8i32;
            a_iz[10] = 9i32;
            a_iz[11] = -5i32;
            a_iz[12] = 11i32;
            a_iz[13] = 17i32;
            a_iz[14] = -5i32;
            a_iz[15] = 13i32;
            a_iz[16] = 7i32;
            a_iz[17] = 6i32;
            a_iz[18] = -3i32;
            a_iz[19] = 16i32;
            a_iz[20] = 16i32;
            a_iz[21] = -9i32;
            a_iz[22] = 15i32;
            a_iz[23] = -7i32;
            a_iz[24] = -2i32;
            a_iz[25] = -1i32;
            a_iz[26] = -7i32;
            a_iz[27] = 18i32;
            a_iz[28] = -10i32;
            a_iz[29] = -10i32;
            a_iz[30] = 16i32;
            a_iz[31] = 2i32;
            let mut a_n: i32 = 4i32;
            zeroc(&mut a_iz, a_n);
            out.push_str(&format!("CASE {:2}\n", 1));
            for (idx0, &val) in a_iz.iter().enumerate() {
                if val == 0i32 { continue; }
                out.push_str(&format!("      IZ({:4})={:08X}\n", idx0 + 1, val as u32));
            }
        }
        // ---- CASE 2 ----
        {
            let mut a_iz: Vec<i32> = vec![0i32; 2048];
            a_iz[0] = 8i32;
            a_iz[1] = 0i32;
            a_iz[2] = 3i32;
            a_iz[3] = -8i32;
            a_iz[4] = 12i32;
            a_iz[5] = 1i32;
            a_iz[6] = 12i32;
            a_iz[7] = 5i32;
            a_iz[8] = -5i32;
            a_iz[9] = 14i32;
            a_iz[10] = 15i32;
            a_iz[11] = 3i32;
            a_iz[12] = 3i32;
            a_iz[13] = 6i32;
            a_iz[14] = -10i32;
            a_iz[15] = 3i32;
            a_iz[16] = 19i32;
            a_iz[17] = 2i32;
            a_iz[18] = -8i32;
            a_iz[19] = -1i32;
            a_iz[20] = -6i32;
            a_iz[21] = 10i32;
            a_iz[22] = 12i32;
            a_iz[23] = 1i32;
            a_iz[24] = 19i32;
            a_iz[25] = 1i32;
            a_iz[26] = 3i32;
            a_iz[27] = -5i32;
            a_iz[28] = 15i32;
            a_iz[29] = 0i32;
            a_iz[30] = 8i32;
            a_iz[31] = 3i32;
            let mut a_n: i32 = 3i32;
            zeroc(&mut a_iz, a_n);
            out.push_str(&format!("CASE {:2}\n", 2));
            for (idx0, &val) in a_iz.iter().enumerate() {
                if val == 0i32 { continue; }
                out.push_str(&format!("      IZ({:4})={:08X}\n", idx0 + 1, val as u32));
            }
        }
        // ---- CASE 3 ----
        {
            let mut a_iz: Vec<i32> = vec![0i32; 2048];
            a_iz[0] = -10i32;
            a_iz[1] = 10i32;
            a_iz[2] = -10i32;
            a_iz[3] = 3i32;
            a_iz[4] = -2i32;
            a_iz[5] = -10i32;
            a_iz[6] = -6i32;
            a_iz[7] = 3i32;
            a_iz[8] = 1i32;
            a_iz[9] = 9i32;
            a_iz[10] = 19i32;
            a_iz[11] = 7i32;
            a_iz[12] = 1i32;
            a_iz[13] = 15i32;
            a_iz[14] = -1i32;
            a_iz[15] = 10i32;
            a_iz[16] = 2i32;
            a_iz[17] = 11i32;
            a_iz[18] = 11i32;
            a_iz[19] = -7i32;
            a_iz[20] = 19i32;
            a_iz[21] = -1i32;
            a_iz[22] = 20i32;
            a_iz[23] = 20i32;
            a_iz[24] = -4i32;
            a_iz[25] = 16i32;
            a_iz[26] = -5i32;
            a_iz[27] = -3i32;
            a_iz[28] = -4i32;
            a_iz[29] = 19i32;
            a_iz[30] = 6i32;
            a_iz[31] = -3i32;
            let mut a_n: i32 = 6i32;
            zeroc(&mut a_iz, a_n);
            out.push_str(&format!("CASE {:2}\n", 3));
            for (idx0, &val) in a_iz.iter().enumerate() {
                if val == 0i32 { continue; }
                out.push_str(&format!("      IZ({:4})={:08X}\n", idx0 + 1, val as u32));
            }
        }
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/zeroc.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
