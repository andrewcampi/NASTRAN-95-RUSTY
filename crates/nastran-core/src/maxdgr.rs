//! Port of `vendor/nastran95/mis/maxdgr.f` (`FUNCTION MAXDGR`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

#[allow(unused_mut, unused_variables, unused_assignments, clippy::all)]
/// Port of Fortran `FUNCTION MAXDGR`.
pub fn maxdgr(ctx: &mut crate::commons::Context, nc: i32, ic: &[i32], ideg: &[i32]) -> i32 {
    let mut maxdgr: i32 = 0i32;
    let mut i: i32 = 0i32;
    let mut m: i32 = 0i32;
    let mut __do_end_1: i32 = 0;
    let mut __do_step_1: i32 = 1;
    let mut __label: i32 = 0;
    'dispatch: loop {
        match __label {
            0 => {
                // THIS ROUTINE IS USED ONLY IN BANDIT MODULE
                // THIS FUNCTION HAS AS ITS VALUE THE MAXIMUM DEGREE OF ANY NODE OF
                // COMPONENT NC IF NC.GT.0
                // IF NC.LE.0, ALL COMPONENTS ARE CONSIDERED.
                m = 0;
                i = 1;
                __do_end_1 = ctx.bands.get_i32(1);
                __do_step_1 = 1;
                if (__do_step_1 > 0 && i <= __do_end_1) || (__do_step_1 < 0 && i >= __do_end_1) {
                    __label = 1000001;
                } else {
                    __label = 2000001;
                }
            }
            1000001 => {
                match etch_f77_rt::arith_cmp(nc) {
                    -1 => { __label = 40; }
                    0 => { __label = 50; }
                    _ => { __label = 40; }
                }
                continue 'dispatch;
            }
            40 => {
                match etch_f77_rt::arith_cmp(ic[etch_f77_rt::f_idx(i)] -nc) {
                    -1 => { __label = 100; }
                    0 => { __label = 50; }
                    _ => { __label = 100; }
                }
                continue 'dispatch;
            }
            50 => {
                if etch_f77_rt::arith_cmp(ideg[etch_f77_rt::f_idx(i)]-m) <= 0 {
                    __label = 100;
                } else {
                    __label = 60;
                }
                continue 'dispatch;
            }
            60 => {
                m = ideg[etch_f77_rt::f_idx(i)];
                __label = 100;
            }
            100 => {
                i = i + __do_step_1;
                if (__do_step_1 > 0 && i <= __do_end_1) || (__do_step_1 < 0 && i >= __do_end_1) {
                    __label = 1000001;
                    continue 'dispatch;
                }
                __label = 2000001;
            }
            2000001 => {
                maxdgr = m;
                return maxdgr;
            }
            _ => break,
        }
    }
    maxdgr
}

#[cfg(test)]
#[allow(unused_mut)]
mod rusty_parity_tests {
    use super::*;

    #[test]
    fn maxdgr_matches_gfortran_oracle_bit_exact() {
        let mut out = String::new();
        // ---- CASE 1 ----
        {
            let mut ctx = crate::commons::Context::new();
            ctx.bands = etch_f77_rt::WordBuf::new(2048);
            ctx.bands.set_i32(1, 1);
            ctx.bands.set_i32(2, 2);
            ctx.bands.set_i32(3, 3);
            ctx.bands.set_i32(4, 4);
            ctx.bands.set_i32(5, 5);
            ctx.bands.set_i32(6, 6);
            ctx.bands.set_i32(7, 0);
            ctx.bands.set_i32(8, 1);
            ctx.bands.set_i32(9, 2);
            ctx.bands.set_i32(10, 3);
            ctx.bands.set_i32(11, 4);
            ctx.bands.set_i32(12, 5);
            ctx.bands.set_i32(13, 6);
            ctx.bands.set_i32(14, 0);
            ctx.bands.set_i32(15, 1);
            ctx.bands.set_i32(16, 2);
            let mut a_nc: i32 = 4i32;
            let mut a_ic: Vec<i32> = vec![0i32; 2048];
            a_ic[0] = 11i32;
            a_ic[1] = 12i32;
            a_ic[2] = 13i32;
            a_ic[3] = 9i32;
            a_ic[4] = -5i32;
            a_ic[5] = 5i32;
            a_ic[6] = 4i32;
            a_ic[7] = 1i32;
            a_ic[8] = 17i32;
            a_ic[9] = 14i32;
            a_ic[10] = -5i32;
            a_ic[11] = 4i32;
            a_ic[12] = -9i32;
            a_ic[13] = -5i32;
            a_ic[14] = -6i32;
            a_ic[15] = 12i32;
            a_ic[16] = 11i32;
            a_ic[17] = -5i32;
            a_ic[18] = 5i32;
            a_ic[19] = -4i32;
            a_ic[20] = 2i32;
            a_ic[21] = 6i32;
            a_ic[22] = -9i32;
            a_ic[23] = 16i32;
            a_ic[24] = 7i32;
            a_ic[25] = -9i32;
            a_ic[26] = -8i32;
            a_ic[27] = 13i32;
            a_ic[28] = 2i32;
            a_ic[29] = -9i32;
            a_ic[30] = -8i32;
            a_ic[31] = 4i32;
            let mut a_ideg: Vec<i32> = vec![0i32; 2048];
            a_ideg[0] = 2i32;
            a_ideg[1] = 2i32;
            a_ideg[2] = 2i32;
            a_ideg[3] = 5i32;
            a_ideg[4] = 14i32;
            a_ideg[5] = 15i32;
            a_ideg[6] = -2i32;
            a_ideg[7] = -10i32;
            a_ideg[8] = 9i32;
            a_ideg[9] = -9i32;
            a_ideg[10] = -7i32;
            a_ideg[11] = 10i32;
            a_ideg[12] = 19i32;
            a_ideg[13] = -5i32;
            a_ideg[14] = 8i32;
            a_ideg[15] = -8i32;
            a_ideg[16] = 3i32;
            a_ideg[17] = -10i32;
            a_ideg[18] = 1i32;
            a_ideg[19] = 16i32;
            a_ideg[20] = 19i32;
            a_ideg[21] = 6i32;
            a_ideg[22] = 7i32;
            a_ideg[23] = -5i32;
            a_ideg[24] = 9i32;
            a_ideg[25] = 4i32;
            a_ideg[26] = -6i32;
            a_ideg[27] = -10i32;
            a_ideg[28] = -8i32;
            a_ideg[29] = 1i32;
            a_ideg[30] = 1i32;
            a_ideg[31] = 20i32;
            let res_val = maxdgr(&mut ctx, a_nc, &a_ic, &a_ideg);
            out.push_str(&format!("CASE {:2}\n", 1));
            out.push_str(&format!("     RET({:4})={:08X}\n", 1, res_val as u32));
            for w in 1..=2048i32 {
                let v = ctx.bands.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("   BANDS({:4})={:08X}\n", w, v as u32));
                }
            }
        }
        // ---- CASE 2 ----
        {
            let mut ctx = crate::commons::Context::new();
            ctx.bands = etch_f77_rt::WordBuf::new(2048);
            ctx.bands.set_i32(1, 4);
            ctx.bands.set_i32(2, 5);
            ctx.bands.set_i32(3, 6);
            ctx.bands.set_i32(4, 0);
            ctx.bands.set_i32(5, 1);
            ctx.bands.set_i32(6, 2);
            ctx.bands.set_i32(7, 3);
            ctx.bands.set_i32(8, 4);
            ctx.bands.set_i32(9, 5);
            ctx.bands.set_i32(10, 6);
            ctx.bands.set_i32(11, 0);
            ctx.bands.set_i32(12, 1);
            ctx.bands.set_i32(13, 2);
            ctx.bands.set_i32(14, 3);
            ctx.bands.set_i32(15, 4);
            ctx.bands.set_i32(16, 5);
            let mut a_nc: i32 = 1i32;
            let mut a_ic: Vec<i32> = vec![0i32; 2048];
            a_ic[0] = -7i32;
            a_ic[1] = 6i32;
            a_ic[2] = -8i32;
            a_ic[3] = 2i32;
            a_ic[4] = -8i32;
            a_ic[5] = 13i32;
            a_ic[6] = 6i32;
            a_ic[7] = 13i32;
            a_ic[8] = 10i32;
            a_ic[9] = 16i32;
            a_ic[10] = -9i32;
            a_ic[11] = -5i32;
            a_ic[12] = 14i32;
            a_ic[13] = 14i32;
            a_ic[14] = -9i32;
            a_ic[15] = 16i32;
            a_ic[16] = 20i32;
            a_ic[17] = 5i32;
            a_ic[18] = -2i32;
            a_ic[19] = 15i32;
            a_ic[20] = 3i32;
            a_ic[21] = 11i32;
            a_ic[22] = 0i32;
            a_ic[23] = 17i32;
            a_ic[24] = 5i32;
            a_ic[25] = 15i32;
            a_ic[26] = -10i32;
            a_ic[27] = 3i32;
            a_ic[28] = 17i32;
            a_ic[29] = -8i32;
            a_ic[30] = 0i32;
            a_ic[31] = -3i32;
            let mut a_ideg: Vec<i32> = vec![0i32; 2048];
            a_ideg[0] = 6i32;
            a_ideg[1] = -2i32;
            a_ideg[2] = 9i32;
            a_ideg[3] = 13i32;
            a_ideg[4] = -5i32;
            a_ideg[5] = -4i32;
            a_ideg[6] = -8i32;
            a_ideg[7] = 7i32;
            a_ideg[8] = 4i32;
            a_ideg[9] = -3i32;
            a_ideg[10] = -2i32;
            a_ideg[11] = -10i32;
            a_ideg[12] = 12i32;
            a_ideg[13] = 8i32;
            a_ideg[14] = 3i32;
            a_ideg[15] = 9i32;
            a_ideg[16] = 11i32;
            a_ideg[17] = -2i32;
            a_ideg[18] = 18i32;
            a_ideg[19] = -7i32;
            a_ideg[20] = 11i32;
            a_ideg[21] = -10i32;
            a_ideg[22] = -9i32;
            a_ideg[23] = 7i32;
            a_ideg[24] = 5i32;
            a_ideg[25] = 17i32;
            a_ideg[26] = 12i32;
            a_ideg[27] = 18i32;
            a_ideg[28] = 18i32;
            a_ideg[29] = 14i32;
            a_ideg[30] = 4i32;
            a_ideg[31] = -1i32;
            let res_val = maxdgr(&mut ctx, a_nc, &a_ic, &a_ideg);
            out.push_str(&format!("CASE {:2}\n", 2));
            out.push_str(&format!("     RET({:4})={:08X}\n", 1, res_val as u32));
            for w in 1..=2048i32 {
                let v = ctx.bands.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("   BANDS({:4})={:08X}\n", w, v as u32));
                }
            }
        }
        // ---- CASE 3 ----
        {
            let mut ctx = crate::commons::Context::new();
            ctx.bands = etch_f77_rt::WordBuf::new(2048);
            ctx.bands.set_i32(1, 0);
            ctx.bands.set_i32(2, 1);
            ctx.bands.set_i32(3, 2);
            ctx.bands.set_i32(4, 3);
            ctx.bands.set_i32(5, 4);
            ctx.bands.set_i32(6, 5);
            ctx.bands.set_i32(7, 6);
            ctx.bands.set_i32(8, 0);
            ctx.bands.set_i32(9, 1);
            ctx.bands.set_i32(10, 2);
            ctx.bands.set_i32(11, 3);
            ctx.bands.set_i32(12, 4);
            ctx.bands.set_i32(13, 5);
            ctx.bands.set_i32(14, 6);
            ctx.bands.set_i32(15, 0);
            ctx.bands.set_i32(16, 1);
            let mut a_nc: i32 = 2i32;
            let mut a_ic: Vec<i32> = vec![0i32; 2048];
            a_ic[0] = 6i32;
            a_ic[1] = 16i32;
            a_ic[2] = -1i32;
            a_ic[3] = 13i32;
            a_ic[4] = 5i32;
            a_ic[5] = 14i32;
            a_ic[6] = 19i32;
            a_ic[7] = 3i32;
            a_ic[8] = 1i32;
            a_ic[9] = -4i32;
            a_ic[10] = 15i32;
            a_ic[11] = -1i32;
            a_ic[12] = -5i32;
            a_ic[13] = -1i32;
            a_ic[14] = 2i32;
            a_ic[15] = -2i32;
            a_ic[16] = 10i32;
            a_ic[17] = -7i32;
            a_ic[18] = 1i32;
            a_ic[19] = 15i32;
            a_ic[20] = 16i32;
            a_ic[21] = -1i32;
            a_ic[22] = 5i32;
            a_ic[23] = 9i32;
            a_ic[24] = 17i32;
            a_ic[25] = 17i32;
            a_ic[26] = 17i32;
            a_ic[27] = 12i32;
            a_ic[28] = 15i32;
            a_ic[29] = 7i32;
            a_ic[30] = 15i32;
            a_ic[31] = 0i32;
            let mut a_ideg: Vec<i32> = vec![0i32; 2048];
            a_ideg[0] = 11i32;
            a_ideg[1] = 12i32;
            a_ideg[2] = 5i32;
            a_ideg[3] = 17i32;
            a_ideg[4] = -8i32;
            a_ideg[5] = 14i32;
            a_ideg[6] = -8i32;
            a_ideg[7] = -9i32;
            a_ideg[8] = 11i32;
            a_ideg[9] = -2i32;
            a_ideg[10] = 11i32;
            a_ideg[11] = 4i32;
            a_ideg[12] = -7i32;
            a_ideg[13] = 15i32;
            a_ideg[14] = 2i32;
            a_ideg[15] = -7i32;
            a_ideg[16] = -9i32;
            a_ideg[17] = 4i32;
            a_ideg[18] = -9i32;
            a_ideg[19] = 17i32;
            a_ideg[20] = -2i32;
            a_ideg[21] = 4i32;
            a_ideg[22] = 5i32;
            a_ideg[23] = 8i32;
            a_ideg[24] = -1i32;
            a_ideg[25] = -7i32;
            a_ideg[26] = -8i32;
            a_ideg[27] = 5i32;
            a_ideg[28] = 13i32;
            a_ideg[29] = 9i32;
            a_ideg[30] = 6i32;
            a_ideg[31] = 15i32;
            let res_val = maxdgr(&mut ctx, a_nc, &a_ic, &a_ideg);
            out.push_str(&format!("CASE {:2}\n", 3));
            out.push_str(&format!("     RET({:4})={:08X}\n", 1, res_val as u32));
            for w in 1..=2048i32 {
                let v = ctx.bands.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("   BANDS({:4})={:08X}\n", w, v as u32));
                }
            }
        }
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/maxdgr.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
