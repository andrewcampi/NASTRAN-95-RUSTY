//! Port of `vendor/nastran95/mds/dssdcb.f` (`SUBROUTINE DSSDCB`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

/// `PARAMETER (MAXFCB = 89)`.
pub const MAXFCB: i32 = 89i32;
/// `PARAMETER (MAXPRI = 80)`.
pub const MAXPRI: i32 = 80i32;

#[allow(unused_mut, unused_variables, unused_assignments, unused_parens, clippy::all)]
/// Port of Fortran `SUBROUTINE DSSDCB`.
pub fn dssdcb(ctx: &mut crate::commons::Context) {
    let mut iclr: i32 = 0i32;
    iclr = ctx.dbm.get_i32(5) - ctx.dbm.get_i32(4) + 1;
    { let __idx = 1 + (((3) - 1) + ((ctx.dbm.get_i32(10)) - 1) * (17)); let __val = iclr; ctx.fcb.set_i32(__idx, __val); }
    { let __idx = 1 + (((4) - 1) + ((ctx.dbm.get_i32(10)) - 1) * (17)); let __val = ctx.dbm.get_i32(7); ctx.fcb.set_i32(__idx, __val); }
    { let __idx = 1 + (((ctx.dbm.get_i32(4)+1) - 1)); let __val = ctx.dbm.get_i32(6) - ctx.dbm.get_i32(4) + 1; ctx.zzzzzz.set_i32(__idx, __val); }
    { let __idx = 1 + (((ctx.dbm.get_i32(4)+2) - 1)); let __val = iclr; ctx.zzzzzz.set_i32(__idx, __val); }
    { let __val = ctx.dbm.get_i32(11); ctx.dsio.set_i32(41, __val); }
    return;
}

#[cfg(test)]
#[allow(unused_mut)]
mod rusty_parity_tests {
    use super::*;

    #[test]
    fn dssdcb_matches_gfortran_oracle_bit_exact() {
        let mut out = String::new();
        // ---- CASE 1 ----
        {
            let mut ctx = crate::commons::Context::new();
            ctx.dbm = etch_f77_rt::WordBuf::new(2048);
            ctx.dbm.set_i32(1, 2);
            ctx.dbm.set_i32(2, 3);
            ctx.dbm.set_i32(3, 4);
            ctx.dbm.set_i32(4, 1);
            ctx.dbm.set_i32(5, 2);
            ctx.dbm.set_i32(6, 3);
            ctx.dbm.set_i32(7, 4);
            ctx.dbm.set_i32(8, 1);
            ctx.dbm.set_i32(9, 2);
            ctx.dbm.set_i32(10, 3);
            ctx.dbm.set_i32(11, 4);
            ctx.dbm.set_i32(12, 1);
            ctx.dbm.set_i32(13, 2);
            ctx.dbm.set_i32(14, 3);
            ctx.dbm.set_i32(15, 4);
            ctx.dbm.set_i32(16, 1);
            ctx.dsdevc = etch_f77_rt::WordBuf::new(2048);
            ctx.dsdevc.set_i32(1, 2);
            ctx.dsdevc.set_i32(2, 3);
            ctx.dsdevc.set_i32(3, 4);
            ctx.dsdevc.set_i32(4, 1);
            ctx.dsdevc.set_i32(5, 2);
            ctx.dsdevc.set_i32(6, 3);
            ctx.dsdevc.set_i32(7, 4);
            ctx.dsdevc.set_i32(8, 1);
            ctx.dsdevc.set_i32(9, 2);
            ctx.dsdevc.set_i32(10, 3);
            ctx.dsdevc.set_i32(11, 4);
            ctx.dsdevc.set_i32(12, 1);
            ctx.dsdevc.set_i32(13, 2);
            ctx.dsdevc.set_i32(14, 3);
            ctx.dsdevc.set_i32(15, 4);
            ctx.dsdevc.set_i32(16, 1);
            ctx.dsio = etch_f77_rt::WordBuf::new(2048);
            ctx.dsio.set_i32(1, 2);
            ctx.dsio.set_i32(2, 3);
            ctx.dsio.set_i32(3, 4);
            ctx.dsio.set_i32(4, 1);
            ctx.dsio.set_i32(5, 2);
            ctx.dsio.set_i32(6, 3);
            ctx.dsio.set_i32(7, 4);
            ctx.dsio.set_i32(8, 1);
            ctx.dsio.set_i32(9, 2);
            ctx.dsio.set_i32(10, 3);
            ctx.dsio.set_i32(11, 4);
            ctx.dsio.set_i32(12, 1);
            ctx.dsio.set_i32(13, 2);
            ctx.dsio.set_i32(14, 3);
            ctx.dsio.set_i32(15, 4);
            ctx.dsio.set_i32(16, 1);
            ctx.dsname = etch_f77_rt::WordBuf::new(2048);
            ctx.dsname.set_i32(1, 2);
            ctx.dsname.set_i32(2, 3);
            ctx.dsname.set_i32(3, 4);
            ctx.dsname.set_i32(4, 1);
            ctx.dsname.set_i32(5, 2);
            ctx.dsname.set_i32(6, 3);
            ctx.dsname.set_i32(7, 4);
            ctx.dsname.set_i32(8, 1);
            ctx.dsname.set_i32(9, 2);
            ctx.dsname.set_i32(10, 3);
            ctx.dsname.set_i32(11, 4);
            ctx.dsname.set_i32(12, 1);
            ctx.dsname.set_i32(13, 2);
            ctx.dsname.set_i32(14, 3);
            ctx.dsname.set_i32(15, 4);
            ctx.dsname.set_i32(16, 1);
            ctx.fcb = etch_f77_rt::WordBuf::new(2048);
            ctx.fcb.set_i32(1, 2);
            ctx.fcb.set_i32(2, 3);
            ctx.fcb.set_i32(3, 4);
            ctx.fcb.set_i32(4, 1);
            ctx.fcb.set_i32(5, 2);
            ctx.fcb.set_i32(6, 3);
            ctx.fcb.set_i32(7, 4);
            ctx.fcb.set_i32(8, 1);
            ctx.fcb.set_i32(9, 2);
            ctx.fcb.set_i32(10, 3);
            ctx.fcb.set_i32(11, 4);
            ctx.fcb.set_i32(12, 1);
            ctx.fcb.set_i32(13, 2);
            ctx.fcb.set_i32(14, 3);
            ctx.fcb.set_i32(15, 4);
            ctx.fcb.set_i32(16, 1);
            ctx.zzzzzz = etch_f77_rt::WordBuf::new(2048);
            ctx.zzzzzz.set_i32(1, 2);
            ctx.zzzzzz.set_i32(2, 3);
            ctx.zzzzzz.set_i32(3, 4);
            ctx.zzzzzz.set_i32(4, 1);
            ctx.zzzzzz.set_i32(5, 2);
            ctx.zzzzzz.set_i32(6, 3);
            ctx.zzzzzz.set_i32(7, 4);
            ctx.zzzzzz.set_i32(8, 1);
            ctx.zzzzzz.set_i32(9, 2);
            ctx.zzzzzz.set_i32(10, 3);
            ctx.zzzzzz.set_i32(11, 4);
            ctx.zzzzzz.set_i32(12, 1);
            ctx.zzzzzz.set_i32(13, 2);
            ctx.zzzzzz.set_i32(14, 3);
            ctx.zzzzzz.set_i32(15, 4);
            ctx.zzzzzz.set_i32(16, 1);
            dssdcb(&mut ctx);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 1));
            for w in 1..=2048i32 {
                let v = ctx.dbm.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("     DBM({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.dsdevc.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  DSDEVC({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.dsio.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("    DSIO({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.dsname.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  DSNAME({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.fcb.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("     FCB({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.zzzzzz.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  ZZZZZZ({:4})={:08X}\n", w, v as u32));
                }
            }
        }
        // ---- CASE 2 ----
        {
            let mut ctx = crate::commons::Context::new();
            ctx.dbm = etch_f77_rt::WordBuf::new(2048);
            ctx.dbm.set_i32(1, 1);
            ctx.dbm.set_i32(2, 2);
            ctx.dbm.set_i32(3, 3);
            ctx.dbm.set_i32(4, 4);
            ctx.dbm.set_i32(5, 1);
            ctx.dbm.set_i32(6, 2);
            ctx.dbm.set_i32(7, 3);
            ctx.dbm.set_i32(8, 4);
            ctx.dbm.set_i32(9, 1);
            ctx.dbm.set_i32(10, 2);
            ctx.dbm.set_i32(11, 3);
            ctx.dbm.set_i32(12, 4);
            ctx.dbm.set_i32(13, 1);
            ctx.dbm.set_i32(14, 2);
            ctx.dbm.set_i32(15, 3);
            ctx.dbm.set_i32(16, 4);
            ctx.dsdevc = etch_f77_rt::WordBuf::new(2048);
            ctx.dsdevc.set_i32(1, 1);
            ctx.dsdevc.set_i32(2, 2);
            ctx.dsdevc.set_i32(3, 3);
            ctx.dsdevc.set_i32(4, 4);
            ctx.dsdevc.set_i32(5, 1);
            ctx.dsdevc.set_i32(6, 2);
            ctx.dsdevc.set_i32(7, 3);
            ctx.dsdevc.set_i32(8, 4);
            ctx.dsdevc.set_i32(9, 1);
            ctx.dsdevc.set_i32(10, 2);
            ctx.dsdevc.set_i32(11, 3);
            ctx.dsdevc.set_i32(12, 4);
            ctx.dsdevc.set_i32(13, 1);
            ctx.dsdevc.set_i32(14, 2);
            ctx.dsdevc.set_i32(15, 3);
            ctx.dsdevc.set_i32(16, 4);
            ctx.dsio = etch_f77_rt::WordBuf::new(2048);
            ctx.dsio.set_i32(1, 1);
            ctx.dsio.set_i32(2, 2);
            ctx.dsio.set_i32(3, 3);
            ctx.dsio.set_i32(4, 4);
            ctx.dsio.set_i32(5, 1);
            ctx.dsio.set_i32(6, 2);
            ctx.dsio.set_i32(7, 3);
            ctx.dsio.set_i32(8, 4);
            ctx.dsio.set_i32(9, 1);
            ctx.dsio.set_i32(10, 2);
            ctx.dsio.set_i32(11, 3);
            ctx.dsio.set_i32(12, 4);
            ctx.dsio.set_i32(13, 1);
            ctx.dsio.set_i32(14, 2);
            ctx.dsio.set_i32(15, 3);
            ctx.dsio.set_i32(16, 4);
            ctx.dsname = etch_f77_rt::WordBuf::new(2048);
            ctx.dsname.set_i32(1, 1);
            ctx.dsname.set_i32(2, 2);
            ctx.dsname.set_i32(3, 3);
            ctx.dsname.set_i32(4, 4);
            ctx.dsname.set_i32(5, 1);
            ctx.dsname.set_i32(6, 2);
            ctx.dsname.set_i32(7, 3);
            ctx.dsname.set_i32(8, 4);
            ctx.dsname.set_i32(9, 1);
            ctx.dsname.set_i32(10, 2);
            ctx.dsname.set_i32(11, 3);
            ctx.dsname.set_i32(12, 4);
            ctx.dsname.set_i32(13, 1);
            ctx.dsname.set_i32(14, 2);
            ctx.dsname.set_i32(15, 3);
            ctx.dsname.set_i32(16, 4);
            ctx.fcb = etch_f77_rt::WordBuf::new(2048);
            ctx.fcb.set_i32(1, 1);
            ctx.fcb.set_i32(2, 2);
            ctx.fcb.set_i32(3, 3);
            ctx.fcb.set_i32(4, 4);
            ctx.fcb.set_i32(5, 1);
            ctx.fcb.set_i32(6, 2);
            ctx.fcb.set_i32(7, 3);
            ctx.fcb.set_i32(8, 4);
            ctx.fcb.set_i32(9, 1);
            ctx.fcb.set_i32(10, 2);
            ctx.fcb.set_i32(11, 3);
            ctx.fcb.set_i32(12, 4);
            ctx.fcb.set_i32(13, 1);
            ctx.fcb.set_i32(14, 2);
            ctx.fcb.set_i32(15, 3);
            ctx.fcb.set_i32(16, 4);
            ctx.zzzzzz = etch_f77_rt::WordBuf::new(2048);
            ctx.zzzzzz.set_i32(1, 1);
            ctx.zzzzzz.set_i32(2, 2);
            ctx.zzzzzz.set_i32(3, 3);
            ctx.zzzzzz.set_i32(4, 4);
            ctx.zzzzzz.set_i32(5, 1);
            ctx.zzzzzz.set_i32(6, 2);
            ctx.zzzzzz.set_i32(7, 3);
            ctx.zzzzzz.set_i32(8, 4);
            ctx.zzzzzz.set_i32(9, 1);
            ctx.zzzzzz.set_i32(10, 2);
            ctx.zzzzzz.set_i32(11, 3);
            ctx.zzzzzz.set_i32(12, 4);
            ctx.zzzzzz.set_i32(13, 1);
            ctx.zzzzzz.set_i32(14, 2);
            ctx.zzzzzz.set_i32(15, 3);
            ctx.zzzzzz.set_i32(16, 4);
            dssdcb(&mut ctx);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 2));
            for w in 1..=2048i32 {
                let v = ctx.dbm.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("     DBM({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.dsdevc.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  DSDEVC({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.dsio.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("    DSIO({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.dsname.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  DSNAME({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.fcb.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("     FCB({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.zzzzzz.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  ZZZZZZ({:4})={:08X}\n", w, v as u32));
                }
            }
        }
        // ---- CASE 3 ----
        {
            let mut ctx = crate::commons::Context::new();
            ctx.dbm = etch_f77_rt::WordBuf::new(2048);
            ctx.dbm.set_i32(1, 4);
            ctx.dbm.set_i32(2, 1);
            ctx.dbm.set_i32(3, 2);
            ctx.dbm.set_i32(4, 3);
            ctx.dbm.set_i32(5, 4);
            ctx.dbm.set_i32(6, 1);
            ctx.dbm.set_i32(7, 2);
            ctx.dbm.set_i32(8, 3);
            ctx.dbm.set_i32(9, 4);
            ctx.dbm.set_i32(10, 1);
            ctx.dbm.set_i32(11, 2);
            ctx.dbm.set_i32(12, 3);
            ctx.dbm.set_i32(13, 4);
            ctx.dbm.set_i32(14, 1);
            ctx.dbm.set_i32(15, 2);
            ctx.dbm.set_i32(16, 3);
            ctx.dsdevc = etch_f77_rt::WordBuf::new(2048);
            ctx.dsdevc.set_i32(1, 4);
            ctx.dsdevc.set_i32(2, 1);
            ctx.dsdevc.set_i32(3, 2);
            ctx.dsdevc.set_i32(4, 3);
            ctx.dsdevc.set_i32(5, 4);
            ctx.dsdevc.set_i32(6, 1);
            ctx.dsdevc.set_i32(7, 2);
            ctx.dsdevc.set_i32(8, 3);
            ctx.dsdevc.set_i32(9, 4);
            ctx.dsdevc.set_i32(10, 1);
            ctx.dsdevc.set_i32(11, 2);
            ctx.dsdevc.set_i32(12, 3);
            ctx.dsdevc.set_i32(13, 4);
            ctx.dsdevc.set_i32(14, 1);
            ctx.dsdevc.set_i32(15, 2);
            ctx.dsdevc.set_i32(16, 3);
            ctx.dsio = etch_f77_rt::WordBuf::new(2048);
            ctx.dsio.set_i32(1, 4);
            ctx.dsio.set_i32(2, 1);
            ctx.dsio.set_i32(3, 2);
            ctx.dsio.set_i32(4, 3);
            ctx.dsio.set_i32(5, 4);
            ctx.dsio.set_i32(6, 1);
            ctx.dsio.set_i32(7, 2);
            ctx.dsio.set_i32(8, 3);
            ctx.dsio.set_i32(9, 4);
            ctx.dsio.set_i32(10, 1);
            ctx.dsio.set_i32(11, 2);
            ctx.dsio.set_i32(12, 3);
            ctx.dsio.set_i32(13, 4);
            ctx.dsio.set_i32(14, 1);
            ctx.dsio.set_i32(15, 2);
            ctx.dsio.set_i32(16, 3);
            ctx.dsname = etch_f77_rt::WordBuf::new(2048);
            ctx.dsname.set_i32(1, 4);
            ctx.dsname.set_i32(2, 1);
            ctx.dsname.set_i32(3, 2);
            ctx.dsname.set_i32(4, 3);
            ctx.dsname.set_i32(5, 4);
            ctx.dsname.set_i32(6, 1);
            ctx.dsname.set_i32(7, 2);
            ctx.dsname.set_i32(8, 3);
            ctx.dsname.set_i32(9, 4);
            ctx.dsname.set_i32(10, 1);
            ctx.dsname.set_i32(11, 2);
            ctx.dsname.set_i32(12, 3);
            ctx.dsname.set_i32(13, 4);
            ctx.dsname.set_i32(14, 1);
            ctx.dsname.set_i32(15, 2);
            ctx.dsname.set_i32(16, 3);
            ctx.fcb = etch_f77_rt::WordBuf::new(2048);
            ctx.fcb.set_i32(1, 4);
            ctx.fcb.set_i32(2, 1);
            ctx.fcb.set_i32(3, 2);
            ctx.fcb.set_i32(4, 3);
            ctx.fcb.set_i32(5, 4);
            ctx.fcb.set_i32(6, 1);
            ctx.fcb.set_i32(7, 2);
            ctx.fcb.set_i32(8, 3);
            ctx.fcb.set_i32(9, 4);
            ctx.fcb.set_i32(10, 1);
            ctx.fcb.set_i32(11, 2);
            ctx.fcb.set_i32(12, 3);
            ctx.fcb.set_i32(13, 4);
            ctx.fcb.set_i32(14, 1);
            ctx.fcb.set_i32(15, 2);
            ctx.fcb.set_i32(16, 3);
            ctx.zzzzzz = etch_f77_rt::WordBuf::new(2048);
            ctx.zzzzzz.set_i32(1, 4);
            ctx.zzzzzz.set_i32(2, 1);
            ctx.zzzzzz.set_i32(3, 2);
            ctx.zzzzzz.set_i32(4, 3);
            ctx.zzzzzz.set_i32(5, 4);
            ctx.zzzzzz.set_i32(6, 1);
            ctx.zzzzzz.set_i32(7, 2);
            ctx.zzzzzz.set_i32(8, 3);
            ctx.zzzzzz.set_i32(9, 4);
            ctx.zzzzzz.set_i32(10, 1);
            ctx.zzzzzz.set_i32(11, 2);
            ctx.zzzzzz.set_i32(12, 3);
            ctx.zzzzzz.set_i32(13, 4);
            ctx.zzzzzz.set_i32(14, 1);
            ctx.zzzzzz.set_i32(15, 2);
            ctx.zzzzzz.set_i32(16, 3);
            dssdcb(&mut ctx);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 3));
            for w in 1..=2048i32 {
                let v = ctx.dbm.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("     DBM({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.dsdevc.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  DSDEVC({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.dsio.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("    DSIO({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.dsname.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  DSNAME({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.fcb.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("     FCB({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.zzzzzz.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  ZZZZZZ({:4})={:08X}\n", w, v as u32));
                }
            }
        }
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/dssdcb.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
