//! Port of `vendor/nastran95/mis/alg03.f` (`SUBROUTINE ALG03`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

#[allow(unused_mut, unused_variables, unused_assignments, clippy::all)]
/// Port of Fortran `SUBROUTINE ALG03`.
pub fn alg03(ctx: &mut crate::commons::Context, lnct: &mut i32, l: i32) {
    *lnct = *lnct+l;
    if *lnct <= ctx.upage.get_i32(1) {
        return;
    }
    *lnct = 1+l;
    if ctx.ud3prt.get_i32(1) != 0 {
        println!("{}", etch_f77_rt::format_record("1H1", &[]));
    }
    return;
}

#[cfg(test)]
#[allow(unused_mut)]
mod rusty_parity_tests {
    use super::*;

    #[test]
    fn alg03_matches_gfortran_oracle_bit_exact() {
        let mut out = String::new();
        // ---- CASE 1 ----
        {
            let mut ctx = crate::commons::Context::new();
            ctx.ud3prt = etch_f77_rt::WordBuf::new(2048);
            ctx.ud3prt.set_i32(1, 1);
            ctx.ud3prt.set_i32(2, 2);
            ctx.ud3prt.set_i32(3, 3);
            ctx.ud3prt.set_i32(4, 4);
            ctx.ud3prt.set_i32(5, 5);
            ctx.ud3prt.set_i32(6, 6);
            ctx.ud3prt.set_i32(7, 0);
            ctx.ud3prt.set_i32(8, 1);
            ctx.ud3prt.set_i32(9, 2);
            ctx.ud3prt.set_i32(10, 3);
            ctx.ud3prt.set_i32(11, 4);
            ctx.ud3prt.set_i32(12, 5);
            ctx.ud3prt.set_i32(13, 6);
            ctx.ud3prt.set_i32(14, 0);
            ctx.ud3prt.set_i32(15, 1);
            ctx.ud3prt.set_i32(16, 2);
            ctx.upage = etch_f77_rt::WordBuf::new(2048);
            ctx.upage.set_i32(1, 1);
            ctx.upage.set_i32(2, 2);
            ctx.upage.set_i32(3, 3);
            ctx.upage.set_i32(4, 4);
            ctx.upage.set_i32(5, 5);
            ctx.upage.set_i32(6, 6);
            ctx.upage.set_i32(7, 0);
            ctx.upage.set_i32(8, 1);
            ctx.upage.set_i32(9, 2);
            ctx.upage.set_i32(10, 3);
            ctx.upage.set_i32(11, 4);
            ctx.upage.set_i32(12, 5);
            ctx.upage.set_i32(13, 6);
            ctx.upage.set_i32(14, 0);
            ctx.upage.set_i32(15, 1);
            ctx.upage.set_i32(16, 2);
            let mut a_lnct: i32 = 1i32;
            let mut a_l: i32 = 4i32;
            alg03(&mut ctx, &mut a_lnct, a_l);
            out.push_str(&format!("CASE {:2}\n", 1));
            out.push_str(&format!("    LNCT({:4})={:08X}\n", 1, a_lnct as u32));
            for w in 1..=2048i32 {
                let v = ctx.ud3prt.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  UD3PRT({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.upage.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("   UPAGE({:4})={:08X}\n", w, v as u32));
                }
            }
        }
        // ---- CASE 2 ----
        {
            let mut ctx = crate::commons::Context::new();
            ctx.ud3prt = etch_f77_rt::WordBuf::new(2048);
            ctx.ud3prt.set_i32(1, 4);
            ctx.ud3prt.set_i32(2, 5);
            ctx.ud3prt.set_i32(3, 6);
            ctx.ud3prt.set_i32(4, 0);
            ctx.ud3prt.set_i32(5, 1);
            ctx.ud3prt.set_i32(6, 2);
            ctx.ud3prt.set_i32(7, 3);
            ctx.ud3prt.set_i32(8, 4);
            ctx.ud3prt.set_i32(9, 5);
            ctx.ud3prt.set_i32(10, 6);
            ctx.ud3prt.set_i32(11, 0);
            ctx.ud3prt.set_i32(12, 1);
            ctx.ud3prt.set_i32(13, 2);
            ctx.ud3prt.set_i32(14, 3);
            ctx.ud3prt.set_i32(15, 4);
            ctx.ud3prt.set_i32(16, 5);
            ctx.upage = etch_f77_rt::WordBuf::new(2048);
            ctx.upage.set_i32(1, 4);
            ctx.upage.set_i32(2, 5);
            ctx.upage.set_i32(3, 6);
            ctx.upage.set_i32(4, 0);
            ctx.upage.set_i32(5, 1);
            ctx.upage.set_i32(6, 2);
            ctx.upage.set_i32(7, 3);
            ctx.upage.set_i32(8, 4);
            ctx.upage.set_i32(9, 5);
            ctx.upage.set_i32(10, 6);
            ctx.upage.set_i32(11, 0);
            ctx.upage.set_i32(12, 1);
            ctx.upage.set_i32(13, 2);
            ctx.upage.set_i32(14, 3);
            ctx.upage.set_i32(15, 4);
            ctx.upage.set_i32(16, 5);
            let mut a_lnct: i32 = 0i32;
            let mut a_l: i32 = 0i32;
            alg03(&mut ctx, &mut a_lnct, a_l);
            out.push_str(&format!("CASE {:2}\n", 2));
            out.push_str(&format!("    LNCT({:4})={:08X}\n", 1, a_lnct as u32));
            for w in 1..=2048i32 {
                let v = ctx.ud3prt.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  UD3PRT({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.upage.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("   UPAGE({:4})={:08X}\n", w, v as u32));
                }
            }
        }
        // ---- CASE 3 ----
        {
            let mut ctx = crate::commons::Context::new();
            ctx.ud3prt = etch_f77_rt::WordBuf::new(2048);
            ctx.ud3prt.set_i32(1, 0);
            ctx.ud3prt.set_i32(2, 1);
            ctx.ud3prt.set_i32(3, 2);
            ctx.ud3prt.set_i32(4, 3);
            ctx.ud3prt.set_i32(5, 4);
            ctx.ud3prt.set_i32(6, 5);
            ctx.ud3prt.set_i32(7, 6);
            ctx.ud3prt.set_i32(8, 0);
            ctx.ud3prt.set_i32(9, 1);
            ctx.ud3prt.set_i32(10, 2);
            ctx.ud3prt.set_i32(11, 3);
            ctx.ud3prt.set_i32(12, 4);
            ctx.ud3prt.set_i32(13, 5);
            ctx.ud3prt.set_i32(14, 6);
            ctx.ud3prt.set_i32(15, 0);
            ctx.ud3prt.set_i32(16, 1);
            ctx.upage = etch_f77_rt::WordBuf::new(2048);
            ctx.upage.set_i32(1, 0);
            ctx.upage.set_i32(2, 1);
            ctx.upage.set_i32(3, 2);
            ctx.upage.set_i32(4, 3);
            ctx.upage.set_i32(5, 4);
            ctx.upage.set_i32(6, 5);
            ctx.upage.set_i32(7, 6);
            ctx.upage.set_i32(8, 0);
            ctx.upage.set_i32(9, 1);
            ctx.upage.set_i32(10, 2);
            ctx.upage.set_i32(11, 3);
            ctx.upage.set_i32(12, 4);
            ctx.upage.set_i32(13, 5);
            ctx.upage.set_i32(14, 6);
            ctx.upage.set_i32(15, 0);
            ctx.upage.set_i32(16, 1);
            let mut a_lnct: i32 = -2i32;
            let mut a_l: i32 = -2i32;
            alg03(&mut ctx, &mut a_lnct, a_l);
            out.push_str(&format!("CASE {:2}\n", 3));
            out.push_str(&format!("    LNCT({:4})={:08X}\n", 1, a_lnct as u32));
            for w in 1..=2048i32 {
                let v = ctx.ud3prt.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  UD3PRT({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.upage.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("   UPAGE({:4})={:08X}\n", w, v as u32));
                }
            }
        }
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/alg03.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
