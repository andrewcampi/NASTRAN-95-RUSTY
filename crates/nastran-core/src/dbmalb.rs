//! Port of `vendor/nastran95/mds/dbmalb.f` (`SUBROUTINE DBMALB`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

/// `PARAMETER (MAXFCB = 89)`.
pub const MAXFCB: i32 = 89i32;
/// `PARAMETER (MAXPRI = 80)`.
pub const MAXPRI: i32 = 80i32;

#[allow(unused_mut, unused_variables, unused_assignments, unused_parens, clippy::all)]
/// Port of Fortran `SUBROUTINE DBMALB`.
pub fn dbmalb(ctx: &mut crate::commons::Context, lenreq: i32, index: &mut i32) {
    let mut iprev: i32 = 0i32;
    let mut lenavl: i32 = 0i32;
    let mut newind: i32 = 0i32;
    let mut next: i32 = 0i32;
    let mut __label: i32 = 0;
    'dispatch: loop {
        match __label {
            0 => {
                next = ctx.dbm.get_i32(2);
                if ctx.dbm.get_i32(2) == 0 {
                    __label = 701;
                    continue 'dispatch;
                }
                __label = 10;
            }
            10 => {
                // OBTAIN THE LENGTH OF THE FREE BLOCK
                lenavl = ctx.zzzzzz.get_i32(1 + (((next + 2) - 1)));
                if lenavl >= lenreq {
                    __label = 100;
                    continue 'dispatch;
                }
                // MEMORY NOT AVAILABLE IN THIS BLOCK, CHECK FOR OTHER BLOCKS
                next = ctx.zzzzzz.get_i32(1 + (((next + 1) - 1)));
                // IF NO MORE FREE BLOCKS, RETURN WITH INDEX SET TO -1
                if next == 0 {
                    __label = 701;
                    continue 'dispatch;
                }
                __label = 10;
                continue 'dispatch;
            }
            100 => {
                // RETURN POINTER FOR THIS BLOCK
                (*index) = next;
                if lenreq != lenavl {
                    __label = 200;
                    continue 'dispatch;
                }
                // COME HERE WHEN REQUESTED BLOCK SAME SIZE AS FREE BLOCK
                next = ctx.zzzzzz.get_i32(1 + (((next+1) - 1)));
                iprev = ctx.zzzzzz.get_i32(1 + ((((*index)) - 1)));
                if iprev == 0 {
                    __label = 110;
                    continue 'dispatch;
                }
                if next == 0 {
                    __label = 120;
                    continue 'dispatch;
                }
                // CONNECT THE PREVIOUS FREE BLOCK WITH THE NEXT FREE BLOCK
                ctx.zzzzzz.set_i32(1 + (((iprev+1) - 1)), next);
                ctx.zzzzzz.set_i32(1 + (((next) - 1)), iprev);
                __label = 700;
                continue 'dispatch;
            }
            110 => {
                if next == 0 {
                    __label = 130;
                    continue 'dispatch;
                }
                // NO PREVIOUS BLOCK, SET IDBFRE TO POINT TO NEW FIRST FREE BLOCK
                ctx.dbm.set_i32(2, next);
                ctx.zzzzzz.set_i32(1 + (((next) - 1)), 0);
                __label = 700;
                continue 'dispatch;
            }
            120 => {
                // PREVIOUS BLOCK EXITS BUT BLOCK ALLOCATED WAS LAST IN CHAIN
                ctx.zzzzzz.set_i32(1 + (((iprev+1) - 1)), 0);
                __label = 700;
                continue 'dispatch;
            }
            130 => {
                // NO MORE FREE BLOCKS EXIST, SET IDBFRE TO ZERO
                ctx.dbm.set_i32(2, 0);
                __label = 700;
                continue 'dispatch;
            }
            200 => {
                // COME HERE WHEN FREE BLOCK HAS MORE SPACE THEN REQUESTED
                newind = (*index) + lenreq + 4;
                iprev = ctx.zzzzzz.get_i32(1 + ((((*index)) - 1)));
                next = ctx.zzzzzz.get_i32(1 + ((((*index)+1) - 1)));
                // CHECK TO DETERMINE IF ANY SPACE REMAINS
                if ( lenavl-lenreq-4 ) <= 0 {
                    __label = 240;
                    continue 'dispatch;
                }
                // RECOMPUTE FREE SPACE AND SET UP CHAIN WORDS
                ctx.zzzzzz.set_i32(1 + (((newind+2) - 1)), lenavl - lenreq - 4);
                if iprev == 0 {
                    __label = 210;
                    continue 'dispatch;
                }
                if next == 0 {
                    __label = 220;
                    continue 'dispatch;
                }
                // CONNECT TO PREVIOUS AND NEXT FREE BLOCK
                ctx.zzzzzz.set_i32(1 + (((newind) - 1)), iprev);
                ctx.zzzzzz.set_i32(1 + (((newind+1) - 1)), next);
                ctx.zzzzzz.set_i32(1 + (((iprev+1) - 1)), newind);
                ctx.zzzzzz.set_i32(1 + (((next) - 1)), newind);
                __label = 700;
                continue 'dispatch;
            }
            210 => {
                if next == 0 {
                    __label = 230;
                    continue 'dispatch;
                }
                // NO PREVIOUS BLOCK, NEWLY CREATED BLOCK BECOMES THE FIRST FREE BLOCK
                ctx.dbm.set_i32(2, newind);
                ctx.zzzzzz.set_i32(1 + (((newind) - 1)), 0);
                ctx.zzzzzz.set_i32(1 + (((newind+1) - 1)), next);
                ctx.zzzzzz.set_i32(1 + (((next) - 1)), newind);
                __label = 700;
                continue 'dispatch;
            }
            220 => {
                // PREVIOUS BLOCK EXISTS BUT THE NEWLY CREATED BLOCK IS LAST
                ctx.zzzzzz.set_i32(1 + (((iprev+1) - 1)), newind);
                ctx.zzzzzz.set_i32(1 + (((newind) - 1)), iprev);
                ctx.zzzzzz.set_i32(1 + (((newind+1) - 1)), 0);
                __label = 700;
                continue 'dispatch;
            }
            230 => {
                // NEW BLOCK IS THE ONLY FREE BLOCK
                ctx.dbm.set_i32(2, newind);
                ctx.zzzzzz.set_i32(1 + (((newind) - 1)), 0);
                ctx.zzzzzz.set_i32(1 + (((newind+1) - 1)), 0);
                __label = 700;
                continue 'dispatch;
            }
            240 => {
                // FREE CHAIN IS EXHAUSTED
                ctx.dbm.set_i32(2, 0);
                __label = 701;
            }
            701 => {
                (*index) = -1;
                return;
            }
            700 => {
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
    fn dbmalb_matches_gfortran_oracle_bit_exact() {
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
            let mut a_lenreq: i32 = 4i32;
            let mut a_index: i32 = 3i32;
            dbmalb(&mut ctx, a_lenreq, &mut a_index);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 1));
            out.push_str(&format!("   INDEX({:4})={:08X}\n", 1, a_index as u32));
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
            let mut a_lenreq: i32 = 0i32;
            let mut a_index: i32 = 0i32;
            dbmalb(&mut ctx, a_lenreq, &mut a_index);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 2));
            out.push_str(&format!("   INDEX({:4})={:08X}\n", 1, a_index as u32));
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
            let mut a_lenreq: i32 = -4i32;
            let mut a_index: i32 = -4i32;
            dbmalb(&mut ctx, a_lenreq, &mut a_index);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 3));
            out.push_str(&format!("   INDEX({:4})={:08X}\n", 1, a_index as u32));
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
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/dbmalb.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
