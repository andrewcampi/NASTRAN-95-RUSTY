//! Port of `vendor/nastran95/mis/bishel.f` (`SUBROUTINE BISHEL`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

#[allow(unused_mut, unused_variables, unused_assignments, unused_parens, clippy::all)]
/// Port of Fortran `SUBROUTINE BISHEL`.
pub fn bishel(list: &[i32], nent: &mut i32, nterm: &mut i32, array: &mut [i32]) -> i32 {
    let mut i: i32 = 0i32;
    let mut j: i32 = 0i32;
    let mut k: i32 = 0i32;
    let mut kid: i32 = 0i32;
    let mut l: i32 = 0i32;
    let mut m: i32 = 0i32;
    let mut n: i32 = 0i32;
    let mut __label: i32 = 0;
    'dispatch: loop {
        match __label {
            0 => {
                k = 1;
                l = (*nent) + 1;
                m = (*nent) - (*nterm) + 1;
                // . LOCATE DUPLICATES...
                if (*nent) < (*nterm) {
                    __label = 50;
                    continue 'dispatch;
                }
                match etch_f77_rt::arith_cmp(list[etch_f77_rt::f_idx(1)] - array[etch_f77_rt::f_idx(m)]) {
                    -1 => { __label = 10; }
                    0 => { __label = 20; }
                    _ => { __label = 60; }
                }
                continue 'dispatch;
            }
            10 => {
                kid = list[etch_f77_rt::f_idx(1)];
                match crate::bisloc::bisloc(kid, array, (*nterm), (*nent)/(*nterm), &mut k) {
                    1 => { __label = 30; continue 'dispatch; }
                    _ => {}
                }
                __label = 20;
            }
            20 => {
                return 1;
            }
            30 => {
                // . CREATE A HOLE IN THE LIST BY MOVING THE END OF THE LIST...
                j = l-k;
                n = (*nent)+(*nterm);
                i = 1;
                let __do_end_34 = j;
                let __do_step_34 = 1;
                while (__do_step_34 > 0 && i <= __do_end_34) || (__do_step_34 < 0 && i >= __do_end_34) {
                    m = l-i;
                    array[etch_f77_rt::f_idx(n)] = array[etch_f77_rt::f_idx(m)];
                    n = n-1;
                    i = i + __do_step_34;
                }
                // . LOAD LIST INTO HOLE...
                __label = 70;
                continue 'dispatch;
            }
            50 => {
                (*nent) = 0;
                __label = 70;
                continue 'dispatch;
            }
            60 => {
                k = l;
                __label = 70;
            }
            70 => {
                i = 1;
                let __do_end_46 = (*nterm);
                let __do_step_46 = 1;
                while (__do_step_46 > 0 && i <= __do_end_46) || (__do_step_46 < 0 && i >= __do_end_46) {
                    array[etch_f77_rt::f_idx(k)] = list[etch_f77_rt::f_idx(i)];
                    k = k+1;
                    i = i + __do_step_46;
                }
                (*nent) = (*nent) + (*nterm);
                return 0;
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
    fn bishel_matches_gfortran_oracle_bit_exact() {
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
            let mut a_nent: i32 = 2i32;
            let mut a_nterm: i32 = 3i32;
            let mut a_array: Vec<i32> = vec![0i32; 2048];
            a_array[0] = 1i32;
            a_array[1] = 2i32;
            a_array[2] = 3i32;
            a_array[3] = 4i32;
            a_array[4] = 1i32;
            a_array[5] = 2i32;
            a_array[6] = 3i32;
            a_array[7] = 4i32;
            a_array[8] = 1i32;
            a_array[9] = 2i32;
            a_array[10] = 3i32;
            a_array[11] = 4i32;
            a_array[12] = 1i32;
            a_array[13] = 2i32;
            a_array[14] = 3i32;
            a_array[15] = 4i32;
            a_array[16] = 1i32;
            a_array[17] = 2i32;
            a_array[18] = 3i32;
            a_array[19] = 4i32;
            a_array[20] = 1i32;
            a_array[21] = 2i32;
            a_array[22] = 3i32;
            a_array[23] = 4i32;
            a_array[24] = 1i32;
            a_array[25] = 2i32;
            a_array[26] = 3i32;
            a_array[27] = 4i32;
            a_array[28] = 1i32;
            a_array[29] = 2i32;
            a_array[30] = 3i32;
            a_array[31] = 4i32;
            let ret_alt = bishel(&a_list, &mut a_nent, &mut a_nterm, &mut a_array);
            out.push_str(&format!("CASE {:2}\n", 1));
            out.push_str(&format!("  ALTRET({:4})={:08X}\n", 1, ret_alt as u32));
            out.push_str(&format!("    NENT({:4})={:08X}\n", 1, a_nent as u32));
            out.push_str(&format!("   NTERM({:4})={:08X}\n", 1, a_nterm as u32));
            for (idx0, &val) in a_array.iter().enumerate() {
                if val == 0i32 { continue; }
                out.push_str(&format!("   ARRAY({:4})={:08X}\n", idx0 + 1, val as u32));
            }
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
            let mut a_nent: i32 = 1i32;
            let mut a_nterm: i32 = 1i32;
            let mut a_array: Vec<i32> = vec![0i32; 2048];
            a_array[0] = 4i32;
            a_array[1] = 1i32;
            a_array[2] = 2i32;
            a_array[3] = 3i32;
            a_array[4] = 4i32;
            a_array[5] = 1i32;
            a_array[6] = 2i32;
            a_array[7] = 3i32;
            a_array[8] = 4i32;
            a_array[9] = 1i32;
            a_array[10] = 2i32;
            a_array[11] = 3i32;
            a_array[12] = 4i32;
            a_array[13] = 1i32;
            a_array[14] = 2i32;
            a_array[15] = 3i32;
            a_array[16] = 4i32;
            a_array[17] = 1i32;
            a_array[18] = 2i32;
            a_array[19] = 3i32;
            a_array[20] = 4i32;
            a_array[21] = 1i32;
            a_array[22] = 2i32;
            a_array[23] = 3i32;
            a_array[24] = 4i32;
            a_array[25] = 1i32;
            a_array[26] = 2i32;
            a_array[27] = 3i32;
            a_array[28] = 4i32;
            a_array[29] = 1i32;
            a_array[30] = 2i32;
            a_array[31] = 3i32;
            let ret_alt = bishel(&a_list, &mut a_nent, &mut a_nterm, &mut a_array);
            out.push_str(&format!("CASE {:2}\n", 2));
            out.push_str(&format!("  ALTRET({:4})={:08X}\n", 1, ret_alt as u32));
            out.push_str(&format!("    NENT({:4})={:08X}\n", 1, a_nent as u32));
            out.push_str(&format!("   NTERM({:4})={:08X}\n", 1, a_nterm as u32));
            for (idx0, &val) in a_array.iter().enumerate() {
                if val == 0i32 { continue; }
                out.push_str(&format!("   ARRAY({:4})={:08X}\n", idx0 + 1, val as u32));
            }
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
            let mut a_nent: i32 = 3i32;
            let mut a_nterm: i32 = 4i32;
            let mut a_array: Vec<i32> = vec![0i32; 2048];
            a_array[0] = 3i32;
            a_array[1] = 4i32;
            a_array[2] = 1i32;
            a_array[3] = 2i32;
            a_array[4] = 3i32;
            a_array[5] = 4i32;
            a_array[6] = 1i32;
            a_array[7] = 2i32;
            a_array[8] = 3i32;
            a_array[9] = 4i32;
            a_array[10] = 1i32;
            a_array[11] = 2i32;
            a_array[12] = 3i32;
            a_array[13] = 4i32;
            a_array[14] = 1i32;
            a_array[15] = 2i32;
            a_array[16] = 3i32;
            a_array[17] = 4i32;
            a_array[18] = 1i32;
            a_array[19] = 2i32;
            a_array[20] = 3i32;
            a_array[21] = 4i32;
            a_array[22] = 1i32;
            a_array[23] = 2i32;
            a_array[24] = 3i32;
            a_array[25] = 4i32;
            a_array[26] = 1i32;
            a_array[27] = 2i32;
            a_array[28] = 3i32;
            a_array[29] = 4i32;
            a_array[30] = 1i32;
            a_array[31] = 2i32;
            let ret_alt = bishel(&a_list, &mut a_nent, &mut a_nterm, &mut a_array);
            out.push_str(&format!("CASE {:2}\n", 3));
            out.push_str(&format!("  ALTRET({:4})={:08X}\n", 1, ret_alt as u32));
            out.push_str(&format!("    NENT({:4})={:08X}\n", 1, a_nent as u32));
            out.push_str(&format!("   NTERM({:4})={:08X}\n", 1, a_nterm as u32));
            for (idx0, &val) in a_array.iter().enumerate() {
                if val == 0i32 { continue; }
                out.push_str(&format!("   ARRAY({:4})={:08X}\n", idx0 + 1, val as u32));
            }
        }
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/bishel.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
