//! Port of `vendor/nastran95/mis/bislc2.f` (`SUBROUTINE BISLC2`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

#[allow(unused_mut, unused_variables, unused_assignments, clippy::all)]
/// Port of Fortran `SUBROUTINE BISLC2`.
pub fn bislc2(id: &[i32], aa: &[i32], nc: i32, nr: i32, loc: &mut i32) -> i32 {
    let mut k: i32 = 0i32;
    let mut khi: i32 = 0i32;
    let mut klo: i32 = 0i32;
    let mut __label: i32 = 0;
    'dispatch: loop {
        match __label {
            0 => {
                klo = 1;
                khi = nc;
                __label = 10;
            }
            10 => {
                k = (klo+khi+1)/2;
                __label = 20;
            }
            20 => {
                match etch_f77_rt::arith_cmp(id[etch_f77_rt::f_idx(1)] - aa[etch_f77_rt::f_idx2(1, k, nr)]) {
                    -1 => { __label = 30; }
                    0 => { __label = 25; }
                    _ => { __label = 40; }
                }
                continue 'dispatch;
            }
            25 => {
                match etch_f77_rt::arith_cmp(id[etch_f77_rt::f_idx(2)] - aa[etch_f77_rt::f_idx2(2, k, nr)]) {
                    -1 => { __label = 30; }
                    0 => { __label = 90; }
                    _ => { __label = 40; }
                }
                continue 'dispatch;
            }
            30 => {
                khi = k;
                __label = 50;
                continue 'dispatch;
            }
            40 => {
                klo = k;
                __label = 50;
            }
            50 => {
                match etch_f77_rt::arith_cmp(khi-klo -1) {
                    -1 => { __label = 100; }
                    0 => { __label = 60; }
                    _ => { __label = 10; }
                }
                continue 'dispatch;
            }
            60 => {
                if k == klo {
                    __label = 70;
                    continue 'dispatch;
                }
                k = klo;
                __label = 80;
                continue 'dispatch;
            }
            70 => {
                k = khi;
                __label = 80;
            }
            80 => {
                klo = khi;
                __label = 20;
                continue 'dispatch;
            }
            90 => {
                *loc = k;
                return 0;
            }
            100 => {
                return 1;
            }
            _ => break,
        }
    }
    0
}

#[cfg(test)]
#[allow(unused_mut)]
mod rusty_parity_tests {
    use super::*;

    #[test]
    fn bislc2_matches_gfortran_oracle_bit_exact() {
        let mut out = String::new();
        // ---- CASE 1 ----
        {
            let mut a_id: Vec<i32> = vec![0i32; 2048];
            a_id[0] = 12i32;
            a_id[1] = -5i32;
            a_id[2] = 0i32;
            a_id[3] = -7i32;
            a_id[4] = 17i32;
            a_id[5] = 3i32;
            a_id[6] = 18i32;
            a_id[7] = 2i32;
            a_id[8] = 7i32;
            a_id[9] = -3i32;
            a_id[10] = -9i32;
            a_id[11] = 4i32;
            a_id[12] = 12i32;
            a_id[13] = 15i32;
            a_id[14] = -7i32;
            a_id[15] = 13i32;
            a_id[16] = 17i32;
            a_id[17] = 1i32;
            a_id[18] = 19i32;
            a_id[19] = 8i32;
            a_id[20] = -3i32;
            a_id[21] = 6i32;
            a_id[22] = 7i32;
            a_id[23] = 16i32;
            a_id[24] = -2i32;
            a_id[25] = 5i32;
            a_id[26] = -3i32;
            a_id[27] = -8i32;
            a_id[28] = 5i32;
            a_id[29] = -2i32;
            a_id[30] = 9i32;
            a_id[31] = 14i32;
            let mut a_aa: Vec<i32> = vec![0i32; 2048];
            a_aa[0] = 15i32;
            a_aa[1] = 8i32;
            a_aa[2] = 2i32;
            a_aa[3] = -7i32;
            a_aa[4] = 9i32;
            a_aa[5] = -3i32;
            a_aa[6] = 0i32;
            a_aa[7] = 1i32;
            a_aa[8] = 2i32;
            a_aa[9] = -6i32;
            a_aa[10] = 1i32;
            a_aa[11] = 9i32;
            a_aa[12] = 3i32;
            a_aa[13] = 10i32;
            a_aa[14] = 17i32;
            a_aa[15] = 8i32;
            a_aa[16] = 15i32;
            a_aa[17] = 14i32;
            a_aa[18] = 3i32;
            a_aa[19] = -8i32;
            a_aa[20] = 10i32;
            a_aa[21] = 3i32;
            a_aa[22] = 6i32;
            a_aa[23] = -3i32;
            a_aa[24] = 16i32;
            a_aa[25] = 3i32;
            a_aa[26] = 0i32;
            a_aa[27] = -4i32;
            a_aa[28] = 17i32;
            a_aa[29] = 13i32;
            a_aa[30] = 4i32;
            a_aa[31] = -3i32;
            let mut a_nc: i32 = 4i32;
            let mut a_nr: i32 = 2i32;
            let mut a_loc: i32 = 4i32;
            let ret_alt = bislc2(&a_id, &a_aa, a_nc, a_nr, &mut a_loc);
            out.push_str(&format!("CASE {:2}\n", 1));
            out.push_str(&format!("  ALTRET({:4})={:08X}\n", 1, ret_alt as u32));
            out.push_str(&format!("     LOC({:4})={:08X}\n", 1, a_loc as u32));
        }
        // ---- CASE 2 ----
        {
            let mut a_id: Vec<i32> = vec![0i32; 2048];
            a_id[0] = 6i32;
            a_id[1] = 8i32;
            a_id[2] = 15i32;
            a_id[3] = -10i32;
            a_id[4] = 5i32;
            a_id[5] = 15i32;
            a_id[6] = 6i32;
            a_id[7] = -2i32;
            a_id[8] = 2i32;
            a_id[9] = 15i32;
            a_id[10] = 7i32;
            a_id[11] = -1i32;
            a_id[12] = 3i32;
            a_id[13] = 3i32;
            a_id[14] = 12i32;
            a_id[15] = 11i32;
            a_id[16] = 6i32;
            a_id[17] = -5i32;
            a_id[18] = 11i32;
            a_id[19] = -5i32;
            a_id[20] = -2i32;
            a_id[21] = -6i32;
            a_id[22] = 16i32;
            a_id[23] = 19i32;
            a_id[24] = 2i32;
            a_id[25] = 13i32;
            a_id[26] = 18i32;
            a_id[27] = 3i32;
            a_id[28] = -4i32;
            a_id[29] = 9i32;
            a_id[30] = 5i32;
            a_id[31] = 14i32;
            let mut a_aa: Vec<i32> = vec![0i32; 2048];
            a_aa[0] = -6i32;
            a_aa[1] = 15i32;
            a_aa[2] = 16i32;
            a_aa[3] = 20i32;
            a_aa[4] = 12i32;
            a_aa[5] = -3i32;
            a_aa[6] = 4i32;
            a_aa[7] = 11i32;
            a_aa[8] = -2i32;
            a_aa[9] = 0i32;
            a_aa[10] = 8i32;
            a_aa[11] = -10i32;
            a_aa[12] = 11i32;
            a_aa[13] = 15i32;
            a_aa[14] = 12i32;
            a_aa[15] = -5i32;
            a_aa[16] = 2i32;
            a_aa[17] = 14i32;
            a_aa[18] = 9i32;
            a_aa[19] = 13i32;
            a_aa[20] = 6i32;
            a_aa[21] = -10i32;
            a_aa[22] = -1i32;
            a_aa[23] = -9i32;
            a_aa[24] = 16i32;
            a_aa[25] = 1i32;
            a_aa[26] = 2i32;
            a_aa[27] = -1i32;
            a_aa[28] = -1i32;
            a_aa[29] = 1i32;
            a_aa[30] = -8i32;
            a_aa[31] = -3i32;
            let mut a_nc: i32 = 1i32;
            let mut a_nr: i32 = 1i32;
            let mut a_loc: i32 = 1i32;
            let ret_alt = bislc2(&a_id, &a_aa, a_nc, a_nr, &mut a_loc);
            out.push_str(&format!("CASE {:2}\n", 2));
            out.push_str(&format!("  ALTRET({:4})={:08X}\n", 1, ret_alt as u32));
            out.push_str(&format!("     LOC({:4})={:08X}\n", 1, a_loc as u32));
        }
        // ---- CASE 3 ----
        {
            let mut a_id: Vec<i32> = vec![0i32; 2048];
            a_id[0] = 1i32;
            a_id[1] = 1i32;
            a_id[2] = 0i32;
            a_id[3] = -8i32;
            a_id[4] = 13i32;
            a_id[5] = 4i32;
            a_id[6] = 20i32;
            a_id[7] = 19i32;
            a_id[8] = -1i32;
            a_id[9] = 16i32;
            a_id[10] = 19i32;
            a_id[11] = -6i32;
            a_id[12] = 9i32;
            a_id[13] = 1i32;
            a_id[14] = 9i32;
            a_id[15] = -6i32;
            a_id[16] = 10i32;
            a_id[17] = 10i32;
            a_id[18] = -8i32;
            a_id[19] = 11i32;
            a_id[20] = -9i32;
            a_id[21] = 10i32;
            a_id[22] = 4i32;
            a_id[23] = -3i32;
            a_id[24] = 14i32;
            a_id[25] = 8i32;
            a_id[26] = -5i32;
            a_id[27] = -2i32;
            a_id[28] = 0i32;
            a_id[29] = 9i32;
            a_id[30] = 6i32;
            a_id[31] = 4i32;
            let mut a_aa: Vec<i32> = vec![0i32; 2048];
            a_aa[0] = 5i32;
            a_aa[1] = -5i32;
            a_aa[2] = -1i32;
            a_aa[3] = 9i32;
            a_aa[4] = 2i32;
            a_aa[5] = -3i32;
            a_aa[6] = 10i32;
            a_aa[7] = 20i32;
            a_aa[8] = 18i32;
            a_aa[9] = -6i32;
            a_aa[10] = 3i32;
            a_aa[11] = 0i32;
            a_aa[12] = 2i32;
            a_aa[13] = 10i32;
            a_aa[14] = 4i32;
            a_aa[15] = 8i32;
            a_aa[16] = -4i32;
            a_aa[17] = 2i32;
            a_aa[18] = -3i32;
            a_aa[19] = -2i32;
            a_aa[20] = 20i32;
            a_aa[21] = 1i32;
            a_aa[22] = 1i32;
            a_aa[23] = -9i32;
            a_aa[24] = 1i32;
            a_aa[25] = -9i32;
            a_aa[26] = -2i32;
            a_aa[27] = 10i32;
            a_aa[28] = 4i32;
            a_aa[29] = 14i32;
            a_aa[30] = 14i32;
            a_aa[31] = 13i32;
            let mut a_nc: i32 = 4i32;
            let mut a_nr: i32 = 5i32;
            let mut a_loc: i32 = 2i32;
            let ret_alt = bislc2(&a_id, &a_aa, a_nc, a_nr, &mut a_loc);
            out.push_str(&format!("CASE {:2}\n", 3));
            out.push_str(&format!("  ALTRET({:4})={:08X}\n", 1, ret_alt as u32));
            out.push_str(&format!("     LOC({:4})={:08X}\n", 1, a_loc as u32));
        }
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/bislc2.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
