//! Port of `vendor/nastran95/mis/akp2.f` (`SUBROUTINE AKP2`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

#[allow(unused_mut, unused_variables, unused_assignments, unused_parens, clippy::all)]
/// Port of Fortran `SUBROUTINE AKP2`.
pub fn akp2(ctx: &mut crate::commons::Context) {
    let mut c1: f32 = 0.0f32;
    let mut c2: f32 = 0.0f32;
    let mut d1: f32 = 0.0f32;
    let mut d2: f32 = 0.0f32;
    let mut dc1da: f32 = 0.0f32;
    let mut dc2da: f32 = 0.0f32;
    let mut dgda: f32 = 0.0f32;
    let mut gam: f32 = 0.0f32;
    let mut s1: f32 = 0.0f32;
    gam = f32::sqrt((ctx.blk1.get_f32(8)).powi(2)-(ctx.blk1.get_f32(1)).powi(2));
    s1 = ctx.blk1.get_f32(3)*gam;
    c1 = (ctx.blk1.get_f32(9)-s1)/2.0_f32;
    c2 = (ctx.blk1.get_f32(9)+s1)/2.0_f32;
    dgda = ctx.blk1.get_f32(8)/gam;
    d1 = ctx.blk1.get_f32(2)/2.0_f32;
    d2 = ctx.blk1.get_f32(3)/2.0_f32*dgda;
    dc1da = d1-d2;
    dc2da = d1+d2;
    { let __val = 1.0_f32/gam*dgda+ctx.blk1.get_f32(3)*f32::cos(s1)/f32::sin(s1)*dgda-f32::cos(c1)/f32::sin(c1)*dc1da-f32::cos(c2)/f32::sin(c2)*dc2da; ctx.blk1.set_f32(11, __val); }
    return;
}

#[cfg(test)]
#[allow(unused_mut)]
mod rusty_parity_tests {
    use super::*;

    #[test]
    fn akp2_matches_gfortran_oracle_bit_exact() {
        let mut out = String::new();
        // ---- CASE 1 ----
        {
            let mut ctx = crate::commons::Context::new();
            ctx.blk1 = etch_f77_rt::WordBuf::new(2048);
            ctx.blk1.set_i32(1, 2);
            ctx.blk1.set_i32(2, 3);
            ctx.blk1.set_i32(3, 4);
            ctx.blk1.set_i32(4, 1);
            ctx.blk1.set_i32(5, 2);
            ctx.blk1.set_i32(6, 3);
            ctx.blk1.set_i32(7, 4);
            ctx.blk1.set_i32(8, 1);
            ctx.blk1.set_i32(9, 2);
            ctx.blk1.set_i32(10, 3);
            ctx.blk1.set_i32(11, 4);
            ctx.blk1.set_i32(12, 1);
            ctx.blk1.set_i32(13, 2);
            ctx.blk1.set_i32(14, 3);
            ctx.blk1.set_i32(15, 4);
            ctx.blk1.set_i32(16, 1);
            akp2(&mut ctx);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 1));
            for w in 1..=2048i32 {
                let v = ctx.blk1.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("    BLK1({:4})={:08X}\n", w, v as u32));
                }
            }
        }
        // ---- CASE 2 ----
        {
            let mut ctx = crate::commons::Context::new();
            ctx.blk1 = etch_f77_rt::WordBuf::new(2048);
            ctx.blk1.set_i32(1, 1);
            ctx.blk1.set_i32(2, 2);
            ctx.blk1.set_i32(3, 3);
            ctx.blk1.set_i32(4, 4);
            ctx.blk1.set_i32(5, 1);
            ctx.blk1.set_i32(6, 2);
            ctx.blk1.set_i32(7, 3);
            ctx.blk1.set_i32(8, 4);
            ctx.blk1.set_i32(9, 1);
            ctx.blk1.set_i32(10, 2);
            ctx.blk1.set_i32(11, 3);
            ctx.blk1.set_i32(12, 4);
            ctx.blk1.set_i32(13, 1);
            ctx.blk1.set_i32(14, 2);
            ctx.blk1.set_i32(15, 3);
            ctx.blk1.set_i32(16, 4);
            akp2(&mut ctx);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 2));
            for w in 1..=2048i32 {
                let v = ctx.blk1.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("    BLK1({:4})={:08X}\n", w, v as u32));
                }
            }
        }
        // ---- CASE 3 ----
        {
            let mut ctx = crate::commons::Context::new();
            ctx.blk1 = etch_f77_rt::WordBuf::new(2048);
            ctx.blk1.set_i32(1, 4);
            ctx.blk1.set_i32(2, 1);
            ctx.blk1.set_i32(3, 2);
            ctx.blk1.set_i32(4, 3);
            ctx.blk1.set_i32(5, 4);
            ctx.blk1.set_i32(6, 1);
            ctx.blk1.set_i32(7, 2);
            ctx.blk1.set_i32(8, 3);
            ctx.blk1.set_i32(9, 4);
            ctx.blk1.set_i32(10, 1);
            ctx.blk1.set_i32(11, 2);
            ctx.blk1.set_i32(12, 3);
            ctx.blk1.set_i32(13, 4);
            ctx.blk1.set_i32(14, 1);
            ctx.blk1.set_i32(15, 2);
            ctx.blk1.set_i32(16, 3);
            akp2(&mut ctx);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 3));
            for w in 1..=2048i32 {
                let v = ctx.blk1.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("    BLK1({:4})={:08X}\n", w, v as u32));
                }
            }
        }
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/akp2.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
