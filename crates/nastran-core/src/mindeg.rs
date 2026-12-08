//! Port of `vendor/nastran95/mis/mindeg.f` (`FUNCTION MINDEG`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

#[allow(unused_mut, unused_variables, unused_assignments, clippy::all)]
/// Port of Fortran `FUNCTION MINDEG`.
pub fn mindeg(ctx: &mut crate::commons::Context, nc: i32, ic: &[i32], ideg: &[i32]) -> i32 {
    let mut mindeg: i32 = 0i32;
    let mut i: i32 = 0i32;
    let mut m: i32 = 0i32;
    let mut __do_end_1: i32 = 0;
    let mut __do_step_1: i32 = 1;
    let mut __label: i32 = 0;
    'dispatch: loop {
        match __label {
            0 => {
                m = 600000;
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
                if etch_f77_rt::arith_cmp(m-ideg[etch_f77_rt::f_idx(i)]) <= 0 {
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
                mindeg = m;
                return mindeg;
            }
            _ => break,
        }
    }
    mindeg
}

#[cfg(test)]
#[allow(unused_mut)]
mod rusty_parity_tests {
    use super::*;

    #[test]
    fn mindeg_matches_gfortran_oracle_bit_exact() {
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
            a_ic[0] = 6i32;
            a_ic[1] = -10i32;
            a_ic[2] = 10i32;
            a_ic[3] = 11i32;
            a_ic[4] = 14i32;
            a_ic[5] = 20i32;
            a_ic[6] = 1i32;
            a_ic[7] = 20i32;
            a_ic[8] = 0i32;
            a_ic[9] = 6i32;
            a_ic[10] = 18i32;
            a_ic[11] = 12i32;
            a_ic[12] = -9i32;
            a_ic[13] = -10i32;
            a_ic[14] = 1i32;
            a_ic[15] = 5i32;
            a_ic[16] = 13i32;
            a_ic[17] = 14i32;
            a_ic[18] = 9i32;
            a_ic[19] = 20i32;
            a_ic[20] = 1i32;
            a_ic[21] = 13i32;
            a_ic[22] = 8i32;
            a_ic[23] = 4i32;
            a_ic[24] = -7i32;
            a_ic[25] = -1i32;
            a_ic[26] = 1i32;
            a_ic[27] = -6i32;
            a_ic[28] = 10i32;
            a_ic[29] = 17i32;
            a_ic[30] = 2i32;
            a_ic[31] = 9i32;
            let mut a_ideg: Vec<i32> = vec![0i32; 2048];
            a_ideg[0] = 5i32;
            a_ideg[1] = 7i32;
            a_ideg[2] = -5i32;
            a_ideg[3] = 17i32;
            a_ideg[4] = 1i32;
            a_ideg[5] = 9i32;
            a_ideg[6] = 0i32;
            a_ideg[7] = -10i32;
            a_ideg[8] = 8i32;
            a_ideg[9] = 1i32;
            a_ideg[10] = 2i32;
            a_ideg[11] = -2i32;
            a_ideg[12] = 0i32;
            a_ideg[13] = -10i32;
            a_ideg[14] = -5i32;
            a_ideg[15] = 9i32;
            a_ideg[16] = 16i32;
            a_ideg[17] = -3i32;
            a_ideg[18] = 12i32;
            a_ideg[19] = 13i32;
            a_ideg[20] = 11i32;
            a_ideg[21] = 3i32;
            a_ideg[22] = 17i32;
            a_ideg[23] = -3i32;
            a_ideg[24] = 0i32;
            a_ideg[25] = 5i32;
            a_ideg[26] = -3i32;
            a_ideg[27] = 15i32;
            a_ideg[28] = -7i32;
            a_ideg[29] = -2i32;
            a_ideg[30] = 14i32;
            a_ideg[31] = 13i32;
            let res_val = mindeg(&mut ctx, a_nc, &a_ic, &a_ideg);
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
            a_ic[0] = 17i32;
            a_ic[1] = 13i32;
            a_ic[2] = 13i32;
            a_ic[3] = -5i32;
            a_ic[4] = -2i32;
            a_ic[5] = 20i32;
            a_ic[6] = 3i32;
            a_ic[7] = 11i32;
            a_ic[8] = -9i32;
            a_ic[9] = -3i32;
            a_ic[10] = 12i32;
            a_ic[11] = -2i32;
            a_ic[12] = 13i32;
            a_ic[13] = 16i32;
            a_ic[14] = -6i32;
            a_ic[15] = -5i32;
            a_ic[16] = 8i32;
            a_ic[17] = 8i32;
            a_ic[18] = 11i32;
            a_ic[19] = -2i32;
            a_ic[20] = -8i32;
            a_ic[21] = -1i32;
            a_ic[22] = 19i32;
            a_ic[23] = -9i32;
            a_ic[24] = -6i32;
            a_ic[25] = 5i32;
            a_ic[26] = 2i32;
            a_ic[27] = -4i32;
            a_ic[28] = -7i32;
            a_ic[29] = 2i32;
            a_ic[30] = 4i32;
            a_ic[31] = 7i32;
            let mut a_ideg: Vec<i32> = vec![0i32; 2048];
            a_ideg[0] = 1i32;
            a_ideg[1] = -2i32;
            a_ideg[2] = 11i32;
            a_ideg[3] = -6i32;
            a_ideg[4] = 8i32;
            a_ideg[5] = -10i32;
            a_ideg[6] = -8i32;
            a_ideg[7] = 18i32;
            a_ideg[8] = 2i32;
            a_ideg[9] = 12i32;
            a_ideg[10] = 0i32;
            a_ideg[11] = -6i32;
            a_ideg[12] = 8i32;
            a_ideg[13] = 17i32;
            a_ideg[14] = 10i32;
            a_ideg[15] = -5i32;
            a_ideg[16] = 5i32;
            a_ideg[17] = 7i32;
            a_ideg[18] = 8i32;
            a_ideg[19] = 12i32;
            a_ideg[20] = -5i32;
            a_ideg[21] = -6i32;
            a_ideg[22] = 12i32;
            a_ideg[23] = -7i32;
            a_ideg[24] = 13i32;
            a_ideg[25] = 17i32;
            a_ideg[26] = 1i32;
            a_ideg[27] = 19i32;
            a_ideg[28] = 20i32;
            a_ideg[29] = -7i32;
            a_ideg[30] = 2i32;
            a_ideg[31] = 0i32;
            let res_val = mindeg(&mut ctx, a_nc, &a_ic, &a_ideg);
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
            let mut a_nc: i32 = 4i32;
            let mut a_ic: Vec<i32> = vec![0i32; 2048];
            a_ic[0] = 8i32;
            a_ic[1] = 18i32;
            a_ic[2] = 17i32;
            a_ic[3] = 15i32;
            a_ic[4] = 10i32;
            a_ic[5] = -5i32;
            a_ic[6] = -7i32;
            a_ic[7] = 19i32;
            a_ic[8] = -3i32;
            a_ic[9] = 4i32;
            a_ic[10] = 1i32;
            a_ic[11] = -3i32;
            a_ic[12] = -2i32;
            a_ic[13] = 12i32;
            a_ic[14] = 8i32;
            a_ic[15] = 20i32;
            a_ic[16] = 19i32;
            a_ic[17] = 9i32;
            a_ic[18] = 8i32;
            a_ic[19] = -5i32;
            a_ic[20] = -2i32;
            a_ic[21] = 19i32;
            a_ic[22] = 20i32;
            a_ic[23] = 7i32;
            a_ic[24] = 2i32;
            a_ic[25] = 16i32;
            a_ic[26] = -7i32;
            a_ic[27] = 14i32;
            a_ic[28] = 10i32;
            a_ic[29] = 11i32;
            a_ic[30] = 9i32;
            a_ic[31] = 9i32;
            let mut a_ideg: Vec<i32> = vec![0i32; 2048];
            a_ideg[0] = -8i32;
            a_ideg[1] = 14i32;
            a_ideg[2] = -9i32;
            a_ideg[3] = -9i32;
            a_ideg[4] = -9i32;
            a_ideg[5] = 16i32;
            a_ideg[6] = 4i32;
            a_ideg[7] = 16i32;
            a_ideg[8] = -6i32;
            a_ideg[9] = 20i32;
            a_ideg[10] = 16i32;
            a_ideg[11] = -1i32;
            a_ideg[12] = -2i32;
            a_ideg[13] = -1i32;
            a_ideg[14] = 6i32;
            a_ideg[15] = 1i32;
            a_ideg[16] = 18i32;
            a_ideg[17] = 7i32;
            a_ideg[18] = 4i32;
            a_ideg[19] = -4i32;
            a_ideg[20] = 13i32;
            a_ideg[21] = 20i32;
            a_ideg[22] = 5i32;
            a_ideg[23] = 13i32;
            a_ideg[24] = 17i32;
            a_ideg[25] = -4i32;
            a_ideg[26] = 16i32;
            a_ideg[27] = 20i32;
            a_ideg[28] = 3i32;
            a_ideg[29] = -7i32;
            a_ideg[30] = 0i32;
            a_ideg[31] = 19i32;
            let res_val = mindeg(&mut ctx, a_nc, &a_ic, &a_ideg);
            out.push_str(&format!("CASE {:2}\n", 3));
            out.push_str(&format!("     RET({:4})={:08X}\n", 1, res_val as u32));
            for w in 1..=2048i32 {
                let v = ctx.bands.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("   BANDS({:4})={:08X}\n", w, v as u32));
                }
            }
        }
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/mindeg.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
