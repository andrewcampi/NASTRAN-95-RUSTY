//! Port of `vendor/nastran95/mis/findc.f` (`FUNCTION FINDC`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

#[allow(unused_mut, unused_variables, unused_assignments, clippy::all)]
/// Port of Fortran `FUNCTION FINDC`.
pub fn findc(b: i32, bbar: i32, n: i32, ix: &[i32], jx: &mut [i32]) -> i32 {
    let mut findc: i32 = 0i32;
    let mut i: i32 = 0i32;
    let mut ic: i32 = 0i32;
    let mut icc: i32 = 0i32;
    let mut j: i32 = 0i32;
    let mut k: i32 = 0i32;
    let mut l: i32 = 0i32;
    let mut __do_end_2: i32 = 0;
    let mut __do_step_2: i32 = 1;
    let mut __do_end_10: i32 = 0;
    let mut __do_step_10: i32 = 1;
    let mut __do_end_13: i32 = 0;
    let mut __do_step_13: i32 = 1;
    let mut __label: i32 = 0;
    'dispatch: loop {
        match __label {
            0 => {
                // *******
                // PICK OUT PAIRS OF NUMBERS FOR ACTIVE ROWS
                // *******
                icc = 0;
                j = 1;
                i = 1;
                __do_end_2 = n;
                __do_step_2 = 1;
                if (__do_step_2 > 0 && i <= __do_end_2) || (__do_step_2 < 0 && i >= __do_end_2) {
                    __label = 1000002;
                } else {
                    __label = 2000002;
                }
            }
            1000002 => {
                if i-ix[etch_f77_rt::f_idx(i)] <= bbar {
                    __label = 10;
                    continue 'dispatch;
                }
                jx[etch_f77_rt::f_idx(j)] = i+b-1;
                jx[etch_f77_rt::f_idx(j+1)] = ix[etch_f77_rt::f_idx(i)];
                j = j+2;
                __label = 10;
            }
            10 => {
                i = i + __do_step_2;
                if (__do_step_2 > 0 && i <= __do_end_2) || (__do_step_2 < 0 && i >= __do_end_2) {
                    __label = 1000002;
                    continue 'dispatch;
                }
                __label = 2000002;
            }
            2000002 => {
                j = j-1;
                if j == 0 {
                    __label = 31;
                    continue 'dispatch;
                }
                k = 1;
                __do_end_10 = j;
                __do_step_10 = 2;
                if (__do_step_10 > 0 && k <= __do_end_10) || (__do_step_10 < 0 && k >= __do_end_10) {
                    __label = 1000010;
                } else {
                    __label = 2000010;
                }
            }
            1000010 => {
                if (j-k-1)/2 < icc {
                    __label = 31;
                    continue 'dispatch;
                }
                ic = 0;
                l = k;
                __do_end_13 = j;
                __do_step_13 = 2;
                if (__do_step_13 > 0 && l <= __do_end_13) || (__do_step_13 < 0 && l >= __do_end_13) {
                    __label = 1000013;
                } else {
                    __label = 2000013;
                }
            }
            1000013 => {
                if jx[etch_f77_rt::f_idx(k)] < jx[etch_f77_rt::f_idx(l+1)] {
                    __label = 20;
                    continue 'dispatch;
                }
                ic = ic+1;
                __label = 20;
            }
            20 => {
                l = l + __do_step_13;
                if (__do_step_13 > 0 && l <= __do_end_13) || (__do_step_13 < 0 && l >= __do_end_13) {
                    __label = 1000013;
                    continue 'dispatch;
                }
                __label = 2000013;
            }
            2000013 => {
                icc = i32::max(icc, ic);
                k = k + __do_step_10;
                if (__do_step_10 > 0 && k <= __do_end_10) || (__do_step_10 < 0 && k >= __do_end_10) {
                    __label = 1000010;
                    continue 'dispatch;
                }
                __label = 31;
            }
            31 => {
                findc = icc;
                return findc;
            }
            _ => break,
        }
    }
    findc
}

#[cfg(test)]
#[allow(unused_mut)]
mod rusty_parity_tests {
    use super::*;

    #[test]
    fn findc_matches_gfortran_oracle_bit_exact() {
        let mut out = String::new();
        // ---- CASE 1 ----
        {
            let mut a_b: i32 = 5i32;
            let mut a_bbar: i32 = 3i32;
            let mut a_n: i32 = 4i32;
            let mut a_ix: Vec<i32> = vec![0i32; 2048];
            a_ix[0] = -4i32;
            a_ix[1] = 18i32;
            a_ix[2] = 2i32;
            a_ix[3] = -6i32;
            a_ix[4] = 9i32;
            a_ix[5] = 8i32;
            a_ix[6] = 3i32;
            a_ix[7] = 14i32;
            a_ix[8] = 1i32;
            a_ix[9] = 5i32;
            a_ix[10] = -4i32;
            a_ix[11] = -1i32;
            a_ix[12] = -6i32;
            a_ix[13] = 1i32;
            a_ix[14] = 0i32;
            a_ix[15] = 1i32;
            a_ix[16] = -7i32;
            a_ix[17] = -2i32;
            a_ix[18] = -1i32;
            a_ix[19] = 1i32;
            a_ix[20] = -9i32;
            a_ix[21] = 9i32;
            a_ix[22] = 9i32;
            a_ix[23] = 9i32;
            a_ix[24] = 4i32;
            a_ix[25] = -7i32;
            a_ix[26] = -5i32;
            a_ix[27] = 14i32;
            a_ix[28] = 5i32;
            a_ix[29] = 6i32;
            a_ix[30] = -6i32;
            a_ix[31] = -4i32;
            let mut a_jx: Vec<i32> = vec![0i32; 2048];
            a_jx[0] = 2i32;
            a_jx[1] = -1i32;
            a_jx[2] = -4i32;
            a_jx[3] = 18i32;
            a_jx[4] = -8i32;
            a_jx[5] = 9i32;
            a_jx[6] = -1i32;
            a_jx[7] = 9i32;
            a_jx[8] = 16i32;
            a_jx[9] = -4i32;
            a_jx[10] = -1i32;
            a_jx[11] = -8i32;
            a_jx[12] = 2i32;
            a_jx[13] = 14i32;
            a_jx[14] = 14i32;
            a_jx[15] = -3i32;
            a_jx[16] = -1i32;
            a_jx[17] = -3i32;
            a_jx[18] = 8i32;
            a_jx[19] = 1i32;
            a_jx[20] = 15i32;
            a_jx[21] = 3i32;
            a_jx[22] = 11i32;
            a_jx[23] = -2i32;
            a_jx[24] = -4i32;
            a_jx[25] = 11i32;
            a_jx[26] = -8i32;
            a_jx[27] = -1i32;
            a_jx[28] = -10i32;
            a_jx[29] = -2i32;
            a_jx[30] = 2i32;
            a_jx[31] = -8i32;
            let res_val = findc(a_b, a_bbar, a_n, &a_ix, &mut a_jx);
            out.push_str(&format!("CASE {:2}\n", 1));
            out.push_str(&format!("     RET({:4})={:08X}\n", 1, res_val as u32));
            for (idx0, &val) in a_jx.iter().enumerate() {
                if val == 0i32 { continue; }
                out.push_str(&format!("      JX({:4})={:08X}\n", idx0 + 1, val as u32));
            }
        }
        // ---- CASE 2 ----
        {
            let mut a_b: i32 = 1i32;
            let mut a_bbar: i32 = 1i32;
            let mut a_n: i32 = 3i32;
            let mut a_ix: Vec<i32> = vec![0i32; 2048];
            a_ix[0] = 3i32;
            a_ix[1] = -1i32;
            a_ix[2] = -5i32;
            a_ix[3] = 11i32;
            a_ix[4] = -4i32;
            a_ix[5] = -4i32;
            a_ix[6] = 8i32;
            a_ix[7] = 6i32;
            a_ix[8] = -10i32;
            a_ix[9] = 15i32;
            a_ix[10] = 7i32;
            a_ix[11] = 6i32;
            a_ix[12] = 1i32;
            a_ix[13] = 8i32;
            a_ix[14] = -8i32;
            a_ix[15] = 10i32;
            a_ix[16] = 18i32;
            a_ix[17] = -5i32;
            a_ix[18] = 2i32;
            a_ix[19] = 15i32;
            a_ix[20] = 9i32;
            a_ix[21] = -2i32;
            a_ix[22] = 8i32;
            a_ix[23] = 10i32;
            a_ix[24] = 8i32;
            a_ix[25] = 8i32;
            a_ix[26] = 13i32;
            a_ix[27] = 13i32;
            a_ix[28] = 13i32;
            a_ix[29] = 4i32;
            a_ix[30] = 9i32;
            a_ix[31] = 14i32;
            let mut a_jx: Vec<i32> = vec![0i32; 2048];
            a_jx[0] = -4i32;
            a_jx[1] = -10i32;
            a_jx[2] = -4i32;
            a_jx[3] = -10i32;
            a_jx[4] = 11i32;
            a_jx[5] = 1i32;
            a_jx[6] = 2i32;
            a_jx[7] = -2i32;
            a_jx[8] = 14i32;
            a_jx[9] = -10i32;
            a_jx[10] = 13i32;
            a_jx[11] = -4i32;
            a_jx[12] = -9i32;
            a_jx[13] = 3i32;
            a_jx[14] = -8i32;
            a_jx[15] = 11i32;
            a_jx[16] = 8i32;
            a_jx[17] = 8i32;
            a_jx[18] = -4i32;
            a_jx[19] = -4i32;
            a_jx[20] = 16i32;
            a_jx[21] = 13i32;
            a_jx[22] = 10i32;
            a_jx[23] = -9i32;
            a_jx[24] = 2i32;
            a_jx[25] = 6i32;
            a_jx[26] = 12i32;
            a_jx[27] = 16i32;
            a_jx[28] = 1i32;
            a_jx[29] = 2i32;
            a_jx[30] = -4i32;
            a_jx[31] = -3i32;
            let res_val = findc(a_b, a_bbar, a_n, &a_ix, &mut a_jx);
            out.push_str(&format!("CASE {:2}\n", 2));
            out.push_str(&format!("     RET({:4})={:08X}\n", 1, res_val as u32));
            for (idx0, &val) in a_jx.iter().enumerate() {
                if val == 0i32 { continue; }
                out.push_str(&format!("      JX({:4})={:08X}\n", idx0 + 1, val as u32));
            }
        }
        // ---- CASE 3 ----
        {
            let mut a_b: i32 = 2i32;
            let mut a_bbar: i32 = 2i32;
            let mut a_n: i32 = 6i32;
            let mut a_ix: Vec<i32> = vec![0i32; 2048];
            a_ix[0] = 4i32;
            a_ix[1] = 19i32;
            a_ix[2] = 12i32;
            a_ix[3] = 4i32;
            a_ix[4] = 0i32;
            a_ix[5] = -8i32;
            a_ix[6] = -5i32;
            a_ix[7] = 20i32;
            a_ix[8] = -4i32;
            a_ix[9] = 9i32;
            a_ix[10] = 7i32;
            a_ix[11] = -10i32;
            a_ix[12] = 8i32;
            a_ix[13] = 16i32;
            a_ix[14] = 15i32;
            a_ix[15] = 15i32;
            a_ix[16] = 19i32;
            a_ix[17] = 0i32;
            a_ix[18] = 6i32;
            a_ix[19] = 3i32;
            a_ix[20] = -1i32;
            a_ix[21] = -6i32;
            a_ix[22] = -8i32;
            a_ix[23] = 4i32;
            a_ix[24] = 18i32;
            a_ix[25] = 15i32;
            a_ix[26] = 1i32;
            a_ix[27] = 4i32;
            a_ix[28] = -1i32;
            a_ix[29] = -5i32;
            a_ix[30] = -7i32;
            a_ix[31] = 2i32;
            let mut a_jx: Vec<i32> = vec![0i32; 2048];
            a_jx[0] = 3i32;
            a_jx[1] = 16i32;
            a_jx[2] = 5i32;
            a_jx[3] = 12i32;
            a_jx[4] = -2i32;
            a_jx[5] = -8i32;
            a_jx[6] = 4i32;
            a_jx[7] = 19i32;
            a_jx[8] = -5i32;
            a_jx[9] = 4i32;
            a_jx[10] = 18i32;
            a_jx[11] = -9i32;
            a_jx[12] = 1i32;
            a_jx[13] = 7i32;
            a_jx[14] = 2i32;
            a_jx[15] = 20i32;
            a_jx[16] = 19i32;
            a_jx[17] = 4i32;
            a_jx[18] = -4i32;
            a_jx[19] = 19i32;
            a_jx[20] = 0i32;
            a_jx[21] = -10i32;
            a_jx[22] = -5i32;
            a_jx[23] = 20i32;
            a_jx[24] = 20i32;
            a_jx[25] = -3i32;
            a_jx[26] = -8i32;
            a_jx[27] = 14i32;
            a_jx[28] = -2i32;
            a_jx[29] = -6i32;
            a_jx[30] = -9i32;
            a_jx[31] = 10i32;
            let res_val = findc(a_b, a_bbar, a_n, &a_ix, &mut a_jx);
            out.push_str(&format!("CASE {:2}\n", 3));
            out.push_str(&format!("     RET({:4})={:08X}\n", 1, res_val as u32));
            for (idx0, &val) in a_jx.iter().enumerate() {
                if val == 0i32 { continue; }
                out.push_str(&format!("      JX({:4})={:08X}\n", idx0 + 1, val as u32));
            }
        }
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/findc.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
