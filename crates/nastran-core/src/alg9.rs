//! Port of `vendor/nastran95/mis/alg9.f` (`FUNCTION ALG9`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

#[allow(unused_mut, unused_variables, unused_assignments, clippy::all)]
/// Port of Fortran `FUNCTION ALG9`.
pub fn alg9(ctx: &mut crate::commons::Context, h: f32, s: f32, v2: f32) -> f32 {
    let mut alg9: f32 = 0.0f32;
    alg9 = ctx.gas.get_f32(4)*v2/(ctx.gas.get_f32(5)*ctx.gas.get_f32(1)*ctx.gas.get_f32(3)*h);
    return alg9;
}

#[cfg(test)]
#[allow(unused_mut)]
mod rusty_parity_tests {
    use super::*;

    #[test]
    fn alg9_matches_gfortran_oracle_bit_exact() {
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
            let mut a_h: f32 = -3.500000_f32;
            let mut a_s: f32 = -2.000000_f32;
            let mut a_v2: f32 = -0.750000_f32;
            let res_val = alg9(&mut ctx, a_h, a_s, a_v2);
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
            let mut a_v2: f32 = 0.000000_f32;
            let res_val = alg9(&mut ctx, a_h, a_s, a_v2);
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
            let mut a_h: f32 = 0.750000_f32;
            let mut a_s: f32 = 1.750000_f32;
            let mut a_v2: f32 = 1.250000_f32;
            let res_val = alg9(&mut ctx, a_h, a_s, a_v2);
            out.push_str(&format!("CASE {:2}\n", 3));
            out.push_str(&format!("     RET({:4})={:08X}\n", 1, res_val.to_bits()));
            for w in 1..=2048i32 {
                let v = ctx.gas.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("     GAS({:4})={:08X}\n", w, v as u32));
                }
            }
        }
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/alg9.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
