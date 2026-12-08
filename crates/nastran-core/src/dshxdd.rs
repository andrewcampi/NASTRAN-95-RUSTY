//! Port of `vendor/nastran95/mds/dshxdd.f` (`SUBROUTINE DSHXDD`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

#[allow(unused_mut, unused_variables, unused_assignments, unused_parens, clippy::all)]
/// Port of Fortran `SUBROUTINE DSHXDD`.
pub fn dshxdd(ctx: &mut crate::commons::Context, ii: i32, iarr: &[i32], len: i32) {
    let mut i: i32 = 0i32;
    let mut k: i32 = 0i32;
    k = 1;
    let __do_end_4 = len;
    let __do_step_4 = 1;
    while (__do_step_4 > 0 && k <= __do_end_4) || (__do_step_4 < 0 && k >= __do_end_4) {
        ctx.dsbuff.set_i32(1 + (((k) - 1)), iarr[etch_f77_rt::f_idx(k)]);
        k = k + __do_step_4;
    }
    {
        let mut __io_args: Vec<etch_f77_rt::FmtArg> = Vec::new();
        etch_f77_rt::push_fmt_arg(&mut __io_args, &(ii));
        i = 1;
        let __ido_end_0 = len;
        let __ido_step_0 = 1;
        while (__ido_step_0 > 0 && i <= __ido_end_0) || (__ido_step_0 < 0 && i >= __ido_end_0) {
            etch_f77_rt::push_fmt_arg(&mut __io_args, &(ctx.dsbuff.get_i32(1 + (((i) - 1)))));
            i = i + __ido_step_0;
        }
        let __unit: i32 = 6;
        ctx.io.write_formatted(__unit, "I5,200(8(1X,Z8),/)", &__io_args);
    }
    return;
}

#[cfg(test)]
#[allow(unused_mut)]
mod rusty_parity_tests {
    use super::*;

    #[test]
    fn dshxdd_matches_gfortran_oracle_bit_exact() {
        let mut out = String::new();
        // ---- CASE 1 ----
        {
            let mut ctx = crate::commons::Context::new();
            ctx.dsbuff = etch_f77_rt::WordBuf::new(2048);
            ctx.dsbuff.set_i32(1, 2);
            ctx.dsbuff.set_i32(2, 3);
            ctx.dsbuff.set_i32(3, 4);
            ctx.dsbuff.set_i32(4, 1);
            ctx.dsbuff.set_i32(5, 2);
            ctx.dsbuff.set_i32(6, 3);
            ctx.dsbuff.set_i32(7, 4);
            ctx.dsbuff.set_i32(8, 1);
            ctx.dsbuff.set_i32(9, 2);
            ctx.dsbuff.set_i32(10, 3);
            ctx.dsbuff.set_i32(11, 4);
            ctx.dsbuff.set_i32(12, 1);
            ctx.dsbuff.set_i32(13, 2);
            ctx.dsbuff.set_i32(14, 3);
            ctx.dsbuff.set_i32(15, 4);
            ctx.dsbuff.set_i32(16, 1);
            let mut a_ii: i32 = 3i32;
            let mut a_iarr: [i32; 10000] = [0i32; 10000];
            a_iarr[0] = 1i32;
            a_iarr[1] = 2i32;
            a_iarr[2] = 3i32;
            a_iarr[3] = 4i32;
            a_iarr[4] = 1i32;
            a_iarr[5] = 2i32;
            a_iarr[6] = 3i32;
            a_iarr[7] = 4i32;
            a_iarr[8] = 1i32;
            a_iarr[9] = 2i32;
            a_iarr[10] = 3i32;
            a_iarr[11] = 4i32;
            a_iarr[12] = 1i32;
            a_iarr[13] = 2i32;
            a_iarr[14] = 3i32;
            a_iarr[15] = 4i32;
            a_iarr[16] = 1i32;
            a_iarr[17] = 2i32;
            a_iarr[18] = 3i32;
            a_iarr[19] = 4i32;
            a_iarr[20] = 1i32;
            a_iarr[21] = 2i32;
            a_iarr[22] = 3i32;
            a_iarr[23] = 4i32;
            a_iarr[24] = 1i32;
            a_iarr[25] = 2i32;
            a_iarr[26] = 3i32;
            a_iarr[27] = 4i32;
            a_iarr[28] = 1i32;
            a_iarr[29] = 2i32;
            a_iarr[30] = 3i32;
            a_iarr[31] = 4i32;
            let mut a_len: i32 = 4i32;
            dshxdd(&mut ctx, a_ii, &a_iarr, a_len);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 1));
            for w in 1..=2048i32 {
                let v = ctx.dsbuff.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  DSBUFF({:4})={:08X}\n", w, v as u32));
                }
            }
        }
        // ---- CASE 2 ----
        {
            let mut ctx = crate::commons::Context::new();
            ctx.dsbuff = etch_f77_rt::WordBuf::new(2048);
            ctx.dsbuff.set_i32(1, 1);
            ctx.dsbuff.set_i32(2, 2);
            ctx.dsbuff.set_i32(3, 3);
            ctx.dsbuff.set_i32(4, 4);
            ctx.dsbuff.set_i32(5, 1);
            ctx.dsbuff.set_i32(6, 2);
            ctx.dsbuff.set_i32(7, 3);
            ctx.dsbuff.set_i32(8, 4);
            ctx.dsbuff.set_i32(9, 1);
            ctx.dsbuff.set_i32(10, 2);
            ctx.dsbuff.set_i32(11, 3);
            ctx.dsbuff.set_i32(12, 4);
            ctx.dsbuff.set_i32(13, 1);
            ctx.dsbuff.set_i32(14, 2);
            ctx.dsbuff.set_i32(15, 3);
            ctx.dsbuff.set_i32(16, 4);
            let mut a_ii: i32 = 1i32;
            let mut a_iarr: [i32; 10000] = [0i32; 10000];
            a_iarr[0] = 4i32;
            a_iarr[1] = 1i32;
            a_iarr[2] = 2i32;
            a_iarr[3] = 3i32;
            a_iarr[4] = 4i32;
            a_iarr[5] = 1i32;
            a_iarr[6] = 2i32;
            a_iarr[7] = 3i32;
            a_iarr[8] = 4i32;
            a_iarr[9] = 1i32;
            a_iarr[10] = 2i32;
            a_iarr[11] = 3i32;
            a_iarr[12] = 4i32;
            a_iarr[13] = 1i32;
            a_iarr[14] = 2i32;
            a_iarr[15] = 3i32;
            a_iarr[16] = 4i32;
            a_iarr[17] = 1i32;
            a_iarr[18] = 2i32;
            a_iarr[19] = 3i32;
            a_iarr[20] = 4i32;
            a_iarr[21] = 1i32;
            a_iarr[22] = 2i32;
            a_iarr[23] = 3i32;
            a_iarr[24] = 4i32;
            a_iarr[25] = 1i32;
            a_iarr[26] = 2i32;
            a_iarr[27] = 3i32;
            a_iarr[28] = 4i32;
            a_iarr[29] = 1i32;
            a_iarr[30] = 2i32;
            a_iarr[31] = 3i32;
            let mut a_len: i32 = 3i32;
            dshxdd(&mut ctx, a_ii, &a_iarr, a_len);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 2));
            for w in 1..=2048i32 {
                let v = ctx.dsbuff.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  DSBUFF({:4})={:08X}\n", w, v as u32));
                }
            }
        }
        // ---- CASE 3 ----
        {
            let mut ctx = crate::commons::Context::new();
            ctx.dsbuff = etch_f77_rt::WordBuf::new(2048);
            ctx.dsbuff.set_i32(1, 4);
            ctx.dsbuff.set_i32(2, 1);
            ctx.dsbuff.set_i32(3, 2);
            ctx.dsbuff.set_i32(4, 3);
            ctx.dsbuff.set_i32(5, 4);
            ctx.dsbuff.set_i32(6, 1);
            ctx.dsbuff.set_i32(7, 2);
            ctx.dsbuff.set_i32(8, 3);
            ctx.dsbuff.set_i32(9, 4);
            ctx.dsbuff.set_i32(10, 1);
            ctx.dsbuff.set_i32(11, 2);
            ctx.dsbuff.set_i32(12, 3);
            ctx.dsbuff.set_i32(13, 4);
            ctx.dsbuff.set_i32(14, 1);
            ctx.dsbuff.set_i32(15, 2);
            ctx.dsbuff.set_i32(16, 3);
            let mut a_ii: i32 = 4i32;
            let mut a_iarr: [i32; 10000] = [0i32; 10000];
            a_iarr[0] = 3i32;
            a_iarr[1] = 4i32;
            a_iarr[2] = 1i32;
            a_iarr[3] = 2i32;
            a_iarr[4] = 3i32;
            a_iarr[5] = 4i32;
            a_iarr[6] = 1i32;
            a_iarr[7] = 2i32;
            a_iarr[8] = 3i32;
            a_iarr[9] = 4i32;
            a_iarr[10] = 1i32;
            a_iarr[11] = 2i32;
            a_iarr[12] = 3i32;
            a_iarr[13] = 4i32;
            a_iarr[14] = 1i32;
            a_iarr[15] = 2i32;
            a_iarr[16] = 3i32;
            a_iarr[17] = 4i32;
            a_iarr[18] = 1i32;
            a_iarr[19] = 2i32;
            a_iarr[20] = 3i32;
            a_iarr[21] = 4i32;
            a_iarr[22] = 1i32;
            a_iarr[23] = 2i32;
            a_iarr[24] = 3i32;
            a_iarr[25] = 4i32;
            a_iarr[26] = 1i32;
            a_iarr[27] = 2i32;
            a_iarr[28] = 3i32;
            a_iarr[29] = 4i32;
            a_iarr[30] = 1i32;
            a_iarr[31] = 2i32;
            let mut a_len: i32 = 6i32;
            dshxdd(&mut ctx, a_ii, &a_iarr, a_len);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 3));
            for w in 1..=2048i32 {
                let v = ctx.dsbuff.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  DSBUFF({:4})={:08X}\n", w, v as u32));
                }
            }
        }
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/dshxdd.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
