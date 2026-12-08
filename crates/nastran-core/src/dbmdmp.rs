//! Port of `vendor/nastran95/mds/dbmdmp.f` (`SUBROUTINE DBMDMP`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

/// `PARAMETER (MAXFCB = 89)`.
pub const MAXFCB: i32 = 89i32;
/// `PARAMETER (MAXPRI = 80)`.
pub const MAXPRI: i32 = 80i32;

#[allow(unused_mut, unused_variables, unused_assignments, unused_parens, clippy::all)]
/// Port of Fortran `SUBROUTINE DBMDMP`.
pub fn dbmdmp(ctx: &mut crate::commons::Context) {
    let mut i: i32 = 0i32;
    let mut icnt: i32 = 0i32;
    let mut itotal: i32 = 0i32;
    let mut itotbk: i32 = 0i32;
    let mut ival: i32 = 0i32;
    let mut ivaln: i32 = 0i32;
    let mut ivalp: i32 = 0i32;
    let mut k: i32 = 0i32;
    let mut next: i32 = 0i32;
    let mut __label: i32 = 0;
    'dispatch: loop {
        match __label {
            0 => {
                {
                    let mut __io_args: Vec<etch_f77_rt::FmtArg> = Vec::new();
                    etch_f77_rt::push_fmt_arg(&mut __io_args, &(ctx.dbm.get_i32(1)));
                    etch_f77_rt::push_fmt_arg(&mut __io_args, &(ctx.dbm.get_i32(2)));
                    etch_f77_rt::push_fmt_arg(&mut __io_args, &(ctx.dbm.get_i32(3)));
                    etch_f77_rt::push_fmt_arg(&mut __io_args, &(ctx.dbm.get_i32(4)));
                    etch_f77_rt::push_fmt_arg(&mut __io_args, &(ctx.dbm.get_i32(5)));
                    etch_f77_rt::push_fmt_arg(&mut __io_args, &(ctx.dbm.get_i32(6)));
                    etch_f77_rt::push_fmt_arg(&mut __io_args, &(ctx.dbm.get_i32(7)));
                    etch_f77_rt::push_fmt_arg(&mut __io_args, &(ctx.dbm.get_i32(8)));
                    etch_f77_rt::push_fmt_arg(&mut __io_args, &(ctx.dbm.get_i32(9)));
                    etch_f77_rt::push_fmt_arg(&mut __io_args, &(ctx.dbm.get_i32(10)));
                    etch_f77_rt::push_fmt_arg(&mut __io_args, &(ctx.dbm.get_i32(11)));
                    etch_f77_rt::push_fmt_arg(&mut __io_args, &(ctx.dbm.get_i32(12)));
                    etch_f77_rt::push_fmt_arg(&mut __io_args, &(ctx.dbm.get_i32(13)));
                    etch_f77_rt::push_fmt_arg(&mut __io_args, &(ctx.dbm.get_i32(14)));
                    etch_f77_rt::push_fmt_arg(&mut __io_args, &(ctx.dbm.get_i32(15)));
                    etch_f77_rt::push_fmt_arg(&mut __io_args, &(ctx.dbm.get_i32(16)));
                    etch_f77_rt::push_fmt_arg(&mut __io_args, &(ctx.dbm.get_i32(17)));
                    etch_f77_rt::push_fmt_arg(&mut __io_args, &(ctx.dbm.get_i32(18)));
                    etch_f77_rt::push_fmt_arg(&mut __io_args, &(ctx.dbm.get_i32(19)));
                    etch_f77_rt::push_fmt_arg(&mut __io_args, &(ctx.dbm.get_i32(20)));
                    etch_f77_rt::push_fmt_arg(&mut __io_args, &(ctx.dbm.get_i32(21)));
                    etch_f77_rt::push_fmt_arg(&mut __io_args, &(ctx.dbm.get_i32(22)));
                    etch_f77_rt::push_fmt_arg(&mut __io_args, &(ctx.dbm.get_i32(23)));
                    let __unit: i32 = ctx.system.get_i32(2);
                    ctx.io.write_formatted(__unit, "/,' CONTENTS OF / DBM / FOLLOW:'                           ,/,' IDBBAS =',I8,' IDBFRE =',I8,' IDBDIR =',I8,' INDBAS =',I8    ,/,' INDCLR =',I8,' INDCBP =',I8,' NBLOCK =',I8,' LENALC =',I8    ,/,' IOCODE =',I8,' IFILEX =',I8,' NAME   =',I8,' MAXALC =',I8    ,/,' MAXBLK =',I8,' MAXDSK =',I8,' IDBLEN =',I8,' IDBADR =',I8    ,/,' IBASBF =',I8,' INDDIR =',I8,' NUMOPN =',I8,' NUMCLS =',I8    ,/,' NUMWRI =',I8,' NUMREA -',I8,' LENOPC =',I8 ", &__io_args);
                }
                {
                    let mut __io_args: Vec<etch_f77_rt::FmtArg> = Vec::new();
                    let __unit: i32 = ctx.system.get_i32(2);
                    ctx.io.write_formatted(__unit, "/,' CONTENTS OF FCB FOLLOW:',/", &__io_args);
                }
                i = 1;
                let __do_end_43 = 80;
                let __do_step_43 = 1;
                while (__do_step_43 > 0 && i <= __do_end_43) || (__do_step_43 < 0 && i >= __do_end_43) {
                    {
                        let mut __io_args: Vec<etch_f77_rt::FmtArg> = Vec::new();
                        etch_f77_rt::push_fmt_arg(&mut __io_args, &(i));
                        k = 1;
                        let __ido_end_0 = 15;
                        let __ido_step_0 = 1;
                        while (__ido_step_0 > 0 && k <= __ido_end_0) || (__ido_step_0 < 0 && k >= __ido_end_0) {
                            etch_f77_rt::push_fmt_arg(&mut __io_args, &(ctx.fcb.get_i32(1 + (((k) - 1) + ((i) - 1) * (17)))));
                            k = k + __ido_step_0;
                        }
                        let __unit: i32 = ctx.system.get_i32(2);
                        ctx.io.write_formatted(__unit, "I3,'-',I3,I7,4I5,I12,I2,4I7,2A4,I4", &__io_args);
                    }
                    i = i + __do_step_43;
                }
                crate::dbmdia::dbmdia(ctx);
                // WRITE ( IWR, 906 )
                // WRITE ( IWR, 907 )
                next = ctx.dbm.get_i32(2);
                itotal = 0;
                itotbk = 0;
                icnt = 0;
                if next == 0 {
                    __label = 40;
                    continue 'dispatch;
                }
                __label = 30;
            }
            30 => {
                icnt = icnt + 1;
                if next == 0 {
                    __label = 50;
                    continue 'dispatch;
                }
                ival = next;
                ivalp = ctx.zzzzzz.get_i32(1 + (((next) - 1)));
                ivaln = ctx.zzzzzz.get_i32(1 + (((next+1) - 1)));
                if ctx.zzzzzz.get_i32(1 + (((next) - 1))) == 0 {
                    ivalp = 0;
                }
                if ctx.zzzzzz.get_i32(1 + (((next+1) - 1))) == 0 {
                    ivaln = 0;
                }
                itotal = itotal + ctx.zzzzzz.get_i32(1 + (((next+2) - 1)));
                itotbk = itotbk + 1;
                // WRITE ( IWR, 908 ) ICNT,IVAL,IVALP,IVALN,MEM(NEXT+2)
                next = ctx.zzzzzz.get_i32(1 + (((next+1) - 1)));
                __label = 30;
                continue 'dispatch;
            }
            40 => {
                // WRITE( IWR, 909 )
                __label = 60;
                continue 'dispatch;
            }
            50 => {
                __label = 60;
            }
            60 => {
                // WRITE( IWR, 910 ) ITOTAL, ITOTBK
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
    fn dbmdmp_matches_gfortran_oracle_bit_exact() {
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
            ctx.zzzzzz = etch_f77_rt::WordBuf::new(2048);
            dbmdmp(&mut ctx);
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
                let v = ctx.system.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  SYSTEM({:4})={:08X}\n", w, v as u32));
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
            ctx.zzzzzz = etch_f77_rt::WordBuf::new(2048);
            dbmdmp(&mut ctx);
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
                let v = ctx.system.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  SYSTEM({:4})={:08X}\n", w, v as u32));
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
            ctx.zzzzzz = etch_f77_rt::WordBuf::new(2048);
            dbmdmp(&mut ctx);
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
                let v = ctx.system.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  SYSTEM({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.zzzzzz.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  ZZZZZZ({:4})={:08X}\n", w, v as u32));
                }
            }
        }
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/dbmdmp.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
