//! Port of `vendor/nastran95/mis/algpb.f` (`SUBROUTINE ALGPB`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

#[allow(unused_mut, unused_variables, unused_assignments, unused_parens, clippy::all)]
/// Port of Fortran `SUBROUTINE ALGPB`.
pub fn algpb(ctx: &mut crate::commons::Context, idat: i32, ntype: &mut i32) {
    let mut itype: i32 = 0i32;
    let mut na: [i32; 4] = [2i32, 2i32, 3i32, 1i32];
    // ZERO, INTEGER, REAL, ALPHA
    // RETURN FROM NUMTYP IS            SET NTYPE TO
    // 0 -  ZERO                        1 - ALPHA
    // 1 -  INTEGER                     2 - INTEGER
    // 2 -  REAL                        3 - REAL
    // 3 -  BCD
    // BLANK IS ALPHA,  ZERO IS INTEGER UNLESS NUMTYP SET IT TO REAL
    itype = crate::numtyp::numtyp(ctx, idat) + 1;
    (*ntype) = na[etch_f77_rt::f_idx(itype)];
    return;
}

#[cfg(test)]
#[allow(unused_mut)]
mod rusty_parity_tests {
    use super::*;

    #[test]
    fn algpb_matches_gfortran_oracle_bit_exact() {
        let mut out = String::new();
        // ---- CASE 1 ----
        {
            let mut ctx = crate::commons::Context::new();
            let mut a_idat: i32 = 3i32;
            let mut a_ntype: i32 = 1i32;
            algpb(&mut ctx, a_idat, &mut a_ntype);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 1));
            out.push_str(&format!("   NTYPE({:4})={:08X}\n", 1, a_ntype as u32));
        }
        // ---- CASE 2 ----
        {
            let mut ctx = crate::commons::Context::new();
            let mut a_idat: i32 = 0i32;
            let mut a_ntype: i32 = 0i32;
            algpb(&mut ctx, a_idat, &mut a_ntype);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 2));
            out.push_str(&format!("   NTYPE({:4})={:08X}\n", 1, a_ntype as u32));
        }
        // ---- CASE 3 ----
        {
            let mut ctx = crate::commons::Context::new();
            let mut a_idat: i32 = -3i32;
            let mut a_ntype: i32 = -1i32;
            algpb(&mut ctx, a_idat, &mut a_ntype);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 3));
            out.push_str(&format!("   NTYPE({:4})={:08X}\n", 1, a_ntype as u32));
        }
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/algpb.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
