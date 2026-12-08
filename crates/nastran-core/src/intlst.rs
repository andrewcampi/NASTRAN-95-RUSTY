//! Port of `vendor/nastran95/mis/intlst.f` (`SUBROUTINE INTLST`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

/// `DATA TO / 2HTO /` (`0x20204F54`).
pub const TO: i32 = etch_f77_rt::a4(b"TO  ");
/// `DATA THRU / 4HTHRU /` (`0x55524854`).
pub const THRU: i32 = etch_f77_rt::a4(b"THRU");

#[allow(unused_mut, unused_variables, unused_assignments, unused_parens, clippy::all)]
/// Port of Fortran `SUBROUTINE INTLST`.
pub fn intlst(list: &[i32], n: &mut i32, sign: &mut i32, n1: &mut i32, n2: &mut i32) {
    let mut i: i32 = 0i32;
    let mut __label: i32 = 0;
    'dispatch: loop {
        match __label {
            0 => {
                (*sign) = etch_f77_rt::f_isign(1, list[etch_f77_rt::f_idx((*n))]);
                (*n1) = i32::abs(list[etch_f77_rt::f_idx((*n))]);
                if list[etch_f77_rt::f_idx((*n)+1)] == TO || list[etch_f77_rt::f_idx((*n)+1)] == THRU {
                    __label = 110;
                    continue 'dispatch;
                }
                (*n2) = (*n1);
                (*n) = (*n) + 1;
                __label = 150;
                continue 'dispatch;
            }
            110 => {
                (*n2) = i32::abs(list[etch_f77_rt::f_idx((*n)+2)]);
                (*n) = (*n) + 3;
                if (*n1) <= (*n2) {
                    __label = 150;
                    continue 'dispatch;
                }
                i = (*n1);
                (*n1) = (*n2);
                (*n2) = i;
                __label = 150;
            }
            150 => {
                return;
            }
            _ => break,
        }
    }
}

#[cfg(test)]
#[allow(unused_mut)]
mod rusty_parity_tests {
    use super::*;

    #[test]
    fn intlst_matches_gfortran_oracle_bit_exact() {
        let mut out = String::new();
        // ---- CASE 1 ----
        {
            let mut a_list: Vec<i32> = vec![0i32; 2048];
            a_list[0] = 1i32;
            a_list[1] = 2i32;
            a_list[2] = 3i32;
            a_list[3] = 4i32;
            a_list[4] = 1i32;
            a_list[5] = 2i32;
            a_list[6] = 3i32;
            a_list[7] = 4i32;
            a_list[8] = 1i32;
            a_list[9] = 2i32;
            a_list[10] = 3i32;
            a_list[11] = 4i32;
            a_list[12] = 1i32;
            a_list[13] = 2i32;
            a_list[14] = 3i32;
            a_list[15] = 4i32;
            a_list[16] = 1i32;
            a_list[17] = 2i32;
            a_list[18] = 3i32;
            a_list[19] = 4i32;
            a_list[20] = 1i32;
            a_list[21] = 2i32;
            a_list[22] = 3i32;
            a_list[23] = 4i32;
            a_list[24] = 1i32;
            a_list[25] = 2i32;
            a_list[26] = 3i32;
            a_list[27] = 4i32;
            a_list[28] = 1i32;
            a_list[29] = 2i32;
            a_list[30] = 3i32;
            a_list[31] = 4i32;
            let mut a_n: i32 = 4i32;
            let mut a_sign: i32 = 1i32;
            let mut a_n1: i32 = 3i32;
            let mut a_n2: i32 = 1i32;
            intlst(&a_list, &mut a_n, &mut a_sign, &mut a_n1, &mut a_n2);
            out.push_str(&format!("CASE {:2}\n", 1));
            out.push_str(&format!("       N({:4})={:08X}\n", 1, a_n as u32));
            out.push_str(&format!("    SIGN({:4})={:08X}\n", 1, a_sign as u32));
            out.push_str(&format!("      N1({:4})={:08X}\n", 1, a_n1 as u32));
            out.push_str(&format!("      N2({:4})={:08X}\n", 1, a_n2 as u32));
        }
        // ---- CASE 2 ----
        {
            let mut a_list: Vec<i32> = vec![0i32; 2048];
            a_list[0] = 4i32;
            a_list[1] = 1i32;
            a_list[2] = 2i32;
            a_list[3] = 3i32;
            a_list[4] = 4i32;
            a_list[5] = 1i32;
            a_list[6] = 2i32;
            a_list[7] = 3i32;
            a_list[8] = 4i32;
            a_list[9] = 1i32;
            a_list[10] = 2i32;
            a_list[11] = 3i32;
            a_list[12] = 4i32;
            a_list[13] = 1i32;
            a_list[14] = 2i32;
            a_list[15] = 3i32;
            a_list[16] = 4i32;
            a_list[17] = 1i32;
            a_list[18] = 2i32;
            a_list[19] = 3i32;
            a_list[20] = 4i32;
            a_list[21] = 1i32;
            a_list[22] = 2i32;
            a_list[23] = 3i32;
            a_list[24] = 4i32;
            a_list[25] = 1i32;
            a_list[26] = 2i32;
            a_list[27] = 3i32;
            a_list[28] = 4i32;
            a_list[29] = 1i32;
            a_list[30] = 2i32;
            a_list[31] = 3i32;
            let mut a_n: i32 = 3i32;
            let mut a_sign: i32 = 1i32;
            let mut a_n1: i32 = 1i32;
            let mut a_n2: i32 = 1i32;
            intlst(&a_list, &mut a_n, &mut a_sign, &mut a_n1, &mut a_n2);
            out.push_str(&format!("CASE {:2}\n", 2));
            out.push_str(&format!("       N({:4})={:08X}\n", 1, a_n as u32));
            out.push_str(&format!("    SIGN({:4})={:08X}\n", 1, a_sign as u32));
            out.push_str(&format!("      N1({:4})={:08X}\n", 1, a_n1 as u32));
            out.push_str(&format!("      N2({:4})={:08X}\n", 1, a_n2 as u32));
        }
        // ---- CASE 3 ----
        {
            let mut a_list: Vec<i32> = vec![0i32; 2048];
            a_list[0] = 3i32;
            a_list[1] = 4i32;
            a_list[2] = 1i32;
            a_list[3] = 2i32;
            a_list[4] = 3i32;
            a_list[5] = 4i32;
            a_list[6] = 1i32;
            a_list[7] = 2i32;
            a_list[8] = 3i32;
            a_list[9] = 4i32;
            a_list[10] = 1i32;
            a_list[11] = 2i32;
            a_list[12] = 3i32;
            a_list[13] = 4i32;
            a_list[14] = 1i32;
            a_list[15] = 2i32;
            a_list[16] = 3i32;
            a_list[17] = 4i32;
            a_list[18] = 1i32;
            a_list[19] = 2i32;
            a_list[20] = 3i32;
            a_list[21] = 4i32;
            a_list[22] = 1i32;
            a_list[23] = 2i32;
            a_list[24] = 3i32;
            a_list[25] = 4i32;
            a_list[26] = 1i32;
            a_list[27] = 2i32;
            a_list[28] = 3i32;
            a_list[29] = 4i32;
            a_list[30] = 1i32;
            a_list[31] = 2i32;
            let mut a_n: i32 = 6i32;
            let mut a_sign: i32 = 1i32;
            let mut a_n1: i32 = 2i32;
            let mut a_n2: i32 = 1i32;
            intlst(&a_list, &mut a_n, &mut a_sign, &mut a_n1, &mut a_n2);
            out.push_str(&format!("CASE {:2}\n", 3));
            out.push_str(&format!("       N({:4})={:08X}\n", 1, a_n as u32));
            out.push_str(&format!("    SIGN({:4})={:08X}\n", 1, a_sign as u32));
            out.push_str(&format!("      N1({:4})={:08X}\n", 1, a_n1 as u32));
            out.push_str(&format!("      N2({:4})={:08X}\n", 1, a_n2 as u32));
        }
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/intlst.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
