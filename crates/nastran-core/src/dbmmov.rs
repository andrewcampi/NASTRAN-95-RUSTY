//! Port of `vendor/nastran95/mds/dbmmov.f` (`SUBROUTINE DBMMOV`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

#[allow(unused_mut, unused_variables, unused_assignments, unused_parens, clippy::all)]
/// Port of Fortran `SUBROUTINE DBMMOV`.
pub fn dbmmov(ctx: &mut crate::commons::Context, index1: i32, index2: i32, no: i32) {
    let mut i: i32 = 0i32;
    i = 1;
    let __do_end_4 = no;
    let __do_step_4 = 1;
    while (__do_step_4 > 0 && i <= __do_end_4) || (__do_step_4 < 0 && i >= __do_end_4) {
        { let __idx = 1 + (((index2+i-1) - 1)); let __val = ctx.zzzzzz.get_i32(1 + (((index1+i-1) - 1))); ctx.zzzzzz.set_i32(__idx, __val); }
        i = i + __do_step_4;
    }
    return;
}

#[cfg(test)]
#[allow(unused_mut)]
mod rusty_parity_tests {
    use super::*;

    #[test]
    fn dbmmov_matches_gfortran_oracle_bit_exact() {
        let mut out = String::new();
        // ---- CASE 1 ----
        {
            let mut ctx = crate::commons::Context::new();
            ctx.zzzzzz = etch_f77_rt::WordBuf::new(2048);
            ctx.zzzzzz.set_i32(1, 2);
            ctx.zzzzzz.set_i32(2, 3);
            ctx.zzzzzz.set_i32(3, 4);
            ctx.zzzzzz.set_i32(4, 1);
            ctx.zzzzzz.set_i32(5, 2);
            ctx.zzzzzz.set_i32(6, 3);
            ctx.zzzzzz.set_i32(7, 4);
            ctx.zzzzzz.set_i32(8, 1);
            ctx.zzzzzz.set_i32(9, 2);
            ctx.zzzzzz.set_i32(10, 3);
            ctx.zzzzzz.set_i32(11, 4);
            ctx.zzzzzz.set_i32(12, 1);
            ctx.zzzzzz.set_i32(13, 2);
            ctx.zzzzzz.set_i32(14, 3);
            ctx.zzzzzz.set_i32(15, 4);
            ctx.zzzzzz.set_i32(16, 1);
            let mut a_index1: i32 = 1i32;
            let mut a_index2: i32 = 2i32;
            let mut a_no: i32 = 4i32;
            dbmmov(&mut ctx, a_index1, a_index2, a_no);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 1));
            for w in 1..=2048i32 {
                let v = ctx.zzzzzz.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  ZZZZZZ({:4})={:08X}\n", w, v as u32));
                }
            }
        }
        // ---- CASE 2 ----
        {
            let mut ctx = crate::commons::Context::new();
            ctx.zzzzzz = etch_f77_rt::WordBuf::new(2048);
            ctx.zzzzzz.set_i32(1, 1);
            ctx.zzzzzz.set_i32(2, 2);
            ctx.zzzzzz.set_i32(3, 3);
            ctx.zzzzzz.set_i32(4, 4);
            ctx.zzzzzz.set_i32(5, 1);
            ctx.zzzzzz.set_i32(6, 2);
            ctx.zzzzzz.set_i32(7, 3);
            ctx.zzzzzz.set_i32(8, 4);
            ctx.zzzzzz.set_i32(9, 1);
            ctx.zzzzzz.set_i32(10, 2);
            ctx.zzzzzz.set_i32(11, 3);
            ctx.zzzzzz.set_i32(12, 4);
            ctx.zzzzzz.set_i32(13, 1);
            ctx.zzzzzz.set_i32(14, 2);
            ctx.zzzzzz.set_i32(15, 3);
            ctx.zzzzzz.set_i32(16, 4);
            let mut a_index1: i32 = 0i32;
            let mut a_index2: i32 = 0i32;
            let mut a_no: i32 = 0i32;
            dbmmov(&mut ctx, a_index1, a_index2, a_no);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 2));
            for w in 1..=2048i32 {
                let v = ctx.zzzzzz.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  ZZZZZZ({:4})={:08X}\n", w, v as u32));
                }
            }
        }
        // ---- CASE 3 ----
        {
            let mut ctx = crate::commons::Context::new();
            ctx.zzzzzz = etch_f77_rt::WordBuf::new(2048);
            ctx.zzzzzz.set_i32(1, 4);
            ctx.zzzzzz.set_i32(2, 1);
            ctx.zzzzzz.set_i32(3, 2);
            ctx.zzzzzz.set_i32(4, 3);
            ctx.zzzzzz.set_i32(5, 4);
            ctx.zzzzzz.set_i32(6, 1);
            ctx.zzzzzz.set_i32(7, 2);
            ctx.zzzzzz.set_i32(8, 3);
            ctx.zzzzzz.set_i32(9, 4);
            ctx.zzzzzz.set_i32(10, 1);
            ctx.zzzzzz.set_i32(11, 2);
            ctx.zzzzzz.set_i32(12, 3);
            ctx.zzzzzz.set_i32(13, 4);
            ctx.zzzzzz.set_i32(14, 1);
            ctx.zzzzzz.set_i32(15, 2);
            ctx.zzzzzz.set_i32(16, 3);
            let mut a_index1: i32 = -3i32;
            let mut a_index2: i32 = -3i32;
            let mut a_no: i32 = -3i32;
            dbmmov(&mut ctx, a_index1, a_index2, a_no);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 3));
            for w in 1..=2048i32 {
                let v = ctx.zzzzzz.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  ZZZZZZ({:4})={:08X}\n", w, v as u32));
                }
            }
        }
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/dbmmov.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
