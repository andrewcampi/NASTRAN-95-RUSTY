//! Port of `vendor/nastran95/mds/dsclos.f` (`SUBROUTINE DSCLOS`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

/// `PARAMETER (MAXFCB = 89)`.
pub const MAXFCB: i32 = 89i32;
/// `PARAMETER (MAXPRI = 80)`.
pub const MAXPRI: i32 = 80i32;

#[allow(unused_mut, unused_variables, unused_assignments, unused_parens, clippy::all)]
/// Port of Fortran `SUBROUTINE DSCLOS`.
pub fn dsclos(ctx: &mut crate::commons::Context, iunit: i32) {
    // print *,' dsclos,iunit=',iunit
    {
        let __u: i32 = iunit;
        let __iostat: i32 = ctx.io.close_unit(__u, false);
        let _ = __iostat;
    }
    { let __val = ctx.dbm.get_i32(20) + 1; ctx.dbm.set_i32(20, __val); }
    return;
}

#[cfg(test)]
#[allow(unused_mut)]
mod rusty_parity_tests {
    use super::*;

    #[test]
    fn dsclos_matches_gfortran_oracle_bit_exact() {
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
            let mut a_iunit: i32 = 11i32;
            dsclos(&mut ctx, a_iunit);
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
            let mut a_iunit: i32 = 12i32;
            dsclos(&mut ctx, a_iunit);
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
            let mut a_iunit: i32 = 13i32;
            dsclos(&mut ctx, a_iunit);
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
        }
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/dsclos.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
