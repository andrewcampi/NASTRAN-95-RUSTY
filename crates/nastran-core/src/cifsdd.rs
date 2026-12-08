//! Port of `vendor/nastran95/mis/cifsdd.f` (`SUBROUTINE CIFSDD`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

/// `DATA ICC / 1HC /` (`0x20202043`).
pub const ICC: i32 = etch_f77_rt::a4(b"C   ");
/// `DATA IPP / 1HP /` (`0x20202050`).
pub const IPP: i32 = etch_f77_rt::a4(b"P   ");

#[allow(unused_mut, unused_variables, unused_assignments, unused_parens, clippy::all)]
/// Port of Fortran `SUBROUTINE CIFSDD`.
pub fn cifsdd(ctx: &mut crate::commons::Context) {
    let mut i: i32 = 0i32;
    ctx.cifs1p.set_i32(1, 1);
    ctx.cifs1p.set_i32(2, 0);
    ctx.cifs1p.set_i32(3, 0);
    ctx.cifs1p.set_i32(4, 0);
    ctx.cifs1p.set_i32(5, 0);
    ctx.cifs1p.set_i32(6, 0);
    ctx.cifs1p.set_i32(7, 0);
    ctx.cifs1p.set_bool(8, false);
    ctx.cifs1p.set_i32(9, 0);
    ctx.cifs2p.set_bool(1, true);
    ctx.cifs2p.set_bool(2, true);
    ctx.cifs2p.set_i32(3, 0);
    ctx.cifs2p.set_bool(4, false);
    ctx.cifs2p.set_i32(5, 0);
    ctx.cifs2p.set_bool(6, false);
    ctx.cifs2p.set_bool(7, true);
    ctx.cifs3p.set_bool(1, false);
    ctx.cifs3p.set_i32(2, 0);
    ctx.cifs3p.set_i32(3, 0);
    ctx.cifs3p.set_i32(4, 0);
    ctx.cifs3p.set_i32(5, 1);
    ctx.cifs3p.set_i32(6, 1);
    ctx.cifs3p.set_bool(7, true);
    ctx.cifs3p.set_i32(8, 0);
    ctx.cifs3p.set_i32(9, 0);
    ctx.cifs3p.set_i32(10, 0);
    ctx.cifs3p.set_i32(11, 0);
    ctx.cifs3p.set_i32(12, 0);
    ctx.cifs3p.set_bool(13, true);
    ctx.cifs3p.set_i32(14, 0);
    ctx.cifs3p.set_i32(15, 0);
    ctx.cifs3p.set_i32(16, 0);
    ctx.cifs3p.set_i32(17, 0);
    ctx.cifs3p.set_i32(18, 0);
    ctx.cifs3p.set_i32(19, 0);
    i = 3;
    let __do_end_63 = 20;
    let __do_step_63 = 1;
    while (__do_step_63 > 0 && i <= __do_end_63) || (__do_step_63 < 0 && i >= __do_end_63) {
        ctx.cifs4p.set_i32(1 + (((i) - 1)), 0);
        i = i + __do_step_63;
    }
    ctx.cifs4p.set_i32(1 + (((1) - 1)), 20);
    ctx.cifs4p.set_i32(1 + (((2) - 1)), 2);
    ctx.cifs4p.set_i32(21, 0);
    ctx.cifs4p.set_bool(22, false);
    ctx.cifs4p.set_bool(23, true);
    ctx.cifs5p.set_i32(1, 0);
    ctx.cifs5p.set_i32(2, ICC);
    ctx.cifs5p.set_i32(3, IPP);
    ctx.cifs5p.set_i32(4, 0);
    ctx.cifs5p.set_i32(5, 0);
    ctx.cifs5p.set_i32(6, 0);
    return;
}

#[cfg(test)]
#[allow(unused_mut)]
mod rusty_parity_tests {
    use super::*;

    #[test]
    fn cifsdd_matches_gfortran_oracle_bit_exact() {
        let mut out = String::new();
        // ---- CASE 1 ----
        {
            let mut ctx = crate::commons::Context::new();
            ctx.cifs1p = etch_f77_rt::WordBuf::new_filled(2048, 0);
            ctx.cifs1p.set_i32(1, 2);
            ctx.cifs1p.set_i32(2, 3);
            ctx.cifs1p.set_i32(3, 4);
            ctx.cifs1p.set_i32(4, 1);
            ctx.cifs1p.set_i32(5, 2);
            ctx.cifs1p.set_i32(6, 3);
            ctx.cifs1p.set_i32(7, 4);
            ctx.cifs1p.set_i32(8, 1);
            ctx.cifs1p.set_i32(9, 2);
            ctx.cifs1p.set_i32(10, 3);
            ctx.cifs1p.set_i32(11, 4);
            ctx.cifs1p.set_i32(12, 1);
            ctx.cifs1p.set_i32(13, 2);
            ctx.cifs1p.set_i32(14, 3);
            ctx.cifs1p.set_i32(15, 4);
            ctx.cifs1p.set_i32(16, 1);
            ctx.cifs2p = etch_f77_rt::WordBuf::new_filled(2048, 0);
            ctx.cifs2p.set_i32(1, 2);
            ctx.cifs2p.set_i32(2, 3);
            ctx.cifs2p.set_i32(3, 4);
            ctx.cifs2p.set_i32(4, 1);
            ctx.cifs2p.set_i32(5, 2);
            ctx.cifs2p.set_i32(6, 3);
            ctx.cifs2p.set_i32(7, 4);
            ctx.cifs2p.set_i32(8, 1);
            ctx.cifs2p.set_i32(9, 2);
            ctx.cifs2p.set_i32(10, 3);
            ctx.cifs2p.set_i32(11, 4);
            ctx.cifs2p.set_i32(12, 1);
            ctx.cifs2p.set_i32(13, 2);
            ctx.cifs2p.set_i32(14, 3);
            ctx.cifs2p.set_i32(15, 4);
            ctx.cifs2p.set_i32(16, 1);
            ctx.cifs3p = etch_f77_rt::WordBuf::new_filled(2048, 0);
            ctx.cifs3p.set_i32(1, 2);
            ctx.cifs3p.set_i32(2, 3);
            ctx.cifs3p.set_i32(3, 4);
            ctx.cifs3p.set_i32(4, 1);
            ctx.cifs3p.set_i32(5, 2);
            ctx.cifs3p.set_i32(6, 3);
            ctx.cifs3p.set_i32(7, 4);
            ctx.cifs3p.set_i32(8, 1);
            ctx.cifs3p.set_i32(9, 2);
            ctx.cifs3p.set_i32(10, 3);
            ctx.cifs3p.set_i32(11, 4);
            ctx.cifs3p.set_i32(12, 1);
            ctx.cifs3p.set_i32(13, 2);
            ctx.cifs3p.set_i32(14, 3);
            ctx.cifs3p.set_i32(15, 4);
            ctx.cifs3p.set_i32(16, 1);
            ctx.cifs4p = etch_f77_rt::WordBuf::new_filled(2048, 0);
            ctx.cifs4p.set_i32(1, 2);
            ctx.cifs4p.set_i32(2, 3);
            ctx.cifs4p.set_i32(3, 4);
            ctx.cifs4p.set_i32(4, 1);
            ctx.cifs4p.set_i32(5, 2);
            ctx.cifs4p.set_i32(6, 3);
            ctx.cifs4p.set_i32(7, 4);
            ctx.cifs4p.set_i32(8, 1);
            ctx.cifs4p.set_i32(9, 2);
            ctx.cifs4p.set_i32(10, 3);
            ctx.cifs4p.set_i32(11, 4);
            ctx.cifs4p.set_i32(12, 1);
            ctx.cifs4p.set_i32(13, 2);
            ctx.cifs4p.set_i32(14, 3);
            ctx.cifs4p.set_i32(15, 4);
            ctx.cifs4p.set_i32(16, 1);
            ctx.cifs5p = etch_f77_rt::WordBuf::new_filled(2048, 0);
            ctx.cifs5p.set_i32(1, 2);
            ctx.cifs5p.set_i32(2, 3);
            ctx.cifs5p.set_i32(3, 4);
            ctx.cifs5p.set_i32(4, 1);
            ctx.cifs5p.set_i32(5, 2);
            ctx.cifs5p.set_i32(6, 3);
            ctx.cifs5p.set_i32(7, 4);
            ctx.cifs5p.set_i32(8, 1);
            ctx.cifs5p.set_i32(9, 2);
            ctx.cifs5p.set_i32(10, 3);
            ctx.cifs5p.set_i32(11, 4);
            ctx.cifs5p.set_i32(12, 1);
            ctx.cifs5p.set_i32(13, 2);
            ctx.cifs5p.set_i32(14, 3);
            ctx.cifs5p.set_i32(15, 4);
            ctx.cifs5p.set_i32(16, 1);
            cifsdd(&mut ctx);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 1));
            for w in 1..=2048i32 {
                let v = ctx.cifs1p.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  CIFS1P({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.cifs2p.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  CIFS2P({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.cifs3p.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  CIFS3P({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.cifs4p.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  CIFS4P({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.cifs5p.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  CIFS5P({:4})={:08X}\n", w, v as u32));
                }
            }
        }
        // ---- CASE 2 ----
        {
            let mut ctx = crate::commons::Context::new();
            ctx.cifs1p = etch_f77_rt::WordBuf::new_filled(2048, 0);
            ctx.cifs1p.set_i32(1, 1);
            ctx.cifs1p.set_i32(2, 2);
            ctx.cifs1p.set_i32(3, 3);
            ctx.cifs1p.set_i32(4, 4);
            ctx.cifs1p.set_i32(5, 1);
            ctx.cifs1p.set_i32(6, 2);
            ctx.cifs1p.set_i32(7, 3);
            ctx.cifs1p.set_i32(8, 4);
            ctx.cifs1p.set_i32(9, 1);
            ctx.cifs1p.set_i32(10, 2);
            ctx.cifs1p.set_i32(11, 3);
            ctx.cifs1p.set_i32(12, 4);
            ctx.cifs1p.set_i32(13, 1);
            ctx.cifs1p.set_i32(14, 2);
            ctx.cifs1p.set_i32(15, 3);
            ctx.cifs1p.set_i32(16, 4);
            ctx.cifs2p = etch_f77_rt::WordBuf::new_filled(2048, 0);
            ctx.cifs2p.set_i32(1, 1);
            ctx.cifs2p.set_i32(2, 2);
            ctx.cifs2p.set_i32(3, 3);
            ctx.cifs2p.set_i32(4, 4);
            ctx.cifs2p.set_i32(5, 1);
            ctx.cifs2p.set_i32(6, 2);
            ctx.cifs2p.set_i32(7, 3);
            ctx.cifs2p.set_i32(8, 4);
            ctx.cifs2p.set_i32(9, 1);
            ctx.cifs2p.set_i32(10, 2);
            ctx.cifs2p.set_i32(11, 3);
            ctx.cifs2p.set_i32(12, 4);
            ctx.cifs2p.set_i32(13, 1);
            ctx.cifs2p.set_i32(14, 2);
            ctx.cifs2p.set_i32(15, 3);
            ctx.cifs2p.set_i32(16, 4);
            ctx.cifs3p = etch_f77_rt::WordBuf::new_filled(2048, 0);
            ctx.cifs3p.set_i32(1, 1);
            ctx.cifs3p.set_i32(2, 2);
            ctx.cifs3p.set_i32(3, 3);
            ctx.cifs3p.set_i32(4, 4);
            ctx.cifs3p.set_i32(5, 1);
            ctx.cifs3p.set_i32(6, 2);
            ctx.cifs3p.set_i32(7, 3);
            ctx.cifs3p.set_i32(8, 4);
            ctx.cifs3p.set_i32(9, 1);
            ctx.cifs3p.set_i32(10, 2);
            ctx.cifs3p.set_i32(11, 3);
            ctx.cifs3p.set_i32(12, 4);
            ctx.cifs3p.set_i32(13, 1);
            ctx.cifs3p.set_i32(14, 2);
            ctx.cifs3p.set_i32(15, 3);
            ctx.cifs3p.set_i32(16, 4);
            ctx.cifs4p = etch_f77_rt::WordBuf::new_filled(2048, 0);
            ctx.cifs4p.set_i32(1, 1);
            ctx.cifs4p.set_i32(2, 2);
            ctx.cifs4p.set_i32(3, 3);
            ctx.cifs4p.set_i32(4, 4);
            ctx.cifs4p.set_i32(5, 1);
            ctx.cifs4p.set_i32(6, 2);
            ctx.cifs4p.set_i32(7, 3);
            ctx.cifs4p.set_i32(8, 4);
            ctx.cifs4p.set_i32(9, 1);
            ctx.cifs4p.set_i32(10, 2);
            ctx.cifs4p.set_i32(11, 3);
            ctx.cifs4p.set_i32(12, 4);
            ctx.cifs4p.set_i32(13, 1);
            ctx.cifs4p.set_i32(14, 2);
            ctx.cifs4p.set_i32(15, 3);
            ctx.cifs4p.set_i32(16, 4);
            ctx.cifs5p = etch_f77_rt::WordBuf::new_filled(2048, 0);
            ctx.cifs5p.set_i32(1, 1);
            ctx.cifs5p.set_i32(2, 2);
            ctx.cifs5p.set_i32(3, 3);
            ctx.cifs5p.set_i32(4, 4);
            ctx.cifs5p.set_i32(5, 1);
            ctx.cifs5p.set_i32(6, 2);
            ctx.cifs5p.set_i32(7, 3);
            ctx.cifs5p.set_i32(8, 4);
            ctx.cifs5p.set_i32(9, 1);
            ctx.cifs5p.set_i32(10, 2);
            ctx.cifs5p.set_i32(11, 3);
            ctx.cifs5p.set_i32(12, 4);
            ctx.cifs5p.set_i32(13, 1);
            ctx.cifs5p.set_i32(14, 2);
            ctx.cifs5p.set_i32(15, 3);
            ctx.cifs5p.set_i32(16, 4);
            cifsdd(&mut ctx);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 2));
            for w in 1..=2048i32 {
                let v = ctx.cifs1p.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  CIFS1P({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.cifs2p.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  CIFS2P({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.cifs3p.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  CIFS3P({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.cifs4p.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  CIFS4P({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.cifs5p.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  CIFS5P({:4})={:08X}\n", w, v as u32));
                }
            }
        }
        // ---- CASE 3 ----
        {
            let mut ctx = crate::commons::Context::new();
            ctx.cifs1p = etch_f77_rt::WordBuf::new_filled(2048, 0);
            ctx.cifs1p.set_i32(1, 4);
            ctx.cifs1p.set_i32(2, 1);
            ctx.cifs1p.set_i32(3, 2);
            ctx.cifs1p.set_i32(4, 3);
            ctx.cifs1p.set_i32(5, 4);
            ctx.cifs1p.set_i32(6, 1);
            ctx.cifs1p.set_i32(7, 2);
            ctx.cifs1p.set_i32(8, 3);
            ctx.cifs1p.set_i32(9, 4);
            ctx.cifs1p.set_i32(10, 1);
            ctx.cifs1p.set_i32(11, 2);
            ctx.cifs1p.set_i32(12, 3);
            ctx.cifs1p.set_i32(13, 4);
            ctx.cifs1p.set_i32(14, 1);
            ctx.cifs1p.set_i32(15, 2);
            ctx.cifs1p.set_i32(16, 3);
            ctx.cifs2p = etch_f77_rt::WordBuf::new_filled(2048, 0);
            ctx.cifs2p.set_i32(1, 4);
            ctx.cifs2p.set_i32(2, 1);
            ctx.cifs2p.set_i32(3, 2);
            ctx.cifs2p.set_i32(4, 3);
            ctx.cifs2p.set_i32(5, 4);
            ctx.cifs2p.set_i32(6, 1);
            ctx.cifs2p.set_i32(7, 2);
            ctx.cifs2p.set_i32(8, 3);
            ctx.cifs2p.set_i32(9, 4);
            ctx.cifs2p.set_i32(10, 1);
            ctx.cifs2p.set_i32(11, 2);
            ctx.cifs2p.set_i32(12, 3);
            ctx.cifs2p.set_i32(13, 4);
            ctx.cifs2p.set_i32(14, 1);
            ctx.cifs2p.set_i32(15, 2);
            ctx.cifs2p.set_i32(16, 3);
            ctx.cifs3p = etch_f77_rt::WordBuf::new_filled(2048, 0);
            ctx.cifs3p.set_i32(1, 4);
            ctx.cifs3p.set_i32(2, 1);
            ctx.cifs3p.set_i32(3, 2);
            ctx.cifs3p.set_i32(4, 3);
            ctx.cifs3p.set_i32(5, 4);
            ctx.cifs3p.set_i32(6, 1);
            ctx.cifs3p.set_i32(7, 2);
            ctx.cifs3p.set_i32(8, 3);
            ctx.cifs3p.set_i32(9, 4);
            ctx.cifs3p.set_i32(10, 1);
            ctx.cifs3p.set_i32(11, 2);
            ctx.cifs3p.set_i32(12, 3);
            ctx.cifs3p.set_i32(13, 4);
            ctx.cifs3p.set_i32(14, 1);
            ctx.cifs3p.set_i32(15, 2);
            ctx.cifs3p.set_i32(16, 3);
            ctx.cifs4p = etch_f77_rt::WordBuf::new_filled(2048, 0);
            ctx.cifs4p.set_i32(1, 4);
            ctx.cifs4p.set_i32(2, 1);
            ctx.cifs4p.set_i32(3, 2);
            ctx.cifs4p.set_i32(4, 3);
            ctx.cifs4p.set_i32(5, 4);
            ctx.cifs4p.set_i32(6, 1);
            ctx.cifs4p.set_i32(7, 2);
            ctx.cifs4p.set_i32(8, 3);
            ctx.cifs4p.set_i32(9, 4);
            ctx.cifs4p.set_i32(10, 1);
            ctx.cifs4p.set_i32(11, 2);
            ctx.cifs4p.set_i32(12, 3);
            ctx.cifs4p.set_i32(13, 4);
            ctx.cifs4p.set_i32(14, 1);
            ctx.cifs4p.set_i32(15, 2);
            ctx.cifs4p.set_i32(16, 3);
            ctx.cifs5p = etch_f77_rt::WordBuf::new_filled(2048, 0);
            ctx.cifs5p.set_i32(1, 4);
            ctx.cifs5p.set_i32(2, 1);
            ctx.cifs5p.set_i32(3, 2);
            ctx.cifs5p.set_i32(4, 3);
            ctx.cifs5p.set_i32(5, 4);
            ctx.cifs5p.set_i32(6, 1);
            ctx.cifs5p.set_i32(7, 2);
            ctx.cifs5p.set_i32(8, 3);
            ctx.cifs5p.set_i32(9, 4);
            ctx.cifs5p.set_i32(10, 1);
            ctx.cifs5p.set_i32(11, 2);
            ctx.cifs5p.set_i32(12, 3);
            ctx.cifs5p.set_i32(13, 4);
            ctx.cifs5p.set_i32(14, 1);
            ctx.cifs5p.set_i32(15, 2);
            ctx.cifs5p.set_i32(16, 3);
            cifsdd(&mut ctx);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 3));
            for w in 1..=2048i32 {
                let v = ctx.cifs1p.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  CIFS1P({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.cifs2p.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  CIFS2P({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.cifs3p.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  CIFS3P({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.cifs4p.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  CIFS4P({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.cifs5p.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  CIFS5P({:4})={:08X}\n", w, v as u32));
                }
            }
        }
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/cifsdd.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
