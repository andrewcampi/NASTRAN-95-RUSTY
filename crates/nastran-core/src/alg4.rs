//! Port of `vendor/nastran95/mis/alg4.f` (`FUNCTION ALG4`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

#[allow(unused_mut, unused_variables, unused_assignments, clippy::all)]
/// Port of Fortran `FUNCTION ALG4`.
pub fn alg4(ctx: &mut crate::commons::Context, h: f32, s: f32) -> f32 {
    let mut alg4: f32 = 0.0f32;
    alg4 = f32::exp(f32::ln(h/ctx.gas.get_f32(4))/ctx.gas.get_f32(6)-ctx.gas.get_f32(2)/ctx.gas.get_f32(3)*s);
    return alg4;
}

#[cfg(test)]
#[allow(unused_mut)]
mod rusty_parity_tests {
    use super::*;

    #[test]
    fn alg4_matches_gfortran_oracle_bit_exact() {
        let mut out = String::new();
        // ---- CASE 1 ----
        {
            let mut ctx = crate::commons::Context::new();
            ctx.gas = etch_f77_rt::WordBuf::new(2048);
            ctx.gas.set_i32(1, 1);
            ctx.gas.set_i32(2, 2);
            ctx.gas.set_i32(3, 3);
            ctx.gas.set_i32(4, 4);
            ctx.gas.set_i32(5, 5);
            ctx.gas.set_i32(6, 6);
            ctx.gas.set_i32(7, 0);
            ctx.gas.set_i32(8, 1);
            ctx.gas.set_i32(9, 2);
            ctx.gas.set_i32(10, 3);
            ctx.gas.set_i32(11, 4);
            ctx.gas.set_i32(12, 5);
            ctx.gas.set_i32(13, 6);
            ctx.gas.set_i32(14, 0);
            ctx.gas.set_i32(15, 1);
            ctx.gas.set_i32(16, 2);
            let mut a_h: f32 = 2.750000_f32;
            let mut a_s: f32 = 3.000000_f32;
            let res_val = alg4(&mut ctx, a_h, a_s);
            out.push_str(&format!("CASE {:2}\n", 1));
            out.push_str(&format!("     RET({:4})={:08X}\n", 1, res_val.to_bits()));
            for w in 1..=2048i32 {
                let v = ctx.gas.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("     GAS({:4})={:08X}\n", w, v as u32));
                }
            }
        }
        // ---- CASE 2 ----
        {
            let mut ctx = crate::commons::Context::new();
            ctx.gas = etch_f77_rt::WordBuf::new(2048);
            ctx.gas.set_i32(1, 4);
            ctx.gas.set_i32(2, 5);
            ctx.gas.set_i32(3, 6);
            ctx.gas.set_i32(4, 0);
            ctx.gas.set_i32(5, 1);
            ctx.gas.set_i32(6, 2);
            ctx.gas.set_i32(7, 3);
            ctx.gas.set_i32(8, 4);
            ctx.gas.set_i32(9, 5);
            ctx.gas.set_i32(10, 6);
            ctx.gas.set_i32(11, 0);
            ctx.gas.set_i32(12, 1);
            ctx.gas.set_i32(13, 2);
            ctx.gas.set_i32(14, 3);
            ctx.gas.set_i32(15, 4);
            ctx.gas.set_i32(16, 5);
            let mut a_h: f32 = 0.000000_f32;
            let mut a_s: f32 = 0.000000_f32;
            let res_val = alg4(&mut ctx, a_h, a_s);
            out.push_str(&format!("CASE {:2}\n", 2));
            out.push_str(&format!("     RET({:4})={:08X}\n", 1, res_val.to_bits()));
            for w in 1..=2048i32 {
                let v = ctx.gas.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("     GAS({:4})={:08X}\n", w, v as u32));
                }
            }
        }
        // ---- CASE 3 ----
        {
            let mut ctx = crate::commons::Context::new();
            ctx.gas = etch_f77_rt::WordBuf::new(2048);
            ctx.gas.set_i32(1, 0);
            ctx.gas.set_i32(2, 1);
            ctx.gas.set_i32(3, 2);
            ctx.gas.set_i32(4, 3);
            ctx.gas.set_i32(5, 4);
            ctx.gas.set_i32(6, 5);
            ctx.gas.set_i32(7, 6);
            ctx.gas.set_i32(8, 0);
            ctx.gas.set_i32(9, 1);
            ctx.gas.set_i32(10, 2);
            ctx.gas.set_i32(11, 3);
            ctx.gas.set_i32(12, 4);
            ctx.gas.set_i32(13, 5);
            ctx.gas.set_i32(14, 6);
            ctx.gas.set_i32(15, 0);
            ctx.gas.set_i32(16, 1);
            let mut a_h: f32 = -1.500000_f32;
            let mut a_s: f32 = 3.500000_f32;
            let res_val = alg4(&mut ctx, a_h, a_s);
            out.push_str(&format!("CASE {:2}\n", 3));
            out.push_str(&format!("     RET({:4})={:08X}\n", 1, res_val.to_bits()));
            for w in 1..=2048i32 {
                let v = ctx.gas.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("     GAS({:4})={:08X}\n", w, v as u32));
                }
            }
        }
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/alg4.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
