//! Port of `vendor/nastran95/mis/krshft.f` (`FUNCTION KRSHFT`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

#[allow(unused_mut, unused_variables, unused_assignments, unused_parens, clippy::all)]
fn krshft_impl(__entry: i32, ctx: &mut crate::commons::Context, iword: &[i32], n: i32) -> i32 {
    let mut krshft: i32 = 0i32;
    let mut __label: i32 = __entry;
    'dispatch: loop {
        match __label {
            0 => {
                if etch_f77_rt::f_mod_i32(ctx.machin.get_i32(4), 10) == 1 {
                    __label = 10;
                    continue 'dispatch;
                }
                krshft = etch_f77_rt::rshift(iword[etch_f77_rt::f_idx(1)], n*ctx.system.get_i32(39));
                return krshft;
            }
            10 => {
                krshft = etch_f77_rt::lshift(iword[etch_f77_rt::f_idx(1)], n*ctx.system.get_i32(39));
                return krshft;
            }
            3000000 => {
                // ======================
                if etch_f77_rt::f_mod_i32(ctx.machin.get_i32(4), 10) == 1 {
                    __label = 20;
                    continue 'dispatch;
                }
                krshft = etch_f77_rt::lshift(iword[etch_f77_rt::f_idx(1)], n*ctx.system.get_i32(39));
                return krshft;
            }
            20 => {
                krshft = etch_f77_rt::rshift(iword[etch_f77_rt::f_idx(1)], n*ctx.system.get_i32(39));
                return krshft;
            }
            _ => break,
        }
    }
    krshft
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_parens, clippy::all)]
/// Port of Fortran `FUNCTION KRSHFT`.
pub fn krshft(ctx: &mut crate::commons::Context, iword: &[i32], n: i32) -> i32 {
    krshft_impl(0, ctx, iword, n)
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_parens, clippy::all)]
/// Port of Fortran `ENTRY KLSHFT` (inside `KRSHFT`).
pub fn klshft(ctx: &mut crate::commons::Context, iword: &[i32], n: i32) -> i32 {
    krshft_impl(3000000, ctx, iword, n)
}

#[cfg(test)]
#[allow(unused_mut)]
mod rusty_parity_tests {
    use super::*;

    #[test]
    fn krshft_matches_gfortran_oracle_bit_exact() {
        let mut out = String::new();
        // ---- CASE 1 ----
        {
            let mut ctx = crate::commons::Context::new();
            ctx.machin = etch_f77_rt::WordBuf::new(2048);
            ctx.machin.set_i32(1, 2);
            ctx.machin.set_i32(2, 3);
            ctx.machin.set_i32(3, 4);
            ctx.machin.set_i32(4, 1);
            ctx.machin.set_i32(5, 2);
            ctx.machin.set_i32(6, 3);
            ctx.machin.set_i32(7, 4);
            ctx.machin.set_i32(8, 1);
            ctx.machin.set_i32(9, 2);
            ctx.machin.set_i32(10, 3);
            ctx.machin.set_i32(11, 4);
            ctx.machin.set_i32(12, 1);
            ctx.machin.set_i32(13, 2);
            ctx.machin.set_i32(14, 3);
            ctx.machin.set_i32(15, 4);
            ctx.machin.set_i32(16, 1);
            ctx.system = etch_f77_rt::WordBuf::new(2048);
            ctx.system.set_i32(2, 6);
            ctx.system.set_i32(46, 30030011);
            ctx.system.set_i32(47, 40060022);
            ctx.system.set_i32(48, 50090030);
            ctx.system.set_i32(49, 20120041);
            ctx.system.set_i32(50, 30150002);
            ctx.system.set_i32(51, 40180010);
            ctx.system.set_i32(52, 50210021);
            ctx.system.set_i32(53, 20240032);
            ctx.system.set_i32(54, 30270040);
            let mut a_iword: Vec<i32> = vec![0i32; 2048];
            a_iword[0] = 1i32;
            a_iword[1] = 2i32;
            a_iword[2] = 3i32;
            a_iword[3] = 4i32;
            a_iword[4] = 1i32;
            a_iword[5] = 2i32;
            a_iword[6] = 3i32;
            a_iword[7] = 4i32;
            a_iword[8] = 1i32;
            a_iword[9] = 2i32;
            a_iword[10] = 3i32;
            a_iword[11] = 4i32;
            a_iword[12] = 1i32;
            a_iword[13] = 2i32;
            a_iword[14] = 3i32;
            a_iword[15] = 4i32;
            a_iword[16] = 1i32;
            a_iword[17] = 2i32;
            a_iword[18] = 3i32;
            a_iword[19] = 4i32;
            a_iword[20] = 1i32;
            a_iword[21] = 2i32;
            a_iword[22] = 3i32;
            a_iword[23] = 4i32;
            a_iword[24] = 1i32;
            a_iword[25] = 2i32;
            a_iword[26] = 3i32;
            a_iword[27] = 4i32;
            a_iword[28] = 1i32;
            a_iword[29] = 2i32;
            a_iword[30] = 3i32;
            a_iword[31] = 4i32;
            let mut a_n: i32 = 4i32;
            let res_val = krshft(&mut ctx, &a_iword, a_n);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 1));
            out.push_str(&format!("     RET({:4})={:08X}\n", 1, res_val as u32));
            for w in 1..=2048i32 {
                let v = ctx.machin.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  MACHIN({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.system.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  SYSTEM({:4})={:08X}\n", w, v as u32));
                }
            }
        }
        // ---- CASE 2 ----
        {
            let mut ctx = crate::commons::Context::new();
            ctx.machin = etch_f77_rt::WordBuf::new(2048);
            ctx.machin.set_i32(1, 1);
            ctx.machin.set_i32(2, 2);
            ctx.machin.set_i32(3, 3);
            ctx.machin.set_i32(4, 4);
            ctx.machin.set_i32(5, 1);
            ctx.machin.set_i32(6, 2);
            ctx.machin.set_i32(7, 3);
            ctx.machin.set_i32(8, 4);
            ctx.machin.set_i32(9, 1);
            ctx.machin.set_i32(10, 2);
            ctx.machin.set_i32(11, 3);
            ctx.machin.set_i32(12, 4);
            ctx.machin.set_i32(13, 1);
            ctx.machin.set_i32(14, 2);
            ctx.machin.set_i32(15, 3);
            ctx.machin.set_i32(16, 4);
            ctx.system = etch_f77_rt::WordBuf::new(2048);
            ctx.system.set_i32(2, 6);
            ctx.system.set_i32(46, 40030021);
            ctx.system.set_i32(47, 50060032);
            ctx.system.set_i32(48, 20090040);
            ctx.system.set_i32(49, 30120001);
            ctx.system.set_i32(50, 40150012);
            ctx.system.set_i32(51, 50180020);
            ctx.system.set_i32(52, 20210031);
            ctx.system.set_i32(53, 30240042);
            ctx.system.set_i32(54, 40270000);
            let mut a_iword: Vec<i32> = vec![0i32; 2048];
            a_iword[0] = 4i32;
            a_iword[1] = 1i32;
            a_iword[2] = 2i32;
            a_iword[3] = 3i32;
            a_iword[4] = 4i32;
            a_iword[5] = 1i32;
            a_iword[6] = 2i32;
            a_iword[7] = 3i32;
            a_iword[8] = 4i32;
            a_iword[9] = 1i32;
            a_iword[10] = 2i32;
            a_iword[11] = 3i32;
            a_iword[12] = 4i32;
            a_iword[13] = 1i32;
            a_iword[14] = 2i32;
            a_iword[15] = 3i32;
            a_iword[16] = 4i32;
            a_iword[17] = 1i32;
            a_iword[18] = 2i32;
            a_iword[19] = 3i32;
            a_iword[20] = 4i32;
            a_iword[21] = 1i32;
            a_iword[22] = 2i32;
            a_iword[23] = 3i32;
            a_iword[24] = 4i32;
            a_iword[25] = 1i32;
            a_iword[26] = 2i32;
            a_iword[27] = 3i32;
            a_iword[28] = 4i32;
            a_iword[29] = 1i32;
            a_iword[30] = 2i32;
            a_iword[31] = 3i32;
            let mut a_n: i32 = 3i32;
            let res_val = krshft(&mut ctx, &a_iword, a_n);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 2));
            out.push_str(&format!("     RET({:4})={:08X}\n", 1, res_val as u32));
            for w in 1..=2048i32 {
                let v = ctx.machin.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  MACHIN({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.system.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  SYSTEM({:4})={:08X}\n", w, v as u32));
                }
            }
        }
        // ---- CASE 3 ----
        {
            let mut ctx = crate::commons::Context::new();
            ctx.machin = etch_f77_rt::WordBuf::new(2048);
            ctx.machin.set_i32(1, 4);
            ctx.machin.set_i32(2, 1);
            ctx.machin.set_i32(3, 2);
            ctx.machin.set_i32(4, 3);
            ctx.machin.set_i32(5, 4);
            ctx.machin.set_i32(6, 1);
            ctx.machin.set_i32(7, 2);
            ctx.machin.set_i32(8, 3);
            ctx.machin.set_i32(9, 4);
            ctx.machin.set_i32(10, 1);
            ctx.machin.set_i32(11, 2);
            ctx.machin.set_i32(12, 3);
            ctx.machin.set_i32(13, 4);
            ctx.machin.set_i32(14, 1);
            ctx.machin.set_i32(15, 2);
            ctx.machin.set_i32(16, 3);
            ctx.system = etch_f77_rt::WordBuf::new(2048);
            ctx.system.set_i32(2, 6);
            ctx.system.set_i32(46, 50030031);
            ctx.system.set_i32(47, 20060042);
            ctx.system.set_i32(48, 30090000);
            ctx.system.set_i32(49, 40120011);
            ctx.system.set_i32(50, 50150022);
            ctx.system.set_i32(51, 20180030);
            ctx.system.set_i32(52, 30210041);
            ctx.system.set_i32(53, 40240002);
            ctx.system.set_i32(54, 50270010);
            let mut a_iword: Vec<i32> = vec![0i32; 2048];
            a_iword[0] = 3i32;
            a_iword[1] = 4i32;
            a_iword[2] = 1i32;
            a_iword[3] = 2i32;
            a_iword[4] = 3i32;
            a_iword[5] = 4i32;
            a_iword[6] = 1i32;
            a_iword[7] = 2i32;
            a_iword[8] = 3i32;
            a_iword[9] = 4i32;
            a_iword[10] = 1i32;
            a_iword[11] = 2i32;
            a_iword[12] = 3i32;
            a_iword[13] = 4i32;
            a_iword[14] = 1i32;
            a_iword[15] = 2i32;
            a_iword[16] = 3i32;
            a_iword[17] = 4i32;
            a_iword[18] = 1i32;
            a_iword[19] = 2i32;
            a_iword[20] = 3i32;
            a_iword[21] = 4i32;
            a_iword[22] = 1i32;
            a_iword[23] = 2i32;
            a_iword[24] = 3i32;
            a_iword[25] = 4i32;
            a_iword[26] = 1i32;
            a_iword[27] = 2i32;
            a_iword[28] = 3i32;
            a_iword[29] = 4i32;
            a_iword[30] = 1i32;
            a_iword[31] = 2i32;
            let mut a_n: i32 = 6i32;
            let res_val = krshft(&mut ctx, &a_iword, a_n);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 3));
            out.push_str(&format!("     RET({:4})={:08X}\n", 1, res_val as u32));
            for w in 1..=2048i32 {
                let v = ctx.machin.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  MACHIN({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.system.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  SYSTEM({:4})={:08X}\n", w, v as u32));
                }
            }
        }
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/krshft.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
