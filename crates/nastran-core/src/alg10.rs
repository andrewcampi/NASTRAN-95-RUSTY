//! Port of `vendor/nastran95/mis/alg10.f` (`SUBROUTINE ALG10`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

#[allow(unused_mut, unused_variables, unused_assignments, clippy::all)]
/// Port of Fortran `SUBROUTINE ALG10`.
pub fn alg10(ctx: &mut crate::commons::Context) {
    let mut c1h: f32 = 0.0f32;
    let mut c1t: f32 = 0.0f32;
    let mut v5: f32 = 0.0f32;
    let mut vinh: f32 = 0.0f32;
    let mut vint: f32 = 0.0f32;
    let mut x1: f32 = 0.0f32;
    let mut __label: i32 = 0;
    'dispatch: loop {
        match __label {
            0 => {
                if ctx.ud300c.get_i32(17) > 1 {
                    __label = 130;
                    continue 'dispatch;
                }
                v5 = (ctx.ud300c.get_f32(8412)).powf(0.2_f32);
                vinh = 0.0_f32;
                vint = 0.0_f32;
                if ctx.ud300c.get_f32(7327 + (((1) - 1))) > 0.0 {
                    __label = 100;
                    continue 'dispatch;
                }
                c1h = 0.0_f32;
                c1t = 0.0_f32;
                ctx.ud300c.set_f32(8352 + (((1) - 1)), 0.0_f32);
                ctx.ud300c.set_f32(8382 + (((1) - 1)), 0.0_f32);
                __label = 150;
                continue 'dispatch;
            }
            100 => {
                if ctx.ud300c.get_i32(13) > 0 {
                    __label = 110;
                    continue 'dispatch;
                }
                x1 = ctx.ud300c.get_f32(7327 + (((1) - 1)))*ctx.ud300c.get_f32(1527 + (((ctx.ud300c.get_i32(2)) - 1) + ((1) - 1) * (21)))*(ctx.ud300c.get_f32(8268 + (((1) - 1)))+ctx.ud300c.get_f32(8268 + (((ctx.ud300c.get_i32(2)) - 1))))/4.0_f32;
                ctx.ud300c.set_f32(8352 + (((1) - 1)), x1);
                ctx.ud300c.set_f32(8382 + (((1) - 1)), x1);
                x1 = x1/(ctx.ud300c.get_f32(8414)*ctx.ud300c.get_f32(8413));
                c1h = ((x1*(ctx.ud300c.get_f32(4047 + (((1) - 1) + ((1) - 1) * (21)))).powf(3.4_f32)/v5)).powf(1.25_f32);
                c1t = ((x1*(ctx.ud300c.get_f32(4047 + (((ctx.ud300c.get_i32(2)) - 1) + ((1) - 1) * (21)))).powf(3.4_f32)/v5)).powf(1.25_f32);
                __label = 150;
                continue 'dispatch;
            }
            110 => {
                ctx.ud300c.set_f32(8352 + (((1) - 1)), 0.0_f32);
                c1h = 0.0_f32;
                if f32::abs(ctx.ud300c.get_f32(8184 + (((ctx.ud300c.get_i32(2)) - 1)))) > ctx.ud300c.get_f32(8427)/2.0-0.00015 && f32::abs(ctx.ud300c.get_f32(8184 + (((ctx.ud300c.get_i32(2)) - 1)))) < ctx.ud300c.get_f32(8427)/2.0+0.00015 {
                    __label = 120;
                    continue 'dispatch;
                }
                x1 = (ctx.ud300c.get_f32(897 + (((ctx.ud300c.get_i32(2)) - 1) + ((1) - 1) * (21)))-f32::sqrt((ctx.ud300c.get_f32(897 + (((ctx.ud300c.get_i32(2)) - 1) + ((1) - 1) * (21)))).powi(2)-f32::cos(ctx.ud300c.get_f32(8184 + (((ctx.ud300c.get_i32(2)) - 1))))*ctx.ud300c.get_f32(8268 + (((ctx.ud300c.get_i32(2)) - 1)))*ctx.ud300c.get_f32(7327 + (((1) - 1)))*(ctx.ud300c.get_f32(897 + (((ctx.ud300c.get_i32(2)) - 1) + ((1) - 1) * (21)))+ctx.ud300c.get_f32(897 + (((1) - 1) + ((1) - 1) * (21))))*ctx.ud300c.get_f32(1527 + (((ctx.ud300c.get_i32(2)) - 1) + ((ctx.ud300c.get_i32(17)) - 1) * (21)))))/f32::cos(ctx.ud300c.get_f32(8184 + (((ctx.ud300c.get_i32(2)) - 1))));
                ctx.ud300c.set_f32(8382 + (((1) - 1)), x1);
                c1t = ((x1/(ctx.ud300c.get_f32(8413)*ctx.ud300c.get_f32(8414)*v5)*(ctx.ud300c.get_f32(4047 + (((ctx.ud300c.get_i32(2)) - 1) + ((1) - 1) * (21)))).powf(3.4_f32))).powf(1.25_f32);
                __label = 150;
                continue 'dispatch;
            }
            120 => {
                ctx.ud300c.set_f32(8382 + (((1) - 1)), ctx.ud300c.get_f32(7327 + (((1) - 1)))*ctx.ud300c.get_f32(1527 + (((ctx.ud300c.get_i32(2)) - 1) + ((1) - 1) * (21)))/ctx.ud300c.get_f32(8268 + (((ctx.ud300c.get_i32(2)) - 1))));
                c1t = ((ctx.ud300c.get_f32(8382 + (((1) - 1)))*(ctx.ud300c.get_f32(4047 + (((ctx.ud300c.get_i32(2)) - 1) + ((1) - 1) * (21)))).powf(3.4_f32)/(v5*ctx.ud300c.get_f32(8414)*ctx.ud300c.get_f32(8413)))).powf(1.25_f32);
                __label = 150;
                continue 'dispatch;
            }
            130 => {
                vint = vint+f32::sqrt(((ctx.ud300c.get_f32(2157 + (((ctx.ud300c.get_i32(2)) - 1) + ((ctx.ud300c.get_i32(17)) - 1) * (21)))-ctx.ud300c.get_f32(2157 + (((ctx.ud300c.get_i32(2)) - 1) + ((ctx.ud300c.get_i32(17)-1) - 1) * (21))))).powi(2)+((ctx.ud300c.get_f32(897 + (((ctx.ud300c.get_i32(2)) - 1) + ((ctx.ud300c.get_i32(17)) - 1) * (21)))-ctx.ud300c.get_f32(897 + (((ctx.ud300c.get_i32(2)) - 1) + ((ctx.ud300c.get_i32(17)-1) - 1) * (21))))).powi(2))*(((ctx.ud300c.get_f32(4047 + (((ctx.ud300c.get_i32(2)) - 1) + ((ctx.ud300c.get_i32(17)) - 1) * (21)))+ctx.ud300c.get_f32(4047 + (((ctx.ud300c.get_i32(2)) - 1) + ((ctx.ud300c.get_i32(17)-1) - 1) * (21))))/2.0_f32)).powi(4)/ctx.ud300c.get_f32(8414);
                ctx.ud300c.set_f32(8382 + (((ctx.ud300c.get_i32(17)) - 1)), v5*((c1t+0.016_f32*vint)).powf(0.8_f32)/(ctx.ud300c.get_f32(4047 + (((ctx.ud300c.get_i32(2)) - 1) + ((ctx.ud300c.get_i32(17)) - 1) * (21)))).powf(3.4_f32)*ctx.ud300c.get_f32(8414)*ctx.ud300c.get_f32(8413));
                ctx.ud300c.set_f32(8352 + (((ctx.ud300c.get_i32(17)) - 1)), 0.0_f32);
                if ctx.ud300c.get_i32(17) <= ctx.ud300c.get_i32(13) {
                    __label = 140;
                    continue 'dispatch;
                }
                vinh = vinh+f32::sqrt(((ctx.ud300c.get_f32(2157 + (((1) - 1) + ((ctx.ud300c.get_i32(17)) - 1) * (21)))-ctx.ud300c.get_f32(2157 + (((1) - 1) + ((ctx.ud300c.get_i32(17)-1) - 1) * (21))))).powi(2)+((ctx.ud300c.get_f32(897 + (((1) - 1) + ((ctx.ud300c.get_i32(17)) - 1) * (21)))-ctx.ud300c.get_f32(897 + (((1) - 1) + ((ctx.ud300c.get_i32(17)-1) - 1) * (21))))).powi(2))*(((ctx.ud300c.get_f32(4047 + (((1) - 1) + ((ctx.ud300c.get_i32(17)) - 1) * (21)))+ctx.ud300c.get_f32(4047 + (((1) - 1) + ((ctx.ud300c.get_i32(17)-1) - 1) * (21))))/2.0_f32)).powi(4)/ctx.ud300c.get_f32(8414);
                ctx.ud300c.set_f32(8352 + (((ctx.ud300c.get_i32(17)) - 1)), v5*((c1h+0.016_f32*vinh)).powf(0.8_f32)/(ctx.ud300c.get_f32(4047 + (((1) - 1) + ((ctx.ud300c.get_i32(17)) - 1) * (21)))).powf(3.4_f32)*ctx.ud300c.get_f32(8414)*ctx.ud300c.get_f32(8413));
                __label = 140;
            }
            140 => {
                ctx.ud300c.set_f32(7327 + (((ctx.ud300c.get_i32(17)) - 1)), 0.5_f32*ctx.ud300c.get_f32(7327 + (((ctx.ud300c.get_i32(17)) - 1)))+0.5_f32*(((2.0_f32*ctx.ud300c.get_f32(897 + (((ctx.ud300c.get_i32(2)) - 1) + ((ctx.ud300c.get_i32(17)) - 1) * (21)))-ctx.ud300c.get_f32(8382 + (((ctx.ud300c.get_i32(17)) - 1)))*f32::cos(ctx.ud300c.get_f32(8184 + (((ctx.ud300c.get_i32(2)) - 1)))))*ctx.ud300c.get_f32(8382 + (((ctx.ud300c.get_i32(17)) - 1)))/ctx.ud300c.get_f32(8268 + (((ctx.ud300c.get_i32(2)) - 1)))+(2.0_f32*ctx.ud300c.get_f32(897 + (((1) - 1) + ((ctx.ud300c.get_i32(17)) - 1) * (21)))+ctx.ud300c.get_f32(8352 + (((ctx.ud300c.get_i32(17)) - 1)))*f32::cos(ctx.ud300c.get_f32(8184 + (((1) - 1)))))*ctx.ud300c.get_f32(8352 + (((ctx.ud300c.get_i32(17)) - 1)))/ctx.ud300c.get_f32(8268 + (((1) - 1))))/((ctx.ud300c.get_f32(897 + (((ctx.ud300c.get_i32(2)) - 1) + ((ctx.ud300c.get_i32(17)) - 1) * (21)))+ctx.ud300c.get_f32(897 + (((1) - 1) + ((ctx.ud300c.get_i32(17)) - 1) * (21))))*ctx.ud300c.get_f32(1527 + (((ctx.ud300c.get_i32(2)) - 1) + ((ctx.ud300c.get_i32(17)) - 1) * (21))))));
                if ctx.ud300c.get_f32(7327 + (((ctx.ud300c.get_i32(17)) - 1))) > 0.3 {
                    ctx.ud300c.set_f32(7327 + (((ctx.ud300c.get_i32(17)) - 1)), 0.3_f32);
                }
                if ctx.ud300c.get_f32(7327 + (((ctx.ud300c.get_i32(17)) - 1))) < 0.0 {
                    ctx.ud300c.set_f32(7327 + (((ctx.ud300c.get_i32(17)) - 1)), 0.3_f32);
                }
                __label = 150;
            }
            150 => {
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
    fn alg10_matches_gfortran_oracle_bit_exact() {
        let mut out = String::new();
        // ---- CASE 1 ----
        {
            let mut ctx = crate::commons::Context::new();
            ctx.ud300c = etch_f77_rt::WordBuf::new(2048);
            ctx.ud300c.set_i32(1, 1);
            ctx.ud300c.set_i32(2, 2);
            ctx.ud300c.set_i32(3, 3);
            ctx.ud300c.set_i32(4, 4);
            ctx.ud300c.set_i32(5, 5);
            ctx.ud300c.set_i32(6, 6);
            ctx.ud300c.set_i32(7, 0);
            ctx.ud300c.set_i32(8, 1);
            ctx.ud300c.set_i32(9, 2);
            ctx.ud300c.set_i32(10, 3);
            ctx.ud300c.set_i32(11, 4);
            ctx.ud300c.set_i32(12, 5);
            ctx.ud300c.set_i32(13, 6);
            ctx.ud300c.set_i32(14, 0);
            ctx.ud300c.set_i32(15, 1);
            ctx.ud300c.set_i32(16, 2);
            alg10(&mut ctx);
            out.push_str(&format!("CASE {:2}\n", 1));
            for w in 1..=2048i32 {
                let v = ctx.ud300c.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  UD300C({:4})={:08X}\n", w, v as u32));
                }
            }
        }
        // ---- CASE 2 ----
        {
            let mut ctx = crate::commons::Context::new();
            ctx.ud300c = etch_f77_rt::WordBuf::new(2048);
            ctx.ud300c.set_i32(1, 4);
            ctx.ud300c.set_i32(2, 5);
            ctx.ud300c.set_i32(3, 6);
            ctx.ud300c.set_i32(4, 0);
            ctx.ud300c.set_i32(5, 1);
            ctx.ud300c.set_i32(6, 2);
            ctx.ud300c.set_i32(7, 3);
            ctx.ud300c.set_i32(8, 4);
            ctx.ud300c.set_i32(9, 5);
            ctx.ud300c.set_i32(10, 6);
            ctx.ud300c.set_i32(11, 0);
            ctx.ud300c.set_i32(12, 1);
            ctx.ud300c.set_i32(13, 2);
            ctx.ud300c.set_i32(14, 3);
            ctx.ud300c.set_i32(15, 4);
            ctx.ud300c.set_i32(16, 5);
            alg10(&mut ctx);
            out.push_str(&format!("CASE {:2}\n", 2));
            for w in 1..=2048i32 {
                let v = ctx.ud300c.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  UD300C({:4})={:08X}\n", w, v as u32));
                }
            }
        }
        // ---- CASE 3 ----
        {
            let mut ctx = crate::commons::Context::new();
            ctx.ud300c = etch_f77_rt::WordBuf::new(2048);
            ctx.ud300c.set_i32(1, 0);
            ctx.ud300c.set_i32(2, 1);
            ctx.ud300c.set_i32(3, 2);
            ctx.ud300c.set_i32(4, 3);
            ctx.ud300c.set_i32(5, 4);
            ctx.ud300c.set_i32(6, 5);
            ctx.ud300c.set_i32(7, 6);
            ctx.ud300c.set_i32(8, 0);
            ctx.ud300c.set_i32(9, 1);
            ctx.ud300c.set_i32(10, 2);
            ctx.ud300c.set_i32(11, 3);
            ctx.ud300c.set_i32(12, 4);
            ctx.ud300c.set_i32(13, 5);
            ctx.ud300c.set_i32(14, 6);
            ctx.ud300c.set_i32(15, 0);
            ctx.ud300c.set_i32(16, 1);
            alg10(&mut ctx);
            out.push_str(&format!("CASE {:2}\n", 3));
            for w in 1..=2048i32 {
                let v = ctx.ud300c.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  UD300C({:4})={:08X}\n", w, v as u32));
                }
            }
        }
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/alg10.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
