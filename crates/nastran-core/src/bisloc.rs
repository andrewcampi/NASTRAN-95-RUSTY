//! Port of `vendor/nastran95/mis/bisloc.f` (`SUBROUTINE BISLOC`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

/// `DATA ISWTCH / 16 /`.
pub const ISWTCH: i32 = 16i32;

#[allow(unused_mut, unused_variables, unused_assignments, clippy::all)]
/// Port of Fortran `SUBROUTINE BISLOC`.
pub fn bisloc(id: i32, arr: &[i32], len: i32, kn: i32, jloc: &mut i32) -> i32 {
    let mut j: i32 = 0i32;
    let mut jj: i32 = 0i32;
    let mut k: i32 = 0i32;
    let mut khi: i32 = 0i32;
    let mut klo: i32 = 0i32;
    let mut __do_end_24: i32 = 0;
    let mut __do_step_24: i32 = 1;
    let mut __label: i32 = 0;
    'dispatch: loop {
        match __label {
            0 => {
                jj = len - 1;
                if kn < ISWTCH {
                    __label = 120;
                    continue 'dispatch;
                }
                klo = 1;
                khi = kn;
                __label = 10;
            }
            10 => {
                k = (klo+khi+1)/2;
                __label = 20;
            }
            20 => {
                j = k*len - jj;
                match etch_f77_rt::arith_cmp(id-arr[etch_f77_rt::f_idx(j)]) {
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
                *jloc = j;
                return 0;
            }
            100 => {
                *jloc = khi*len - jj;
                j = kn *len - jj;
                if id > arr[etch_f77_rt::f_idx(j)] {
                    *jloc = *jloc + len;
                }
                __label = 110;
            }
            110 => {
                return 1;
            }
            120 => {
                // SEQUENTIAL SEARCH MORE EFFICIENT
                khi = kn*len - jj;
                j = 1;
                __do_end_24 = khi;
                __do_step_24 = len;
                if (__do_step_24 > 0 && j <= __do_end_24) || (__do_step_24 < 0 && j >= __do_end_24) {
                    __label = 1000024;
                } else {
                    __label = 2000024;
                }
            }
            1000024 => {
                match etch_f77_rt::arith_cmp(arr[etch_f77_rt::f_idx(j)]-id) {
                    -1 => { __label = 130; }
                    0 => { __label = 90; }
                    _ => { __label = 140; }
                }
                continue 'dispatch;
            }
            130 => {
                j += __do_step_24;
                if (__do_step_24 > 0 && j <= __do_end_24) || (__do_step_24 < 0 && j >= __do_end_24) {
                    __label = 1000024;
                    continue 'dispatch;
                }
                __label = 2000024;
            }
            2000024 => {
                *jloc = khi + len;
                __label = 110;
                continue 'dispatch;
            }
            140 => {
                *jloc = j;
                __label = 110;
                continue 'dispatch;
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
    fn bisloc_matches_gfortran_oracle_bit_exact() {
        let mut out = String::new();
        // ---- CASE 1 ----
        {
            let mut a_id: i32 = 2i32;
            let mut a_arr: Vec<i32> = vec![0i32; 2048];
            a_arr[0] = -6i32;
            a_arr[1] = 11i32;
            a_arr[2] = -1i32;
            a_arr[3] = 7i32;
            a_arr[4] = 5i32;
            a_arr[5] = -4i32;
            a_arr[6] = 19i32;
            a_arr[7] = -3i32;
            a_arr[8] = 10i32;
            a_arr[9] = 13i32;
            a_arr[10] = -3i32;
            a_arr[11] = 15i32;
            a_arr[12] = 16i32;
            a_arr[13] = -9i32;
            a_arr[14] = -8i32;
            a_arr[15] = -7i32;
            a_arr[16] = 13i32;
            a_arr[17] = -9i32;
            a_arr[18] = -3i32;
            a_arr[19] = -1i32;
            a_arr[20] = -3i32;
            a_arr[21] = 2i32;
            a_arr[22] = 11i32;
            a_arr[23] = -5i32;
            a_arr[24] = 14i32;
            a_arr[25] = -4i32;
            a_arr[26] = 9i32;
            a_arr[27] = 5i32;
            a_arr[28] = 11i32;
            a_arr[29] = 13i32;
            a_arr[30] = 6i32;
            a_arr[31] = -6i32;
            let mut a_len: i32 = 4i32;
            let mut a_kn: i32 = 5i32;
            let mut a_jloc: i32 = 1i32;
            let ret_alt = bisloc(a_id, &a_arr, a_len, a_kn, &mut a_jloc);
            out.push_str(&format!("CASE {:2}\n", 1));
            out.push_str(&format!("  ALTRET({:4})={:08X}\n", 1, ret_alt as u32));
            out.push_str(&format!("    JLOC({:4})={:08X}\n", 1, a_jloc as u32));
        }
        // ---- CASE 2 ----
        {
            let mut a_id: i32 = 1i32;
            let mut a_arr: Vec<i32> = vec![0i32; 2048];
            a_arr[0] = 3i32;
            a_arr[1] = -6i32;
            a_arr[2] = 13i32;
            a_arr[3] = -5i32;
            a_arr[4] = 10i32;
            a_arr[5] = 16i32;
            a_arr[6] = 9i32;
            a_arr[7] = 5i32;
            a_arr[8] = -3i32;
            a_arr[9] = -5i32;
            a_arr[10] = 8i32;
            a_arr[11] = 5i32;
            a_arr[12] = 18i32;
            a_arr[13] = 14i32;
            a_arr[14] = -2i32;
            a_arr[15] = 4i32;
            a_arr[16] = 2i32;
            a_arr[17] = -2i32;
            a_arr[18] = -4i32;
            a_arr[19] = 20i32;
            a_arr[20] = 3i32;
            a_arr[21] = -8i32;
            a_arr[22] = 0i32;
            a_arr[23] = 20i32;
            a_arr[24] = 5i32;
            a_arr[25] = -1i32;
            a_arr[26] = 8i32;
            a_arr[27] = -7i32;
            a_arr[28] = -1i32;
            a_arr[29] = -5i32;
            a_arr[30] = -9i32;
            a_arr[31] = 11i32;
            let mut a_len: i32 = 3i32;
            let mut a_kn: i32 = 1i32;
            let mut a_jloc: i32 = 1i32;
            let ret_alt = bisloc(a_id, &a_arr, a_len, a_kn, &mut a_jloc);
            out.push_str(&format!("CASE {:2}\n", 2));
            out.push_str(&format!("  ALTRET({:4})={:08X}\n", 1, ret_alt as u32));
            out.push_str(&format!("    JLOC({:4})={:08X}\n", 1, a_jloc as u32));
        }
        // ---- CASE 3 ----
        {
            let mut a_id: i32 = 3i32;
            let mut a_arr: Vec<i32> = vec![0i32; 2048];
            a_arr[0] = 17i32;
            a_arr[1] = -9i32;
            a_arr[2] = 9i32;
            a_arr[3] = 6i32;
            a_arr[4] = 11i32;
            a_arr[5] = -10i32;
            a_arr[6] = 6i32;
            a_arr[7] = 17i32;
            a_arr[8] = 7i32;
            a_arr[9] = 2i32;
            a_arr[10] = -10i32;
            a_arr[11] = 1i32;
            a_arr[12] = -8i32;
            a_arr[13] = 17i32;
            a_arr[14] = 4i32;
            a_arr[15] = -7i32;
            a_arr[16] = -10i32;
            a_arr[17] = 14i32;
            a_arr[18] = 2i32;
            a_arr[19] = -1i32;
            a_arr[20] = 13i32;
            a_arr[21] = -6i32;
            a_arr[22] = 15i32;
            a_arr[23] = -8i32;
            a_arr[24] = -7i32;
            a_arr[25] = -7i32;
            a_arr[26] = 11i32;
            a_arr[27] = 12i32;
            a_arr[28] = 3i32;
            a_arr[29] = 8i32;
            a_arr[30] = 12i32;
            a_arr[31] = 17i32;
            let mut a_len: i32 = 6i32;
            let mut a_kn: i32 = 2i32;
            let mut a_jloc: i32 = 4i32;
            let ret_alt = bisloc(a_id, &a_arr, a_len, a_kn, &mut a_jloc);
            out.push_str(&format!("CASE {:2}\n", 3));
            out.push_str(&format!("  ALTRET({:4})={:08X}\n", 1, ret_alt as u32));
            out.push_str(&format!("    JLOC({:4})={:08X}\n", 1, a_jloc as u32));
        }
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/bisloc.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
