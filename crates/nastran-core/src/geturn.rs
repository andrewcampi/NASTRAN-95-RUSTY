//! Port of `vendor/nastran95/mds/geturn.f` (`SUBROUTINE GETURN`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

/// `PARAMETER (MAXFCB = 89)`.
pub const MAXFCB: i32 = 89i32;
/// `PARAMETER (MAXPRI = 80)`.
pub const MAXPRI: i32 = 80i32;
/// `DATA MASK / '00007FFF'X /`.
pub const MASK: i32 = 0x00007FFF_u32 as i32;

#[allow(unused_mut, unused_variables, unused_assignments, unused_parens, clippy::all)]
/// Port of Fortran `SUBROUTINE GETURN`.
pub fn geturn(ctx: &mut crate::commons::Context, namfil: i32) {
    let mut ifst: i32 = 0i32;
    let mut lim: i32 = 0i32;
    let mut __do_end_3: i32 = 0;
    let mut __do_step_3: i32 = 1;
    let mut __label: i32 = 0;
    'dispatch: loop {
        match __label {
            0 => {
                if namfil == ctx.dsio.get_i32(41) && ctx.dbm.get_i32(10) != 0 {
                    __label = 20;
                    continue 'dispatch;
                }
                ctx.dbm.set_i32(10, 0);
                lim = 2 * ctx.xfist.get_i32(2) - 1;
                ifst = 1;
                __do_end_3 = lim;
                __do_step_3 = 2;
                if (__do_step_3 > 0 && ifst <= __do_end_3) || (__do_step_3 < 0 && ifst >= __do_end_3) {
                    __label = 1000003;
                } else {
                    __label = 2000003;
                }
            }
            1000003 => {
                if namfil != ctx.xfist.get_i32(3 + (((ifst) - 1))) {
                    __label = 15;
                    continue 'dispatch;
                }
                if namfil >= 101 && namfil <= 320 {
                    __label = 10;
                    continue 'dispatch;
                }
                if ctx.xfist.get_i32(3 + (((ifst + 1) - 1))) > 0 {
                    __label = 5;
                    continue 'dispatch;
                }
                { let __val = ctx.xxfiat.get_i32(1 + (((i32::abs(ctx.xfist.get_i32(3 + (((ifst+1) - 1)))) + 1) - 1))); ctx.dbm.set_i32(10, __val); }
                if ctx.dbm.get_i32(10) <= MAXPRI {
                    __label = 20;
                    continue 'dispatch;
                }
                __label = 2;
            }
            2 => {
                ctx.dbm.set_i32(10, 0);
                __label = 200;
                continue 'dispatch;
            }
            5 => {
                { let __val = etch_f77_rt::andf(ctx.xfiat.get_i32(4 + (((ctx.xfist.get_i32(3 + (((ifst+1) - 1))) - 2) - 1))), MASK); ctx.dbm.set_i32(10, __val); }
                __label = 20;
                continue 'dispatch;
            }
            10 => {
                { let __val = etch_f77_rt::andf(ctx.xfiat.get_i32(4 + (((ctx.xfist.get_i32(3 + (((ifst+1) - 1))) - 2) - 1))), MASK); ctx.dbm.set_i32(10, __val); }
                if ctx.dbm.get_i32(10) > MAXPRI {
                    __label = 2;
                    continue 'dispatch;
                }
                { let __idx = 1 + (((namfil-100) - 1)); let __val = ctx.dbm.get_i32(10); ctx.dsunit.set_i32(__idx, __val); }
                __label = 20;
                continue 'dispatch;
            }
            15 => {
                ifst = ifst + __do_step_3;
                if (__do_step_3 > 0 && ifst <= __do_end_3) || (__do_step_3 < 0 && ifst >= __do_end_3) {
                    __label = 1000003;
                    continue 'dispatch;
                }
                __label = 2000003;
            }
            2000003 => {
                __label = 200;
                continue 'dispatch;
            }
            20 => {
                { let __val = ctx.fcb.get_i32(1 + (((1) - 1) + ((ctx.dbm.get_i32(10)) - 1) * (17))); ctx.dsio.set_i32(3, __val); }
                if ctx.dsio.get_i32(3) == 2 {
                    ctx.dsio.set_i32(3, 0);
                }
                { let __val = ctx.fcb.get_i32(1 + (((3) - 1) + ((ctx.dbm.get_i32(10)) - 1) * (17))); ctx.dsio.set_i32(21, __val); }
                { let __val = ctx.fcb.get_i32(1 + (((4) - 1) + ((ctx.dbm.get_i32(10)) - 1) * (17))); ctx.dbm.set_i32(7, __val); }
                ctx.dsio.set_i32(41, namfil);
                __label = 200;
            }
            200 => {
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
    fn geturn_matches_gfortran_oracle_bit_exact() {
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
            ctx.dsunit = etch_f77_rt::WordBuf::new(2048);
            ctx.dsunit.set_i32(1, 2);
            ctx.dsunit.set_i32(2, 3);
            ctx.dsunit.set_i32(3, 4);
            ctx.dsunit.set_i32(4, 1);
            ctx.dsunit.set_i32(5, 2);
            ctx.dsunit.set_i32(6, 3);
            ctx.dsunit.set_i32(7, 4);
            ctx.dsunit.set_i32(8, 1);
            ctx.dsunit.set_i32(9, 2);
            ctx.dsunit.set_i32(10, 3);
            ctx.dsunit.set_i32(11, 4);
            ctx.dsunit.set_i32(12, 1);
            ctx.dsunit.set_i32(13, 2);
            ctx.dsunit.set_i32(14, 3);
            ctx.dsunit.set_i32(15, 4);
            ctx.dsunit.set_i32(16, 1);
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
            ctx.xfiat = etch_f77_rt::WordBuf::new(2048);
            ctx.xfiat.set_i32(7, 1128354629);
            ctx.xfiat.set_i32(8, 538976288);
            ctx.xfist = etch_f77_rt::WordBuf::new(2048);
            ctx.xfist.set_i32(2, 3);
            ctx.xfist.set_i32(3, 1);
            ctx.xfist.set_i32(4, 5);
            ctx.xfist.set_i32(5, 0);
            ctx.xfist.set_i32(6, 0);
            ctx.xfist.set_i32(7, -2);
            ctx.xfist.set_i32(8, -3);
            ctx.xxfiat = etch_f77_rt::WordBuf::new(2048);
            ctx.xxfiat.set_i32(1, 2);
            ctx.xxfiat.set_i32(2, 3);
            ctx.xxfiat.set_i32(3, 4);
            ctx.xxfiat.set_i32(4, 1);
            ctx.xxfiat.set_i32(5, 2);
            ctx.xxfiat.set_i32(6, 3);
            ctx.xxfiat.set_i32(7, 4);
            ctx.xxfiat.set_i32(8, 1);
            ctx.xxfiat.set_i32(9, 2);
            ctx.xxfiat.set_i32(10, 3);
            ctx.xxfiat.set_i32(11, 4);
            ctx.xxfiat.set_i32(12, 1);
            ctx.xxfiat.set_i32(13, 2);
            ctx.xxfiat.set_i32(14, 3);
            ctx.xxfiat.set_i32(15, 4);
            ctx.xxfiat.set_i32(16, 1);
            let mut a_namfil: i32 = 2i32;
            geturn(&mut ctx, a_namfil);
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
                let v = ctx.dsunit.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  DSUNIT({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.fcb.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("     FCB({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.xfiat.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("   XFIAT({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.xfist.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("   XFIST({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.xxfiat.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  XXFIAT({:4})={:08X}\n", w, v as u32));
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
            ctx.dsunit = etch_f77_rt::WordBuf::new(2048);
            ctx.dsunit.set_i32(1, 1);
            ctx.dsunit.set_i32(2, 2);
            ctx.dsunit.set_i32(3, 3);
            ctx.dsunit.set_i32(4, 4);
            ctx.dsunit.set_i32(5, 1);
            ctx.dsunit.set_i32(6, 2);
            ctx.dsunit.set_i32(7, 3);
            ctx.dsunit.set_i32(8, 4);
            ctx.dsunit.set_i32(9, 1);
            ctx.dsunit.set_i32(10, 2);
            ctx.dsunit.set_i32(11, 3);
            ctx.dsunit.set_i32(12, 4);
            ctx.dsunit.set_i32(13, 1);
            ctx.dsunit.set_i32(14, 2);
            ctx.dsunit.set_i32(15, 3);
            ctx.dsunit.set_i32(16, 4);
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
            ctx.xfiat = etch_f77_rt::WordBuf::new(2048);
            ctx.xfiat.set_i32(7, 1128354629);
            ctx.xfiat.set_i32(8, 538976288);
            ctx.xfist = etch_f77_rt::WordBuf::new(2048);
            ctx.xfist.set_i32(2, 3);
            ctx.xfist.set_i32(3, 1);
            ctx.xfist.set_i32(4, 5);
            ctx.xfist.set_i32(5, 0);
            ctx.xfist.set_i32(6, 0);
            ctx.xfist.set_i32(7, -2);
            ctx.xfist.set_i32(8, -3);
            ctx.xxfiat = etch_f77_rt::WordBuf::new(2048);
            ctx.xxfiat.set_i32(1, 1);
            ctx.xxfiat.set_i32(2, 2);
            ctx.xxfiat.set_i32(3, 3);
            ctx.xxfiat.set_i32(4, 4);
            ctx.xxfiat.set_i32(5, 1);
            ctx.xxfiat.set_i32(6, 2);
            ctx.xxfiat.set_i32(7, 3);
            ctx.xxfiat.set_i32(8, 4);
            ctx.xxfiat.set_i32(9, 1);
            ctx.xxfiat.set_i32(10, 2);
            ctx.xxfiat.set_i32(11, 3);
            ctx.xxfiat.set_i32(12, 4);
            ctx.xxfiat.set_i32(13, 1);
            ctx.xxfiat.set_i32(14, 2);
            ctx.xxfiat.set_i32(15, 3);
            ctx.xxfiat.set_i32(16, 4);
            let mut a_namfil: i32 = 0i32;
            geturn(&mut ctx, a_namfil);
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
                let v = ctx.dsunit.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  DSUNIT({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.fcb.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("     FCB({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.xfiat.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("   XFIAT({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.xfist.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("   XFIST({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.xxfiat.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  XXFIAT({:4})={:08X}\n", w, v as u32));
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
            ctx.dsunit = etch_f77_rt::WordBuf::new(2048);
            ctx.dsunit.set_i32(1, 4);
            ctx.dsunit.set_i32(2, 1);
            ctx.dsunit.set_i32(3, 2);
            ctx.dsunit.set_i32(4, 3);
            ctx.dsunit.set_i32(5, 4);
            ctx.dsunit.set_i32(6, 1);
            ctx.dsunit.set_i32(7, 2);
            ctx.dsunit.set_i32(8, 3);
            ctx.dsunit.set_i32(9, 4);
            ctx.dsunit.set_i32(10, 1);
            ctx.dsunit.set_i32(11, 2);
            ctx.dsunit.set_i32(12, 3);
            ctx.dsunit.set_i32(13, 4);
            ctx.dsunit.set_i32(14, 1);
            ctx.dsunit.set_i32(15, 2);
            ctx.dsunit.set_i32(16, 3);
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
            ctx.xfiat = etch_f77_rt::WordBuf::new(2048);
            ctx.xfiat.set_i32(7, 1128354629);
            ctx.xfiat.set_i32(8, 538976288);
            ctx.xfist = etch_f77_rt::WordBuf::new(2048);
            ctx.xfist.set_i32(2, 3);
            ctx.xfist.set_i32(3, 1);
            ctx.xfist.set_i32(4, 5);
            ctx.xfist.set_i32(5, 0);
            ctx.xfist.set_i32(6, 0);
            ctx.xfist.set_i32(7, -2);
            ctx.xfist.set_i32(8, -3);
            ctx.xxfiat = etch_f77_rt::WordBuf::new(2048);
            ctx.xxfiat.set_i32(1, 4);
            ctx.xxfiat.set_i32(2, 1);
            ctx.xxfiat.set_i32(3, 2);
            ctx.xxfiat.set_i32(4, 3);
            ctx.xxfiat.set_i32(5, 4);
            ctx.xxfiat.set_i32(6, 1);
            ctx.xxfiat.set_i32(7, 2);
            ctx.xxfiat.set_i32(8, 3);
            ctx.xxfiat.set_i32(9, 4);
            ctx.xxfiat.set_i32(10, 1);
            ctx.xxfiat.set_i32(11, 2);
            ctx.xxfiat.set_i32(12, 3);
            ctx.xxfiat.set_i32(13, 4);
            ctx.xxfiat.set_i32(14, 1);
            ctx.xxfiat.set_i32(15, 2);
            ctx.xxfiat.set_i32(16, 3);
            let mut a_namfil: i32 = -4i32;
            geturn(&mut ctx, a_namfil);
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
                let v = ctx.dsunit.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  DSUNIT({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.fcb.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("     FCB({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.xfiat.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("   XFIAT({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.xfist.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("   XFIST({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.xxfiat.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  XXFIAT({:4})={:08X}\n", w, v as u32));
                }
            }
        }
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/geturn.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
