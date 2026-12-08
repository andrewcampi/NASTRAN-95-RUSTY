//! Port of `vendor/nastran95/mis/alamda.f` (`SUBROUTINE ALAMDA`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

#[allow(unused_mut, unused_variables, unused_assignments, unused_parens, clippy::all)]
/// Port of Fortran `SUBROUTINE ALAMDA`.
pub fn alamda(ctx: &mut crate::commons::Context, arg: f32, y: f32, blamda: &mut etch_f77_rt::Complex32) {
    let mut arg1: f32 = 0.0f32;
    let mut c1: etch_f77_rt::Complex32 = etch_f77_rt::Complex32::new(0.0f32, 0.0f32);
    let mut c2: f32 = 0.0f32;
    let mut gam: f32 = 0.0f32;
    let mut s1: f32 = 0.0f32;
    let mut scrk1: f32 = 0.0f32;
    let mut __label: i32 = 0;
    'dispatch: loop {
        match __label {
            0 => {
                scrk1 = f32::abs(ctx.blk1.get_f32(1));
                arg1 = f32::abs(arg);
                s1 = (arg-ctx.blk1.get_f32(8))*ctx.blk1.get_f32(2)+ctx.blk1.get_f32(9);
                if scrk1 > arg1 {
                    __label = 10;
                    continue 'dispatch;
                }
                gam = f32::sqrt((arg).powi(2)-(ctx.blk1.get_f32(1)).powi(2));
                c1 = f32::cos(gam*(ctx.blk1.get_f32(3)-y))-etch_f77_rt::f_cexp(ctx.blk1.get_c32(5)*s1)*f32::cos(gam*y);
                c2 = f32::cos(ctx.blk1.get_f32(3)*gam)-f32::cos(s1);
                (*blamda) = c1/c2;
                return;
            }
            10 => {
                gam = f32::sqrt((ctx.blk1.get_f32(1)).powi(2)-(arg).powi(2));
                c1 = f32::cosh(gam*(ctx.blk1.get_f32(3)-y))-etch_f77_rt::f_cexp(ctx.blk1.get_c32(5)*s1)*f32::cosh(gam*y);
                c2 = f32::cosh(ctx.blk1.get_f32(3)*gam)-f32::cos(s1);
                (*blamda) = c1/c2;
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
    fn alamda_matches_gfortran_oracle_bit_exact() {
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
            let mut a_arg: f32 = -1.750000_f32;
            let mut a_y: f32 = -0.750000_f32;
            let mut a_blamda: etch_f77_rt::Complex32 = etch_f77_rt::Complex32::new(3.250000_f32, -1.000000_f32);
            alamda(&mut ctx, a_arg, a_y, &mut a_blamda);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 1));
            out.push_str(&format!("  BLAMDA({:4})={:08X},{:08X}\n", 1, a_blamda.re.to_bits(), a_blamda.im.to_bits()));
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
            let mut a_arg: f32 = -0.250000_f32;
            let mut a_y: f32 = 0.500000_f32;
            let mut a_blamda: etch_f77_rt::Complex32 = etch_f77_rt::Complex32::new(1.250000_f32, -2.000000_f32);
            alamda(&mut ctx, a_arg, a_y, &mut a_blamda);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 2));
            out.push_str(&format!("  BLAMDA({:4})={:08X},{:08X}\n", 1, a_blamda.re.to_bits(), a_blamda.im.to_bits()));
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
            let mut a_arg: f32 = -2.500000_f32;
            let mut a_y: f32 = -0.500000_f32;
            let mut a_blamda: etch_f77_rt::Complex32 = etch_f77_rt::Complex32::new(3.500000_f32, 2.250000_f32);
            alamda(&mut ctx, a_arg, a_y, &mut a_blamda);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 3));
            out.push_str(&format!("  BLAMDA({:4})={:08X},{:08X}\n", 1, a_blamda.re.to_bits(), a_blamda.im.to_bits()));
            for w in 1..=2048i32 {
                let v = ctx.blk1.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("    BLK1({:4})={:08X}\n", w, v as u32));
                }
            }
        }
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/alamda.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
