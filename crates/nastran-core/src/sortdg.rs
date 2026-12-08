//! Port of `vendor/nastran95/mis/sortdg.f` (`SUBROUTINE SORTDG`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

#[allow(unused_mut, unused_variables, unused_assignments, unused_parens, clippy::all)]
/// Port of Fortran `SUBROUTINE SORTDG`.
pub fn sortdg(ctx: &mut crate::commons::Context, stk1: &mut [i32], stk2: &mut [i32], x1: &mut i32, x2: i32, ndeg: &[i32]) {
    let mut i: i32 = 0i32;
    let mut ind: i32 = 0i32;
    let mut istk2: i32 = 0i32;
    let mut itest: i32 = 0i32;
    let mut j: i32 = 0i32;
    let mut jstk2: i32 = 0i32;
    let mut temp: i32 = 0i32;
    let mut __do_end_4: i32 = 0;
    let mut __do_step_4: i32 = 1;
    let mut __label: i32 = 0;
    'dispatch: loop {
        match __label {
            0 => {
                ind = x2;
                __label = 10;
            }
            10 => {
                itest = 0;
                ind = ind-1;
                if ind < 1 {
                    __label = 40;
                    continue 'dispatch;
                }
                i = 1;
                __do_end_4 = ind;
                __do_step_4 = 1;
                if (__do_step_4 > 0 && i <= __do_end_4) || (__do_step_4 < 0 && i >= __do_end_4) {
                    __label = 1000004;
                } else {
                    __label = 2000004;
                }
            }
            1000004 => {
                j = i+1;
                istk2 = stk2[etch_f77_rt::f_idx(i)];
                jstk2 = stk2[etch_f77_rt::f_idx(j)];
                if ndeg[etch_f77_rt::f_idx(istk2)] <= ndeg[etch_f77_rt::f_idx(jstk2)] {
                    __label = 30;
                    continue 'dispatch;
                }
                itest = 1;
                temp = stk2[etch_f77_rt::f_idx(i)];
                stk2[etch_f77_rt::f_idx(i)] = stk2[etch_f77_rt::f_idx(j)];
                stk2[etch_f77_rt::f_idx(j)] = temp;
                __label = 30;
            }
            30 => {
                i = i + __do_step_4;
                if (__do_step_4 > 0 && i <= __do_end_4) || (__do_step_4 < 0 && i >= __do_end_4) {
                    __label = 1000004;
                    continue 'dispatch;
                }
                __label = 2000004;
            }
            2000004 => {
                if itest == 1 {
                    __label = 10;
                    continue 'dispatch;
                }
                __label = 40;
            }
            40 => {
                i = 1;
                let __do_end_26 = x2;
                let __do_step_26 = 1;
                while (__do_step_26 > 0 && i <= __do_end_26) || (__do_step_26 < 0 && i >= __do_end_26) {
                    (*x1) = (*x1)+1;
                    stk1[etch_f77_rt::f_idx((*x1))] = stk2[etch_f77_rt::f_idx(i)];
                    i = i + __do_step_26;
                }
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
    fn sortdg_matches_gfortran_oracle_bit_exact() {
        let mut out = String::new();
        // ---- CASE 1 ----
        {
            let mut ctx = crate::commons::Context::new();
            ctx.bandg = etch_f77_rt::WordBuf::new_filled(2048, 0);
            ctx.bandg.set_i32(1, 2);
            ctx.bandg.set_i32(2, 3);
            ctx.bandg.set_i32(3, 4);
            ctx.bandg.set_i32(4, 1);
            ctx.bandg.set_i32(5, 2);
            ctx.bandg.set_i32(6, 3);
            ctx.bandg.set_i32(7, 4);
            ctx.bandg.set_i32(8, 1);
            ctx.bandg.set_i32(9, 2);
            ctx.bandg.set_i32(10, 3);
            ctx.bandg.set_i32(11, 4);
            ctx.bandg.set_i32(12, 1);
            ctx.bandg.set_i32(13, 2);
            ctx.bandg.set_i32(14, 3);
            ctx.bandg.set_i32(15, 4);
            ctx.bandg.set_i32(16, 1);
            let mut a_stk1: Vec<i32> = vec![0i32; 2048];
            a_stk1[0] = 1i32;
            a_stk1[1] = 2i32;
            a_stk1[2] = 3i32;
            a_stk1[3] = 4i32;
            a_stk1[4] = 1i32;
            a_stk1[5] = 2i32;
            a_stk1[6] = 3i32;
            a_stk1[7] = 4i32;
            a_stk1[8] = 1i32;
            a_stk1[9] = 2i32;
            a_stk1[10] = 3i32;
            a_stk1[11] = 4i32;
            a_stk1[12] = 1i32;
            a_stk1[13] = 2i32;
            a_stk1[14] = 3i32;
            a_stk1[15] = 4i32;
            a_stk1[16] = 1i32;
            a_stk1[17] = 2i32;
            a_stk1[18] = 3i32;
            a_stk1[19] = 4i32;
            a_stk1[20] = 1i32;
            a_stk1[21] = 2i32;
            a_stk1[22] = 3i32;
            a_stk1[23] = 4i32;
            a_stk1[24] = 1i32;
            a_stk1[25] = 2i32;
            a_stk1[26] = 3i32;
            a_stk1[27] = 4i32;
            a_stk1[28] = 1i32;
            a_stk1[29] = 2i32;
            a_stk1[30] = 3i32;
            a_stk1[31] = 4i32;
            let mut a_stk2: Vec<i32> = vec![0i32; 2048];
            a_stk2[0] = 1i32;
            a_stk2[1] = 2i32;
            a_stk2[2] = 3i32;
            a_stk2[3] = 4i32;
            a_stk2[4] = 1i32;
            a_stk2[5] = 2i32;
            a_stk2[6] = 3i32;
            a_stk2[7] = 4i32;
            a_stk2[8] = 1i32;
            a_stk2[9] = 2i32;
            a_stk2[10] = 3i32;
            a_stk2[11] = 4i32;
            a_stk2[12] = 1i32;
            a_stk2[13] = 2i32;
            a_stk2[14] = 3i32;
            a_stk2[15] = 4i32;
            a_stk2[16] = 1i32;
            a_stk2[17] = 2i32;
            a_stk2[18] = 3i32;
            a_stk2[19] = 4i32;
            a_stk2[20] = 1i32;
            a_stk2[21] = 2i32;
            a_stk2[22] = 3i32;
            a_stk2[23] = 4i32;
            a_stk2[24] = 1i32;
            a_stk2[25] = 2i32;
            a_stk2[26] = 3i32;
            a_stk2[27] = 4i32;
            a_stk2[28] = 1i32;
            a_stk2[29] = 2i32;
            a_stk2[30] = 3i32;
            a_stk2[31] = 4i32;
            let mut a_x1: i32 = 1i32;
            let mut a_x2: i32 = 2i32;
            let mut a_ndeg: Vec<i32> = vec![0i32; 2048];
            a_ndeg[0] = 1i32;
            a_ndeg[1] = 2i32;
            a_ndeg[2] = 3i32;
            a_ndeg[3] = 4i32;
            a_ndeg[4] = 1i32;
            a_ndeg[5] = 2i32;
            a_ndeg[6] = 3i32;
            a_ndeg[7] = 4i32;
            a_ndeg[8] = 1i32;
            a_ndeg[9] = 2i32;
            a_ndeg[10] = 3i32;
            a_ndeg[11] = 4i32;
            a_ndeg[12] = 1i32;
            a_ndeg[13] = 2i32;
            a_ndeg[14] = 3i32;
            a_ndeg[15] = 4i32;
            a_ndeg[16] = 1i32;
            a_ndeg[17] = 2i32;
            a_ndeg[18] = 3i32;
            a_ndeg[19] = 4i32;
            a_ndeg[20] = 1i32;
            a_ndeg[21] = 2i32;
            a_ndeg[22] = 3i32;
            a_ndeg[23] = 4i32;
            a_ndeg[24] = 1i32;
            a_ndeg[25] = 2i32;
            a_ndeg[26] = 3i32;
            a_ndeg[27] = 4i32;
            a_ndeg[28] = 1i32;
            a_ndeg[29] = 2i32;
            a_ndeg[30] = 3i32;
            a_ndeg[31] = 4i32;
            sortdg(&mut ctx, &mut a_stk1, &mut a_stk2, &mut a_x1, a_x2, &a_ndeg);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 1));
            for (idx0, &val) in a_stk1.iter().enumerate() {
                if val == 0i32 { continue; }
                out.push_str(&format!("    STK1({:4})={:08X}\n", idx0 + 1, val as u32));
            }
            for (idx0, &val) in a_stk2.iter().enumerate() {
                if val == 0i32 { continue; }
                out.push_str(&format!("    STK2({:4})={:08X}\n", idx0 + 1, val as u32));
            }
            out.push_str(&format!("      X1({:4})={:08X}\n", 1, a_x1 as u32));
            for w in 1..=2048i32 {
                let v = ctx.bandg.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("   BANDG({:4})={:08X}\n", w, v as u32));
                }
            }
        }
        // ---- CASE 2 ----
        {
            let mut ctx = crate::commons::Context::new();
            ctx.bandg = etch_f77_rt::WordBuf::new_filled(2048, 0);
            ctx.bandg.set_i32(1, 1);
            ctx.bandg.set_i32(2, 2);
            ctx.bandg.set_i32(3, 3);
            ctx.bandg.set_i32(4, 4);
            ctx.bandg.set_i32(5, 1);
            ctx.bandg.set_i32(6, 2);
            ctx.bandg.set_i32(7, 3);
            ctx.bandg.set_i32(8, 4);
            ctx.bandg.set_i32(9, 1);
            ctx.bandg.set_i32(10, 2);
            ctx.bandg.set_i32(11, 3);
            ctx.bandg.set_i32(12, 4);
            ctx.bandg.set_i32(13, 1);
            ctx.bandg.set_i32(14, 2);
            ctx.bandg.set_i32(15, 3);
            ctx.bandg.set_i32(16, 4);
            let mut a_stk1: Vec<i32> = vec![0i32; 2048];
            a_stk1[0] = 4i32;
            a_stk1[1] = 1i32;
            a_stk1[2] = 2i32;
            a_stk1[3] = 3i32;
            a_stk1[4] = 4i32;
            a_stk1[5] = 1i32;
            a_stk1[6] = 2i32;
            a_stk1[7] = 3i32;
            a_stk1[8] = 4i32;
            a_stk1[9] = 1i32;
            a_stk1[10] = 2i32;
            a_stk1[11] = 3i32;
            a_stk1[12] = 4i32;
            a_stk1[13] = 1i32;
            a_stk1[14] = 2i32;
            a_stk1[15] = 3i32;
            a_stk1[16] = 4i32;
            a_stk1[17] = 1i32;
            a_stk1[18] = 2i32;
            a_stk1[19] = 3i32;
            a_stk1[20] = 4i32;
            a_stk1[21] = 1i32;
            a_stk1[22] = 2i32;
            a_stk1[23] = 3i32;
            a_stk1[24] = 4i32;
            a_stk1[25] = 1i32;
            a_stk1[26] = 2i32;
            a_stk1[27] = 3i32;
            a_stk1[28] = 4i32;
            a_stk1[29] = 1i32;
            a_stk1[30] = 2i32;
            a_stk1[31] = 3i32;
            let mut a_stk2: Vec<i32> = vec![0i32; 2048];
            a_stk2[0] = 4i32;
            a_stk2[1] = 1i32;
            a_stk2[2] = 2i32;
            a_stk2[3] = 3i32;
            a_stk2[4] = 4i32;
            a_stk2[5] = 1i32;
            a_stk2[6] = 2i32;
            a_stk2[7] = 3i32;
            a_stk2[8] = 4i32;
            a_stk2[9] = 1i32;
            a_stk2[10] = 2i32;
            a_stk2[11] = 3i32;
            a_stk2[12] = 4i32;
            a_stk2[13] = 1i32;
            a_stk2[14] = 2i32;
            a_stk2[15] = 3i32;
            a_stk2[16] = 4i32;
            a_stk2[17] = 1i32;
            a_stk2[18] = 2i32;
            a_stk2[19] = 3i32;
            a_stk2[20] = 4i32;
            a_stk2[21] = 1i32;
            a_stk2[22] = 2i32;
            a_stk2[23] = 3i32;
            a_stk2[24] = 4i32;
            a_stk2[25] = 1i32;
            a_stk2[26] = 2i32;
            a_stk2[27] = 3i32;
            a_stk2[28] = 4i32;
            a_stk2[29] = 1i32;
            a_stk2[30] = 2i32;
            a_stk2[31] = 3i32;
            let mut a_x1: i32 = 1i32;
            let mut a_x2: i32 = 1i32;
            let mut a_ndeg: Vec<i32> = vec![0i32; 2048];
            a_ndeg[0] = 4i32;
            a_ndeg[1] = 1i32;
            a_ndeg[2] = 2i32;
            a_ndeg[3] = 3i32;
            a_ndeg[4] = 4i32;
            a_ndeg[5] = 1i32;
            a_ndeg[6] = 2i32;
            a_ndeg[7] = 3i32;
            a_ndeg[8] = 4i32;
            a_ndeg[9] = 1i32;
            a_ndeg[10] = 2i32;
            a_ndeg[11] = 3i32;
            a_ndeg[12] = 4i32;
            a_ndeg[13] = 1i32;
            a_ndeg[14] = 2i32;
            a_ndeg[15] = 3i32;
            a_ndeg[16] = 4i32;
            a_ndeg[17] = 1i32;
            a_ndeg[18] = 2i32;
            a_ndeg[19] = 3i32;
            a_ndeg[20] = 4i32;
            a_ndeg[21] = 1i32;
            a_ndeg[22] = 2i32;
            a_ndeg[23] = 3i32;
            a_ndeg[24] = 4i32;
            a_ndeg[25] = 1i32;
            a_ndeg[26] = 2i32;
            a_ndeg[27] = 3i32;
            a_ndeg[28] = 4i32;
            a_ndeg[29] = 1i32;
            a_ndeg[30] = 2i32;
            a_ndeg[31] = 3i32;
            sortdg(&mut ctx, &mut a_stk1, &mut a_stk2, &mut a_x1, a_x2, &a_ndeg);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 2));
            for (idx0, &val) in a_stk1.iter().enumerate() {
                if val == 0i32 { continue; }
                out.push_str(&format!("    STK1({:4})={:08X}\n", idx0 + 1, val as u32));
            }
            for (idx0, &val) in a_stk2.iter().enumerate() {
                if val == 0i32 { continue; }
                out.push_str(&format!("    STK2({:4})={:08X}\n", idx0 + 1, val as u32));
            }
            out.push_str(&format!("      X1({:4})={:08X}\n", 1, a_x1 as u32));
            for w in 1..=2048i32 {
                let v = ctx.bandg.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("   BANDG({:4})={:08X}\n", w, v as u32));
                }
            }
        }
        // ---- CASE 3 ----
        {
            let mut ctx = crate::commons::Context::new();
            ctx.bandg = etch_f77_rt::WordBuf::new_filled(2048, 0);
            ctx.bandg.set_i32(1, 4);
            ctx.bandg.set_i32(2, 1);
            ctx.bandg.set_i32(3, 2);
            ctx.bandg.set_i32(4, 3);
            ctx.bandg.set_i32(5, 4);
            ctx.bandg.set_i32(6, 1);
            ctx.bandg.set_i32(7, 2);
            ctx.bandg.set_i32(8, 3);
            ctx.bandg.set_i32(9, 4);
            ctx.bandg.set_i32(10, 1);
            ctx.bandg.set_i32(11, 2);
            ctx.bandg.set_i32(12, 3);
            ctx.bandg.set_i32(13, 4);
            ctx.bandg.set_i32(14, 1);
            ctx.bandg.set_i32(15, 2);
            ctx.bandg.set_i32(16, 3);
            let mut a_stk1: Vec<i32> = vec![0i32; 2048];
            a_stk1[0] = 3i32;
            a_stk1[1] = 4i32;
            a_stk1[2] = 1i32;
            a_stk1[3] = 2i32;
            a_stk1[4] = 3i32;
            a_stk1[5] = 4i32;
            a_stk1[6] = 1i32;
            a_stk1[7] = 2i32;
            a_stk1[8] = 3i32;
            a_stk1[9] = 4i32;
            a_stk1[10] = 1i32;
            a_stk1[11] = 2i32;
            a_stk1[12] = 3i32;
            a_stk1[13] = 4i32;
            a_stk1[14] = 1i32;
            a_stk1[15] = 2i32;
            a_stk1[16] = 3i32;
            a_stk1[17] = 4i32;
            a_stk1[18] = 1i32;
            a_stk1[19] = 2i32;
            a_stk1[20] = 3i32;
            a_stk1[21] = 4i32;
            a_stk1[22] = 1i32;
            a_stk1[23] = 2i32;
            a_stk1[24] = 3i32;
            a_stk1[25] = 4i32;
            a_stk1[26] = 1i32;
            a_stk1[27] = 2i32;
            a_stk1[28] = 3i32;
            a_stk1[29] = 4i32;
            a_stk1[30] = 1i32;
            a_stk1[31] = 2i32;
            let mut a_stk2: Vec<i32> = vec![0i32; 2048];
            a_stk2[0] = 3i32;
            a_stk2[1] = 4i32;
            a_stk2[2] = 1i32;
            a_stk2[3] = 2i32;
            a_stk2[4] = 3i32;
            a_stk2[5] = 4i32;
            a_stk2[6] = 1i32;
            a_stk2[7] = 2i32;
            a_stk2[8] = 3i32;
            a_stk2[9] = 4i32;
            a_stk2[10] = 1i32;
            a_stk2[11] = 2i32;
            a_stk2[12] = 3i32;
            a_stk2[13] = 4i32;
            a_stk2[14] = 1i32;
            a_stk2[15] = 2i32;
            a_stk2[16] = 3i32;
            a_stk2[17] = 4i32;
            a_stk2[18] = 1i32;
            a_stk2[19] = 2i32;
            a_stk2[20] = 3i32;
            a_stk2[21] = 4i32;
            a_stk2[22] = 1i32;
            a_stk2[23] = 2i32;
            a_stk2[24] = 3i32;
            a_stk2[25] = 4i32;
            a_stk2[26] = 1i32;
            a_stk2[27] = 2i32;
            a_stk2[28] = 3i32;
            a_stk2[29] = 4i32;
            a_stk2[30] = 1i32;
            a_stk2[31] = 2i32;
            let mut a_x1: i32 = 1i32;
            let mut a_x2: i32 = 3i32;
            let mut a_ndeg: Vec<i32> = vec![0i32; 2048];
            a_ndeg[0] = 3i32;
            a_ndeg[1] = 4i32;
            a_ndeg[2] = 1i32;
            a_ndeg[3] = 2i32;
            a_ndeg[4] = 3i32;
            a_ndeg[5] = 4i32;
            a_ndeg[6] = 1i32;
            a_ndeg[7] = 2i32;
            a_ndeg[8] = 3i32;
            a_ndeg[9] = 4i32;
            a_ndeg[10] = 1i32;
            a_ndeg[11] = 2i32;
            a_ndeg[12] = 3i32;
            a_ndeg[13] = 4i32;
            a_ndeg[14] = 1i32;
            a_ndeg[15] = 2i32;
            a_ndeg[16] = 3i32;
            a_ndeg[17] = 4i32;
            a_ndeg[18] = 1i32;
            a_ndeg[19] = 2i32;
            a_ndeg[20] = 3i32;
            a_ndeg[21] = 4i32;
            a_ndeg[22] = 1i32;
            a_ndeg[23] = 2i32;
            a_ndeg[24] = 3i32;
            a_ndeg[25] = 4i32;
            a_ndeg[26] = 1i32;
            a_ndeg[27] = 2i32;
            a_ndeg[28] = 3i32;
            a_ndeg[29] = 4i32;
            a_ndeg[30] = 1i32;
            a_ndeg[31] = 2i32;
            sortdg(&mut ctx, &mut a_stk1, &mut a_stk2, &mut a_x1, a_x2, &a_ndeg);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 3));
            for (idx0, &val) in a_stk1.iter().enumerate() {
                if val == 0i32 { continue; }
                out.push_str(&format!("    STK1({:4})={:08X}\n", idx0 + 1, val as u32));
            }
            for (idx0, &val) in a_stk2.iter().enumerate() {
                if val == 0i32 { continue; }
                out.push_str(&format!("    STK2({:4})={:08X}\n", idx0 + 1, val as u32));
            }
            out.push_str(&format!("      X1({:4})={:08X}\n", 1, a_x1 as u32));
            for w in 1..=2048i32 {
                let v = ctx.bandg.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("   BANDG({:4})={:08X}\n", w, v as u32));
                }
            }
        }
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/sortdg.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
