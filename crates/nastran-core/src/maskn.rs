//! Port of `vendor/nastran95/mis/maskn.f` (`FUNCTION MASKN`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

#[allow(unused_mut, unused_variables, unused_assignments, unused_parens, clippy::all)]
/// Port of Fortran `FUNCTION MASKN`.
pub fn maskn(ctx: &mut crate::commons::Context, l2: i32, l1: i32) -> i32 {
    let mut maskn: i32 = 0i32;
    let mut l11: i32 = 0i32;
    if l2 < l1 {
        crate::errtrc::errtrc(ctx, (etch_f77_rt::FStr::from_literal("MASKN ")).as_ref(), l2-l1);
    }
    maskn = etch_f77_rt::lshift(1, l2) - 1;
    if l1 > 1 {
        maskn = etch_f77_rt::lshift(etch_f77_rt::rshift(maskn, l1-1), l1-1);
    }
    return maskn;
}

#[cfg(test)]
#[allow(unused_mut)]
mod rusty_parity_tests {
    use super::*;

    #[test]
    fn maskn_matches_gfortran_oracle_bit_exact() {
        let mut out = String::new();
        // ---- CASE 1 ----
        {
            let mut ctx = crate::commons::Context::new();
            let mut a_l2: i32 = 3i32;
            let mut a_l1: i32 = 3i32;
            let res_val = maskn(&mut ctx, a_l2, a_l1);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 1));
            out.push_str(&format!("     RET({:4})={:08X}\n", 1, res_val as u32));
        }
        // ---- CASE 2 ----
        {
            let mut ctx = crate::commons::Context::new();
            let mut a_l2: i32 = 0i32;
            let mut a_l1: i32 = 0i32;
            let res_val = maskn(&mut ctx, a_l2, a_l1);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 2));
            out.push_str(&format!("     RET({:4})={:08X}\n", 1, res_val as u32));
        }
        // ---- CASE 3 ----
        {
            let mut ctx = crate::commons::Context::new();
            let mut a_l2: i32 = -4i32;
            let mut a_l1: i32 = -1i32;
            let res_val = maskn(&mut ctx, a_l2, a_l1);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 3));
            out.push_str(&format!("     RET({:4})={:08X}\n", 1, res_val as u32));
        }
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/maskn.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
