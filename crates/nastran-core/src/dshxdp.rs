//! Port of `vendor/nastran95/mds/dshxdp.f` (`SUBROUTINE DSHXDP`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

#[allow(unused_mut, unused_variables, unused_assignments, unused_parens, clippy::all)]
/// Port of Fortran `SUBROUTINE DSHXDP`.
pub fn dshxdp(ctx: &mut crate::commons::Context, iarr: &[i32], len: i32) {
    let mut i: i32 = 0i32;
    {
        let mut __io_args: Vec<etch_f77_rt::FmtArg> = Vec::new();
        i = 1;
        let __ido_end_0 = len;
        let __ido_step_0 = 1;
        while (__ido_step_0 > 0 && i <= __ido_end_0) || (__ido_step_0 < 0 && i >= __ido_end_0) {
            etch_f77_rt::push_fmt_arg(&mut __io_args, &(iarr[etch_f77_rt::f_idx(i)]));
            i = i + __ido_step_0;
        }
        let __unit: i32 = 6;
        ctx.io.write_formatted(__unit, "200(8(1X,Z8),/)", &__io_args);
    }
    return;
}

#[cfg(test)]
#[allow(unused_mut)]
mod rusty_parity_tests {
    use super::*;

    #[test]
    fn dshxdp_matches_gfortran_oracle_bit_exact() {
        let mut out = String::new();
        // ---- CASE 1 ----
        {
            let mut ctx = crate::commons::Context::new();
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
            dshxdp(&mut ctx, &a_iarr, a_len);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 1));
        }
        // ---- CASE 2 ----
        {
            let mut ctx = crate::commons::Context::new();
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
            dshxdp(&mut ctx, &a_iarr, a_len);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 2));
        }
        // ---- CASE 3 ----
        {
            let mut ctx = crate::commons::Context::new();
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
            dshxdp(&mut ctx, &a_iarr, a_len);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 3));
        }
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/dshxdp.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
