//! Port of `vendor/nastran95/mis/apdoe.f` (`SUBROUTINE APDOE`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

#[allow(unused_mut, unused_variables, unused_assignments, clippy::all)]
/// Port of Fortran `SUBROUTINE APDOE`.
pub fn apdoe(id: i32, z: &[i32], start: i32, end: i32, found: &mut i32, count: &mut i32) {
    let mut i: i32 = 0i32;
    let mut j: i32 = 0i32;
    let mut look: bool = false;
    let mut __do_end_4: i32 = 0;
    let mut __do_step_4: i32 = 1;
    let mut __label: i32 = 0;
    'dispatch: loop {
        match __label {
            0 => {
                *found = 0;
                look = true;
                *count = 0;
                if start == 0 {
                    __label = 50;
                    continue 'dispatch;
                }
                i = start;
                __do_end_4 = end;
                __do_step_4 = 1;
                if (__do_step_4 > 0 && i <= __do_end_4) || (__do_step_4 < 0 && i >= __do_end_4) {
                    __label = 1000004;
                } else {
                    __label = 2000004;
                }
            }
            1000004 => {
                if look {
                    __label = 20;
                    continue 'dispatch;
                }
                if z[etch_f77_rt::f_idx(i)] == -1 {
                    look = true;
                }
                __label = 10;
                continue 'dispatch;
            }
            20 => {
                if z[etch_f77_rt::f_idx(i)] == id {
                    __label = 30;
                    continue 'dispatch;
                }
                look = false;
                __label = 10;
            }
            10 => {
                i = i + __do_step_4;
                if (__do_step_4 > 0 && i <= __do_end_4) || (__do_step_4 < 0 && i >= __do_end_4) {
                    __label = 1000004;
                    continue 'dispatch;
                }
                __label = 2000004;
            }
            2000004 => {
                __label = 50;
                continue 'dispatch;
            }
            30 => {
                *found = i;
                j = i + 2;
                *count = *count + 1;
                i = j;
                let __do_end_29 = end;
                let __do_step_29 = 1;
                while (__do_step_29 > 0 && i <= __do_end_29) || (__do_step_29 < 0 && i >= __do_end_29) {
                    if z[etch_f77_rt::f_idx(i)] == -1 {
                        __label = 50;
                        continue 'dispatch;
                    }
                    *count = *count + 1;
                    i = i + __do_step_29;
                }
                __label = 50;
            }
            50 => {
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
    fn apdoe_matches_gfortran_oracle_bit_exact() {
        let mut out = String::new();
        // ---- CASE 1 ----
        {
            let mut a_id: i32 = 5i32;
            let mut a_z: Vec<i32> = vec![0i32; 2048];
            a_z[0] = 19i32;
            a_z[1] = -9i32;
            a_z[2] = 7i32;
            a_z[3] = 0i32;
            a_z[4] = -8i32;
            a_z[5] = -4i32;
            a_z[6] = 9i32;
            a_z[7] = 8i32;
            a_z[8] = -6i32;
            a_z[9] = -7i32;
            a_z[10] = 5i32;
            a_z[11] = 3i32;
            a_z[12] = 14i32;
            a_z[13] = 1i32;
            a_z[14] = 11i32;
            a_z[15] = -1i32;
            a_z[16] = 1i32;
            a_z[17] = -2i32;
            a_z[18] = 10i32;
            a_z[19] = 13i32;
            a_z[20] = 12i32;
            a_z[21] = 9i32;
            a_z[22] = 18i32;
            a_z[23] = 18i32;
            a_z[24] = 16i32;
            a_z[25] = 10i32;
            a_z[26] = 17i32;
            a_z[27] = 10i32;
            a_z[28] = -4i32;
            a_z[29] = -7i32;
            a_z[30] = 6i32;
            a_z[31] = 17i32;
            let mut a_start: i32 = 2i32;
            let mut a_end: i32 = 2i32;
            let mut a_found: i32 = 1i32;
            let mut a_count: i32 = 4i32;
            apdoe(a_id, &a_z, a_start, a_end, &mut a_found, &mut a_count);
            out.push_str(&format!("CASE {:2}\n", 1));
            out.push_str(&format!("   FOUND({:4})={:08X}\n", 1, a_found as u32));
            out.push_str(&format!("   COUNT({:4})={:08X}\n", 1, a_count as u32));
        }
        // ---- CASE 2 ----
        {
            let mut a_id: i32 = 1i32;
            let mut a_z: Vec<i32> = vec![0i32; 2048];
            a_z[0] = -5i32;
            a_z[1] = 14i32;
            a_z[2] = 13i32;
            a_z[3] = -7i32;
            a_z[4] = 13i32;
            a_z[5] = 8i32;
            a_z[6] = -1i32;
            a_z[7] = 4i32;
            a_z[8] = -1i32;
            a_z[9] = 2i32;
            a_z[10] = -5i32;
            a_z[11] = -3i32;
            a_z[12] = 16i32;
            a_z[13] = 1i32;
            a_z[14] = 15i32;
            a_z[15] = 18i32;
            a_z[16] = 1i32;
            a_z[17] = 7i32;
            a_z[18] = 5i32;
            a_z[19] = 19i32;
            a_z[20] = -10i32;
            a_z[21] = 7i32;
            a_z[22] = 7i32;
            a_z[23] = -6i32;
            a_z[24] = 12i32;
            a_z[25] = 17i32;
            a_z[26] = 8i32;
            a_z[27] = 11i32;
            a_z[28] = -7i32;
            a_z[29] = 1i32;
            a_z[30] = 18i32;
            a_z[31] = 9i32;
            let mut a_start: i32 = 1i32;
            let mut a_end: i32 = 1i32;
            let mut a_found: i32 = 1i32;
            let mut a_count: i32 = 1i32;
            apdoe(a_id, &a_z, a_start, a_end, &mut a_found, &mut a_count);
            out.push_str(&format!("CASE {:2}\n", 2));
            out.push_str(&format!("   FOUND({:4})={:08X}\n", 1, a_found as u32));
            out.push_str(&format!("   COUNT({:4})={:08X}\n", 1, a_count as u32));
        }
        // ---- CASE 3 ----
        {
            let mut a_id: i32 = 4i32;
            let mut a_z: Vec<i32> = vec![0i32; 2048];
            a_z[0] = 17i32;
            a_z[1] = 7i32;
            a_z[2] = 13i32;
            a_z[3] = 19i32;
            a_z[4] = -6i32;
            a_z[5] = 0i32;
            a_z[6] = 0i32;
            a_z[7] = 13i32;
            a_z[8] = 20i32;
            a_z[9] = -4i32;
            a_z[10] = 3i32;
            a_z[11] = 14i32;
            a_z[12] = -8i32;
            a_z[13] = 11i32;
            a_z[14] = 8i32;
            a_z[15] = 7i32;
            a_z[16] = -9i32;
            a_z[17] = 19i32;
            a_z[18] = 17i32;
            a_z[19] = -6i32;
            a_z[20] = 4i32;
            a_z[21] = 7i32;
            a_z[22] = 15i32;
            a_z[23] = 19i32;
            a_z[24] = -8i32;
            a_z[25] = -1i32;
            a_z[26] = 9i32;
            a_z[27] = 7i32;
            a_z[28] = 6i32;
            a_z[29] = -7i32;
            a_z[30] = 0i32;
            a_z[31] = -7i32;
            let mut a_start: i32 = 4i32;
            let mut a_end: i32 = 3i32;
            let mut a_found: i32 = 5i32;
            let mut a_count: i32 = 4i32;
            apdoe(a_id, &a_z, a_start, a_end, &mut a_found, &mut a_count);
            out.push_str(&format!("CASE {:2}\n", 3));
            out.push_str(&format!("   FOUND({:4})={:08X}\n", 1, a_found as u32));
            out.push_str(&format!("   COUNT({:4})={:08X}\n", 1, a_count as u32));
        }
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/apdoe.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
