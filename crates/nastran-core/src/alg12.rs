//! Port of `vendor/nastran95/mis/alg12.f` (`SUBROUTINE ALG12`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

#[allow(unused_mut, unused_variables, unused_assignments, clippy::all)]
/// Port of Fortran `SUBROUTINE ALG12`.
pub fn alg12(ctx: &mut crate::commons::Context) {
    let mut delx: f32 = 0.0f32;
    let mut hs: f32 = 0.0f32;
    let mut j: i32 = 0i32;
    let mut k: i32 = 0i32;
    let mut l1: i32 = 0i32;
    let mut pstat: [f32; 32] = [0.0f32; 32];
    let mut xmax: f32 = 0.0f32;
    let mut xmin: f32 = 0.0f32;
    let mut xx: [f32; 32] = [0.0f32; 32];
    let mut __label: i32 = 0;
    'dispatch: loop {
        match __label {
            0 => {
                xmax = ctx.ud300c.get_f32(2157 + (((1) - 1) + ((ctx.ud300c.get_i32(1)) - 1) * (21)));
                xmin = ctx.ud300c.get_f32(2157 + (((1) - 1) + ((1) - 1) * (21)));
                j = 2;
                let __do_end_29 = ctx.ud300c.get_i32(2);
                let __do_step_29 = 1;
                while (__do_step_29 > 0 && j <= __do_end_29) || (__do_step_29 < 0 && j >= __do_end_29) {
                    if ctx.ud300c.get_f32(2157 + (((j) - 1) + ((1) - 1) * (21))) < xmin {
                        xmin = ctx.ud300c.get_f32(2157 + (((j) - 1) + ((1) - 1) * (21)));
                    }
                    if ctx.ud300c.get_f32(2157 + (((j) - 1) + ((ctx.ud300c.get_i32(1)) - 1) * (21))) > xmax {
                        xmax = ctx.ud300c.get_f32(2157 + (((j) - 1) + ((ctx.ud300c.get_i32(1)) - 1) * (21)));
                    }
                    j = j + __do_step_29;
                }
                if xmin < 0.0 {
                    xmin = xmin-1.0_f32;
                }
                l1 = (xmin-1.0) as i32;
                xmin = ((l1) as f32);
                l1 = (xmax+1.0) as i32;
                xmax = ((l1) as f32);
                delx = (xmax-xmin)/ctx.ud300c.get_f32(8418)+0.01_f32;
                xx[etch_f77_rt::f_idx(ctx.ud300c.get_i32(1)+1)] = xmin;
                xx[etch_f77_rt::f_idx(ctx.ud300c.get_i32(1)+2)] = ctx.ud300c.get_f32(8418);
                if ctx.ud300c.get_i32(22) == 2 {
                    __label = 134;
                    continue 'dispatch;
                }
                pstat[etch_f77_rt::f_idx(ctx.ud300c.get_i32(1)+1)] = ctx.ud300c.get_f32(8420);
                pstat[etch_f77_rt::f_idx(ctx.ud300c.get_i32(1)+2)] = ctx.ud300c.get_f32(8419);
                j = 1;
                k = 1;
                __label = 110;
            }
            110 => {
                ctx.ud300c.set_i32(17, 1);
                let __do_end_46 = ctx.ud300c.get_i32(1);
                let __do_step_46 = 1;
                while (__do_step_46 > 0 && ctx.ud300c.get_i32(17) <= __do_end_46) || (__do_step_46 < 0 && ctx.ud300c.get_i32(17) >= __do_end_46) {
                    hs = ctx.ud300c.get_f32(2787 + (((j) - 1) + ((ctx.ud300c.get_i32(17)) - 1) * (21)))-((ctx.ud300c.get_f32(4677 + (((j) - 1) + ((ctx.ud300c.get_i32(17)) - 1) * (21)))).powi(2)+(ctx.ud300c.get_f32(4047 + (((j) - 1) + ((ctx.ud300c.get_i32(17)) - 1) * (21)))).powi(2))/(2.0_f32*ctx.ud300c.get_f32(8416)*ctx.ud300c.get_f32(8415));
                    if hs < ctx.ud300c.get_f32(8425) {
                        hs = ctx.ud300c.get_f32(8425);
                    }
                    pstat[etch_f77_rt::f_idx(ctx.ud300c.get_i32(17))] = { let __ca_1 = ctx.ud300c.get_f32(3417 + (((j) - 1) + ((ctx.ud300c.get_i32(17)) - 1) * (21))); crate::alg4::alg4(ctx, hs, __ca_1) }/(ctx.ud300c.get_f32(8414)).powi(2);
                    xx[etch_f77_rt::f_idx(ctx.ud300c.get_i32(17))] = ctx.ud300c.get_f32(2157 + (((j) - 1) + ((ctx.ud300c.get_i32(17)) - 1) * (21)));
                    { let __v = ctx.ud300c.get_i32(17) + __do_step_46; ctx.ud300c.set_i32(17, __v); }
                }
                if j == ctx.ud300c.get_i32(2) {
                    __label = 130;
                    continue 'dispatch;
                }
                k = k+1;
                if j == ctx.ud300c.get_i32(26) {
                    j = ctx.ud300c.get_i32(2);
                }
                if j == 1 {
                    j = ctx.ud300c.get_i32(26);
                }
                __label = 110;
                continue 'dispatch;
            }
            130 => {
                if ctx.ud300c.get_i32(22) == 1 {
                    __label = 180;
                    continue 'dispatch;
                }
                __label = 134;
            }
            134 => {
                pstat[etch_f77_rt::f_idx(ctx.ud300c.get_i32(1)+1)] = ctx.ud300c.get_f32(8421);
                pstat[etch_f77_rt::f_idx(ctx.ud300c.get_i32(1)+2)] = ctx.ud300c.get_f32(8418);
                j = 1;
                let __do_end_61 = ctx.ud300c.get_i32(2);
                let __do_step_61 = 1;
                while (__do_step_61 > 0 && j <= __do_end_61) || (__do_step_61 < 0 && j >= __do_end_61) {
                    ctx.ud300c.set_i32(17, 1);
                    let __do_end_62 = ctx.ud300c.get_i32(1);
                    let __do_step_62 = 1;
                    while (__do_step_62 > 0 && ctx.ud300c.get_i32(17) <= __do_end_62) || (__do_step_62 < 0 && ctx.ud300c.get_i32(17) >= __do_end_62) {
                        xx[etch_f77_rt::f_idx(ctx.ud300c.get_i32(17))] = ctx.ud300c.get_f32(2157 + (((j) - 1) + ((ctx.ud300c.get_i32(17)) - 1) * (21)));
                        pstat[etch_f77_rt::f_idx(ctx.ud300c.get_i32(17))] = ctx.ud300c.get_f32(897 + (((j) - 1) + ((ctx.ud300c.get_i32(17)) - 1) * (21)));
                        { let __v = ctx.ud300c.get_i32(17) + __do_step_62; ctx.ud300c.set_i32(17, __v); }
                    }
                    j = j + __do_step_61;
                }
                pstat[etch_f77_rt::f_idx(ctx.ud300c.get_i32(2)+1)] = ctx.ud300c.get_f32(8421);
                pstat[etch_f77_rt::f_idx(ctx.ud300c.get_i32(2)+2)] = ctx.ud300c.get_f32(8418);
                xx[etch_f77_rt::f_idx(ctx.ud300c.get_i32(2)+1)] = xmin;
                xx[etch_f77_rt::f_idx(ctx.ud300c.get_i32(2)+2)] = ctx.ud300c.get_f32(8418);
                ctx.ud300c.set_i32(17, 1);
                let __do_end_70 = ctx.ud300c.get_i32(1);
                let __do_step_70 = 1;
                while (__do_step_70 > 0 && ctx.ud300c.get_i32(17) <= __do_end_70) || (__do_step_70 < 0 && ctx.ud300c.get_i32(17) >= __do_end_70) {
                    j = 1;
                    let __do_end_71 = ctx.ud300c.get_i32(2);
                    let __do_step_71 = 1;
                    while (__do_step_71 > 0 && j <= __do_end_71) || (__do_step_71 < 0 && j >= __do_end_71) {
                        pstat[etch_f77_rt::f_idx(j)] = ctx.ud300c.get_f32(897 + (((j) - 1) + ((ctx.ud300c.get_i32(17)) - 1) * (21)));
                        xx[etch_f77_rt::f_idx(j)] = ctx.ud300c.get_f32(2157 + (((j) - 1) + ((ctx.ud300c.get_i32(17)) - 1) * (21)));
                        j = j + __do_step_71;
                    }
                    { let __v = ctx.ud300c.get_i32(17) + __do_step_70; ctx.ud300c.set_i32(17, __v); }
                }
                __label = 180;
            }
            180 => {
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
    fn alg12_matches_gfortran_oracle_bit_exact() {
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
            alg12(&mut ctx);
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
            alg12(&mut ctx);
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
            alg12(&mut ctx);
            out.push_str(&format!("CASE {:2}\n", 3));
            for w in 1..=2048i32 {
                let v = ctx.ud300c.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  UD300C({:4})={:08X}\n", w, v as u32));
                }
            }
        }
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/alg12.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
