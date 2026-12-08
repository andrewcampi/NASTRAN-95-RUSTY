//! Port of `vendor/nastran95/mis/eqscod.f` (`SUBROUTINE EQSCOD`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

#[allow(unused_mut, unused_variables, unused_assignments, unused_parens, clippy::all)]
/// Port of Fortran `SUBROUTINE EQSCOD`.
pub fn eqscod(loc: i32, n: i32, z: &mut [i32]) {
    let mut i: i32 = 0i32;
    let mut icode: i32 = 0i32;
    let mut iloc: i32 = 0i32;
    let mut inew: i32 = 0i32;
    let mut ist: i32 = 0i32;
    let mut j: i32 = 0i32;
    let mut mend: i32 = 0i32;
    let mut ng: i32 = 0i32;
    let mut __label: i32 = 0;
    'dispatch: loop {
        match __label {
            0 => {
                i = loc;
                mend = loc+n-1;
                __label = 1;
            }
            1 => {
                ist = i;
                ng = 1;
                __label = 2;
            }
            2 => {
                if i >= mend-2 {
                    __label = 3;
                    continue 'dispatch;
                }
                if z[etch_f77_rt::f_idx(i+3)] != z[etch_f77_rt::f_idx(ist)] {
                    __label = 3;
                    continue 'dispatch;
                }
                ng = ng+1;
                i = i+3;
                __label = 2;
                continue 'dispatch;
            }
            3 => {
                if ng != 1 {
                    __label = 4;
                    continue 'dispatch;
                }
                i = i+3;
                if i >= mend-2 {
                    __label = 6;
                    continue 'dispatch;
                }
                __label = 1;
                continue 'dispatch;
            }
            4 => {
                j = 1;
                let __do_end_21 = ng;
                let __do_step_21 = 1;
                while (__do_step_21 > 0 && j <= __do_end_21) || (__do_step_21 < 0 && j >= __do_end_21) {
                    iloc = ist+3*(j-1);
                    icode = 8*j+ng;
                    inew = etch_f77_rt::lshift(icode, 26);
                    z[etch_f77_rt::f_idx(iloc+2)] = etch_f77_rt::orf(z[etch_f77_rt::f_idx(iloc+2)], inew);
                    j = j + __do_step_21;
                }
                i = i+3;
                if i >= mend-2 {
                    __label = 6;
                    continue 'dispatch;
                }
                __label = 1;
                continue 'dispatch;
            }
            6 => {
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
    fn eqscod_matches_gfortran_oracle_bit_exact() {
        let mut out = String::new();
        // ---- CASE 1 ----
        {
            let mut a_loc: i32 = 4i32;
            let mut a_n: i32 = 4i32;
            let mut a_z: Vec<i32> = vec![0i32; 2048];
            a_z[0] = 1i32;
            a_z[1] = 2i32;
            a_z[2] = 3i32;
            a_z[3] = 4i32;
            a_z[4] = 1i32;
            a_z[5] = 2i32;
            a_z[6] = 3i32;
            a_z[7] = 4i32;
            a_z[8] = 1i32;
            a_z[9] = 2i32;
            a_z[10] = 3i32;
            a_z[11] = 4i32;
            a_z[12] = 1i32;
            a_z[13] = 2i32;
            a_z[14] = 3i32;
            a_z[15] = 4i32;
            a_z[16] = 1i32;
            a_z[17] = 2i32;
            a_z[18] = 3i32;
            a_z[19] = 4i32;
            a_z[20] = 1i32;
            a_z[21] = 2i32;
            a_z[22] = 3i32;
            a_z[23] = 4i32;
            a_z[24] = 1i32;
            a_z[25] = 2i32;
            a_z[26] = 3i32;
            a_z[27] = 4i32;
            a_z[28] = 1i32;
            a_z[29] = 2i32;
            a_z[30] = 3i32;
            a_z[31] = 4i32;
            eqscod(a_loc, a_n, &mut a_z);
            out.push_str(&format!("CASE {:2}\n", 1));
            for (idx0, &val) in a_z.iter().enumerate() {
                if val == 0i32 { continue; }
                out.push_str(&format!("       Z({:4})={:08X}\n", idx0 + 1, val as u32));
            }
        }
        // ---- CASE 2 ----
        {
            let mut a_loc: i32 = 1i32;
            let mut a_n: i32 = 3i32;
            let mut a_z: Vec<i32> = vec![0i32; 2048];
            a_z[0] = 4i32;
            a_z[1] = 1i32;
            a_z[2] = 2i32;
            a_z[3] = 3i32;
            a_z[4] = 4i32;
            a_z[5] = 1i32;
            a_z[6] = 2i32;
            a_z[7] = 3i32;
            a_z[8] = 4i32;
            a_z[9] = 1i32;
            a_z[10] = 2i32;
            a_z[11] = 3i32;
            a_z[12] = 4i32;
            a_z[13] = 1i32;
            a_z[14] = 2i32;
            a_z[15] = 3i32;
            a_z[16] = 4i32;
            a_z[17] = 1i32;
            a_z[18] = 2i32;
            a_z[19] = 3i32;
            a_z[20] = 4i32;
            a_z[21] = 1i32;
            a_z[22] = 2i32;
            a_z[23] = 3i32;
            a_z[24] = 4i32;
            a_z[25] = 1i32;
            a_z[26] = 2i32;
            a_z[27] = 3i32;
            a_z[28] = 4i32;
            a_z[29] = 1i32;
            a_z[30] = 2i32;
            a_z[31] = 3i32;
            eqscod(a_loc, a_n, &mut a_z);
            out.push_str(&format!("CASE {:2}\n", 2));
            for (idx0, &val) in a_z.iter().enumerate() {
                if val == 0i32 { continue; }
                out.push_str(&format!("       Z({:4})={:08X}\n", idx0 + 1, val as u32));
            }
        }
        // ---- CASE 3 ----
        {
            let mut a_loc: i32 = 4i32;
            let mut a_n: i32 = 6i32;
            let mut a_z: Vec<i32> = vec![0i32; 2048];
            a_z[0] = 3i32;
            a_z[1] = 4i32;
            a_z[2] = 1i32;
            a_z[3] = 2i32;
            a_z[4] = 3i32;
            a_z[5] = 4i32;
            a_z[6] = 1i32;
            a_z[7] = 2i32;
            a_z[8] = 3i32;
            a_z[9] = 4i32;
            a_z[10] = 1i32;
            a_z[11] = 2i32;
            a_z[12] = 3i32;
            a_z[13] = 4i32;
            a_z[14] = 1i32;
            a_z[15] = 2i32;
            a_z[16] = 3i32;
            a_z[17] = 4i32;
            a_z[18] = 1i32;
            a_z[19] = 2i32;
            a_z[20] = 3i32;
            a_z[21] = 4i32;
            a_z[22] = 1i32;
            a_z[23] = 2i32;
            a_z[24] = 3i32;
            a_z[25] = 4i32;
            a_z[26] = 1i32;
            a_z[27] = 2i32;
            a_z[28] = 3i32;
            a_z[29] = 4i32;
            a_z[30] = 1i32;
            a_z[31] = 2i32;
            eqscod(a_loc, a_n, &mut a_z);
            out.push_str(&format!("CASE {:2}\n", 3));
            for (idx0, &val) in a_z.iter().enumerate() {
                if val == 0i32 { continue; }
                out.push_str(&format!("       Z({:4})={:08X}\n", idx0 + 1, val as u32));
            }
        }
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/eqscod.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
