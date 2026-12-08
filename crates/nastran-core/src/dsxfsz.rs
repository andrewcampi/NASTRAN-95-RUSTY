//! Port of `vendor/nastran95/mds/dsxfsz.f` (`SUBROUTINE DSXFSZ`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

/// `PARAMETER (MAXFCB = 89)`.
pub const MAXFCB: i32 = 89i32;
/// `PARAMETER (MAXPRI = 80)`.
pub const MAXPRI: i32 = 80i32;
/// `PARAMETER (NUMFCB = 89)`.
pub const NUMFCB: i32 = 89i32;
/// `PARAMETER (NUMSOF = 10)`.
pub const NUMSOF: i32 = 10i32;

#[allow(unused_mut, unused_variables, unused_assignments, unused_parens, clippy::all)]
/// Port of Fortran `SUBROUTINE DSXFSZ`.
pub fn dsxfsz(ctx: &mut crate::commons::Context) {
    let mut i: i32 = 0i32;
    let mut ifrblk: i32 = 0i32;
    let mut index: i32 = 0i32;
    let mut indx: i32 = 0i32;
    let mut ipblks: i32 = 0i32;
    let mut itotal: i32 = 0i32;
    let mut itotl1: i32 = 0i32;
    let mut itotl2: i32 = 0i32;
    let mut lasblk: i32 = 0i32;
    let mut lblock: i32 = 0i32;
    let mut lim: i32 = 0i32;
    let mut maxusd: i32 = 0i32;
    let mut maxusm: i32 = 0i32;
    let mut nexblk: i32 = 0i32;
    let mut numblk: i32 = 0i32;
    let mut nun: i32 = 0i32;
    let mut __do_end_18: i32 = 0;
    let mut __do_step_18: i32 = 1;
    let mut __do_end_29: i32 = 0;
    let mut __do_step_29: i32 = 1;
    let mut __label: i32 = 0;
    'dispatch: loop {
        match __label {
            0 => {
                { let __val = ctx.dbm.get_i32(10); ctx.dsio.set_i32(7, __val); }
                nun = 0;
                itotal = 0;
                __label = 10;
            }
            10 => {
                lasblk = ctx.fcb.get_i32(1 + (((6) - 1) + ((ctx.dsio.get_i32(7)) - 1) * (17)));
                ifrblk = ctx.fcb.get_i32(1 + (((5) - 1) + ((ctx.dsio.get_i32(7)) - 1) * (17)));
                numblk = lasblk - ifrblk + 1;
                if ctx.dsio.get_i32(7) == ctx.dbm.get_i32(10) {
                    __label = 20;
                    continue 'dispatch;
                }
                nun = nun + 1;
                itotal = itotal + numblk;
                __label = 40;
                continue 'dispatch;
            }
            20 => {
                ipblks = numblk;
                if ctx.fcb.get_i32(1 + (((10) - 1) + ((ctx.dbm.get_i32(10)) - 1) * (17))) == 0 {
                    __label = 40;
                    continue 'dispatch;
                }
                index = ctx.fcb.get_i32(1 + (((10) - 1) + ((ctx.dbm.get_i32(10)) - 1) * (17)));
                lblock = ctx.zzzzzz.get_i32(1 + (((index+3) - 1)));
                ipblks = ipblks + lblock;
                __label = 40;
            }
            40 => {
                { let __val = etch_f77_rt::andf(ctx.ginox.get_i32(3 + (((3) - 1) + ((ctx.dsio.get_i32(7)) - 1) * (3))), ctx.dsio.get_i32(11)); ctx.dsio.set_i32(7, __val); }
                if ctx.dsio.get_i32(7) != 0 {
                    __label = 10;
                    continue 'dispatch;
                }
                lim = 2 * ctx.xfist.get_i32(2);
                i = 1;
                __do_end_18 = lim;
                __do_step_18 = 2;
                if (__do_step_18 > 0 && i <= __do_end_18) || (__do_step_18 < 0 && i >= __do_end_18) {
                    __label = 1000018;
                } else {
                    __label = 2000018;
                }
            }
            1000018 => {
                if ctx.dbm.get_i32(11) != ctx.xfist.get_i32(3 + (((i) - 1))) {
                    __label = 50;
                    continue 'dispatch;
                }
                if ctx.xfist.get_i32(3 + (((i+1) - 1))) <= 0 {
                    __label = 70;
                    continue 'dispatch;
                }
                indx = ctx.xfist.get_i32(3 + (((i+1) - 1)));
                ctx.xfiat.set_i32(1 + (((indx+7) - 1)), ipblks * etch_f77_rt::pow_i32(2, 16) + nun * etch_f77_rt::pow_i32(2, 8));
                ctx.xfiat.set_i32(1 + (((indx+8) - 1)), itotal * etch_f77_rt::pow_i32(2, 16));
                __label = 70;
                continue 'dispatch;
            }
            50 => {
                i = i + __do_step_18;
                if (__do_step_18 > 0 && i <= __do_end_18) || (__do_step_18 < 0 && i >= __do_end_18) {
                    __label = 1000018;
                    continue 'dispatch;
                }
                __label = 2000018;
            }
            2000018 => {
                __label = 70;
            }
            70 => {
                maxusm = 0;
                maxusd = 0;
                i = 1;
                __do_end_29 = 80;
                __do_step_29 = 1;
                if (__do_step_29 > 0 && i <= __do_end_29) || (__do_step_29 < 0 && i >= __do_end_29) {
                    __label = 1000029;
                } else {
                    __label = 2000029;
                }
            }
            1000029 => {
                if i == 7 {
                    __label = 100;
                    continue 'dispatch;
                }
                itotl1 = 0;
                itotl2 = 0;
                if ctx.fcb.get_i32(1 + (((4) - 1) + ((i) - 1) * (17))) == 0 {
                    __label = 100;
                    continue 'dispatch;
                }
                nexblk = ctx.fcb.get_i32(1 + (((10) - 1) + ((i) - 1) * (17)));
                if nexblk != 0 {
                    itotl1 = ctx.zzzzzz.get_i32(1 + (((nexblk+3) - 1)));
                }
                if ctx.fcb.get_i32(1 + (((5) - 1) + ((i) - 1) * (17))) != 0 {
                    itotl2 = ctx.fcb.get_i32(1 + (((6) - 1) + ((i) - 1) * (17))) - ctx.fcb.get_i32(1 + (((5) - 1) + ((i) - 1) * (17))) + 1;
                }
                maxusm = maxusm + itotl1;
                maxusd = maxusd + itotl2;
                __label = 100;
            }
            100 => {
                i = i + __do_step_29;
                if (__do_step_29 > 0 && i <= __do_end_29) || (__do_step_29 < 0 && i >= __do_end_29) {
                    __label = 1000029;
                    continue 'dispatch;
                }
                __label = 2000029;
            }
            2000029 => {
                if ctx.dbm.get_i32(13) < maxusm {
                    ctx.dbm.set_i32(13, maxusm);
                }
                if ctx.dbm.get_i32(14) < maxusd {
                    ctx.dbm.set_i32(14, maxusd);
                }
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
    fn dsxfsz_matches_gfortran_oracle_bit_exact() {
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
            ctx.ginox = etch_f77_rt::WordBuf::new(2048);
            ctx.ginox.set_i32(1, 2);
            ctx.ginox.set_i32(2, 3);
            ctx.ginox.set_i32(3, 4);
            ctx.ginox.set_i32(4, 1);
            ctx.ginox.set_i32(5, 2);
            ctx.ginox.set_i32(6, 3);
            ctx.ginox.set_i32(7, 4);
            ctx.ginox.set_i32(8, 1);
            ctx.ginox.set_i32(9, 2);
            ctx.ginox.set_i32(10, 3);
            ctx.ginox.set_i32(11, 4);
            ctx.ginox.set_i32(12, 1);
            ctx.ginox.set_i32(13, 2);
            ctx.ginox.set_i32(14, 3);
            ctx.ginox.set_i32(15, 4);
            ctx.ginox.set_i32(16, 1);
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
            dsxfsz(&mut ctx);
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
                let v = ctx.ginox.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("   GINOX({:4})={:08X}\n", w, v as u32));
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
            ctx.ginox = etch_f77_rt::WordBuf::new(2048);
            ctx.ginox.set_i32(1, 1);
            ctx.ginox.set_i32(2, 2);
            ctx.ginox.set_i32(3, 3);
            ctx.ginox.set_i32(4, 4);
            ctx.ginox.set_i32(5, 1);
            ctx.ginox.set_i32(6, 2);
            ctx.ginox.set_i32(7, 3);
            ctx.ginox.set_i32(8, 4);
            ctx.ginox.set_i32(9, 1);
            ctx.ginox.set_i32(10, 2);
            ctx.ginox.set_i32(11, 3);
            ctx.ginox.set_i32(12, 4);
            ctx.ginox.set_i32(13, 1);
            ctx.ginox.set_i32(14, 2);
            ctx.ginox.set_i32(15, 3);
            ctx.ginox.set_i32(16, 4);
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
            dsxfsz(&mut ctx);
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
                let v = ctx.ginox.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("   GINOX({:4})={:08X}\n", w, v as u32));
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
            ctx.ginox = etch_f77_rt::WordBuf::new(2048);
            ctx.ginox.set_i32(1, 4);
            ctx.ginox.set_i32(2, 1);
            ctx.ginox.set_i32(3, 2);
            ctx.ginox.set_i32(4, 3);
            ctx.ginox.set_i32(5, 4);
            ctx.ginox.set_i32(6, 1);
            ctx.ginox.set_i32(7, 2);
            ctx.ginox.set_i32(8, 3);
            ctx.ginox.set_i32(9, 4);
            ctx.ginox.set_i32(10, 1);
            ctx.ginox.set_i32(11, 2);
            ctx.ginox.set_i32(12, 3);
            ctx.ginox.set_i32(13, 4);
            ctx.ginox.set_i32(14, 1);
            ctx.ginox.set_i32(15, 2);
            ctx.ginox.set_i32(16, 3);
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
            dsxfsz(&mut ctx);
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
                let v = ctx.ginox.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("   GINOX({:4})={:08X}\n", w, v as u32));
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
                let v = ctx.zzzzzz.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  ZZZZZZ({:4})={:08X}\n", w, v as u32));
                }
            }
        }
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/dsxfsz.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
