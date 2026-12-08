//! Port of `vendor/nastran95/mis/smchlp.f` (`SUBROUTINE SMCHLP`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

#[allow(unused_mut, unused_variables, unused_assignments, unused_parens, clippy::all)]
/// Port of Fortran `SUBROUTINE SMCHLP`.
pub fn smchlp(ctx: &mut crate::commons::Context) {
    {
        let mut __io_args: Vec<etch_f77_rt::FmtArg> = Vec::new();
        etch_f77_rt::push_fmt_arg(&mut __io_args, &(ctx.smcomx.get_i32(1)));
        etch_f77_rt::push_fmt_arg(&mut __io_args, &(ctx.smcomx.get_i32(2)));
        etch_f77_rt::push_fmt_arg(&mut __io_args, &(ctx.smcomx.get_i32(3)));
        etch_f77_rt::push_fmt_arg(&mut __io_args, &(ctx.smcomx.get_i32(4)));
        etch_f77_rt::push_fmt_arg(&mut __io_args, &(ctx.smcomx.get_i32(5)));
        etch_f77_rt::push_fmt_arg(&mut __io_args, &(ctx.smcomx.get_i32(6)));
        etch_f77_rt::push_fmt_arg(&mut __io_args, &(ctx.smcomx.get_i32(7)));
        etch_f77_rt::push_fmt_arg(&mut __io_args, &(ctx.smcomx.get_i32(8)));
        etch_f77_rt::push_fmt_arg(&mut __io_args, &(ctx.smcomx.get_i32(9)));
        etch_f77_rt::push_fmt_arg(&mut __io_args, &(ctx.smcomx.get_i32(10)));
        etch_f77_rt::push_fmt_arg(&mut __io_args, &(ctx.smcomx.get_bool(11)));
        etch_f77_rt::push_fmt_arg(&mut __io_args, &(ctx.smcomx.get_i32(12)));
        etch_f77_rt::push_fmt_arg(&mut __io_args, &(ctx.smcomx.get_i32(14)));
        etch_f77_rt::push_fmt_arg(&mut __io_args, &(ctx.smcomx.get_i32(15)));
        etch_f77_rt::push_fmt_arg(&mut __io_args, &(ctx.smcomx.get_i32(16)));
        etch_f77_rt::push_fmt_arg(&mut __io_args, &(ctx.smcomx.get_i32(17)));
        etch_f77_rt::push_fmt_arg(&mut __io_args, &(ctx.smcomx.get_i32(18)));
        etch_f77_rt::push_fmt_arg(&mut __io_args, &(ctx.smcomx.get_i32(19)));
        etch_f77_rt::push_fmt_arg(&mut __io_args, &(ctx.smcomx.get_i32(20)));
        etch_f77_rt::push_fmt_arg(&mut __io_args, &(ctx.smcomx.get_i32(21)));
        etch_f77_rt::push_fmt_arg(&mut __io_args, &(ctx.smcomx.get_i32(22)));
        etch_f77_rt::push_fmt_arg(&mut __io_args, &(ctx.smcomx.get_i32(23)));
        etch_f77_rt::push_fmt_arg(&mut __io_args, &(ctx.smcomx.get_i32(24)));
        etch_f77_rt::push_fmt_arg(&mut __io_args, &(ctx.smcomx.get_i32(25)));
        etch_f77_rt::push_fmt_arg(&mut __io_args, &(ctx.smcomx.get_i32(26)));
        etch_f77_rt::push_fmt_arg(&mut __io_args, &(ctx.smcomx.get_i32(27)));
        etch_f77_rt::push_fmt_arg(&mut __io_args, &(ctx.smcomx.get_i32(28)));
        etch_f77_rt::push_fmt_arg(&mut __io_args, &(ctx.smcomx.get_i32(29)));
        etch_f77_rt::push_fmt_arg(&mut __io_args, &(ctx.smcomx.get_i32(30)));
        etch_f77_rt::push_fmt_arg(&mut __io_args, &(ctx.smcomx.get_i32(31)));
        etch_f77_rt::push_fmt_arg(&mut __io_args, &(ctx.smcomx.get_i32(32)));
        etch_f77_rt::push_fmt_arg(&mut __io_args, &(ctx.smcomx.get_i32(33)));
        etch_f77_rt::push_fmt_arg(&mut __io_args, &(ctx.smcomx.get_i32(34)));
        etch_f77_rt::push_fmt_arg(&mut __io_args, &(ctx.smcomx.get_i32(35)));
        etch_f77_rt::push_fmt_arg(&mut __io_args, &(ctx.smcomx.get_i32(41)));
        etch_f77_rt::push_fmt_arg(&mut __io_args, &(ctx.smcomx.get_i32(42)));
        etch_f77_rt::push_fmt_arg(&mut __io_args, &(ctx.smcomx.get_i32(43)));
        etch_f77_rt::push_fmt_arg(&mut __io_args, &(ctx.smcomx.get_i32(44)));
        etch_f77_rt::push_fmt_arg(&mut __io_args, &(ctx.smcomx.get_i32(45)));
        etch_f77_rt::push_fmt_arg(&mut __io_args, &(ctx.smcomx.get_i32(46)));
        etch_f77_rt::push_fmt_arg(&mut __io_args, &(ctx.smcomx.get_i32(47)));
        etch_f77_rt::push_fmt_arg(&mut __io_args, &(ctx.smcomx.get_i32(48)));
        etch_f77_rt::push_fmt_arg(&mut __io_args, &(ctx.smcomx.get_i32(50)));
        etch_f77_rt::push_fmt_arg(&mut __io_args, &(ctx.smcomx.get_i32(40)));
        let __unit: i32 = ctx.system.get_i32(2);
        ctx.io.write_formatted(__unit, "//,  ' NCOL   =',I9,' IERROR  =',I9,' IVWRDS =',I9,' MAXNAC =',I9,/,' NSPILL =',I9,' MAXINLOP=',I9,' IDBASE =',I9,' IDBMAX =',I9,/,' IBUF1  =',I9,' IBUF2   =',I9,' OPNSCR =',L9,' IOLOOP =',I9,/,' LASCOL =',I9,' KROW    =',I9,' KROWS  =',I9,' KROWN  =',I9,/,' KRIDX  =',I9,' KRIDXN  =',I9,' JRIDXN =',I9,' JROW   =',I9,/,' JROWS  =',I9,' JROWN   =',I9,' JRIDX  =',I9,' JVIDX  =',I9,/,' IROW1  =',I9,' IROWN   =',I9,' KFRCOL =',I9,' KLSCOL =',I9,/,' KLSROW =',I9,' IOL     =',I9,' IIL    =',I9,' KTYPE  =',I9,/,' ISKIP  =',I9,' INDEXV  =',I9,' KCOL   =',I9,' MAXNCOL=',I9,/,' MEMFRE =',I9,' MEMCOL1 =',I9,' MEMLCK =',I9,' MEMLAS =',I9,/,' MEMCOLN=',I9,' ISPILL  =',I9,' NBANDW =',I9,' NVTERM =',I9   ", &__io_args);
    }
    {
        let mut __io_args: Vec<etch_f77_rt::FmtArg> = Vec::new();
        etch_f77_rt::push_fmt_arg(&mut __io_args, &(ctx.system.get_i32(1)));
        etch_f77_rt::push_fmt_arg(&mut __io_args, &(ctx.system.get_i32(55)));
        let __unit: i32 = ctx.system.get_i32(2);
        ctx.io.write_formatted(__unit, " /,' ISYSBF =',I9,' ISPREC   =',I9 ", &__io_args);
    }
    {
        let mut __io_args: Vec<etch_f77_rt::FmtArg> = Vec::new();
        for __k in 0..15i32 {
            let __el = ctx.smcomx.get_i32(52 + __k);
            etch_f77_rt::push_fmt_arg(&mut __io_args, &__el);
        }
        for __k in 0..15i32 {
            let __el = ctx.smcomx.get_i32(67 + __k);
            etch_f77_rt::push_fmt_arg(&mut __io_args, &__el);
        }
        let __unit: i32 = ctx.system.get_i32(2);
        ctx.io.write_formatted(__unit, "/,' MBLK (INPUT MATRIX STRING BLOCK)=',/,3(5I10,/)      ,/,' MOBLK (OUTPUT MATRIX STRING BLOCK)=',/,3(5I10,/)", &__io_args);
    }
    {
        let mut __io_args: Vec<etch_f77_rt::FmtArg> = Vec::new();
        etch_f77_rt::push_fmt_arg(&mut __io_args, &(ctx.sfact.get_i32(24)));
        etch_f77_rt::push_fmt_arg(&mut __io_args, &(ctx.sfact.get_i32(29)));
        etch_f77_rt::push_fmt_arg(&mut __io_args, &(ctx.sfact.get_f64(31)));
        etch_f77_rt::push_fmt_arg(&mut __io_args, &(ctx.sfact.get_i32(33)));
        etch_f77_rt::push_fmt_arg(&mut __io_args, &(ctx.sfact.get_i32(22)));
        let __unit: i32 = ctx.system.get_i32(2);
        ctx.io.write_formatted(__unit, " /,' LCORE  =',I9,' POWER   =',I9,' MINDD   =',E16.8,/,' CHLSKY =',I9,' ISCR1   =',I9 ", &__io_args);
    }
    {
        let mut __io_args: Vec<etch_f77_rt::FmtArg> = Vec::new();
        for __k in 0..7i32 {
            let __el = ctx.sfact.get_i32(1 + __k);
            etch_f77_rt::push_fmt_arg(&mut __io_args, &__el);
        }
        for __k in 0..7i32 {
            let __el = ctx.sfact.get_i32(8 + __k);
            etch_f77_rt::push_fmt_arg(&mut __io_args, &__el);
        }
        let __unit: i32 = ctx.system.get_i32(2);
        ctx.io.write_formatted(__unit, "'  INPUT MATRIX MCB=',/,7I8, /,    ' OUTPUT MATRIX MCB=',/,7I8 ", &__io_args);
    }
    return;
}

#[cfg(test)]
#[allow(unused_mut)]
mod rusty_parity_tests {
    use super::*;

    #[test]
    fn smchlp_matches_gfortran_oracle_bit_exact() {
        let mut out = String::new();
        // ---- CASE 1 ----
        {
            let mut ctx = crate::commons::Context::new();
            ctx.sfact = etch_f77_rt::WordBuf::new(2048);
            ctx.sfact.set_i32(1, 2);
            ctx.sfact.set_i32(2, 3);
            ctx.sfact.set_i32(3, 4);
            ctx.sfact.set_i32(4, 1);
            ctx.sfact.set_i32(5, 2);
            ctx.sfact.set_i32(6, 3);
            ctx.sfact.set_i32(7, 4);
            ctx.sfact.set_i32(8, 1);
            ctx.sfact.set_i32(9, 2);
            ctx.sfact.set_i32(10, 3);
            ctx.sfact.set_i32(11, 4);
            ctx.sfact.set_i32(12, 1);
            ctx.sfact.set_i32(13, 2);
            ctx.sfact.set_i32(14, 3);
            ctx.sfact.set_i32(15, 4);
            ctx.sfact.set_i32(16, 1);
            ctx.smcomx = etch_f77_rt::WordBuf::new(2048);
            ctx.smcomx.set_i32(1, 2);
            ctx.smcomx.set_i32(2, 3);
            ctx.smcomx.set_i32(3, 4);
            ctx.smcomx.set_i32(4, 1);
            ctx.smcomx.set_i32(5, 2);
            ctx.smcomx.set_i32(6, 3);
            ctx.smcomx.set_i32(7, 4);
            ctx.smcomx.set_i32(8, 1);
            ctx.smcomx.set_i32(9, 2);
            ctx.smcomx.set_i32(10, 3);
            ctx.smcomx.set_i32(11, 4);
            ctx.smcomx.set_i32(12, 1);
            ctx.smcomx.set_i32(13, 2);
            ctx.smcomx.set_i32(14, 3);
            ctx.smcomx.set_i32(15, 4);
            ctx.smcomx.set_i32(16, 1);
            ctx.smcomy = etch_f77_rt::WordBuf::new(2048);
            ctx.smcomy.set_i32(1, 2);
            ctx.smcomy.set_i32(2, 3);
            ctx.smcomy.set_i32(3, 4);
            ctx.smcomy.set_i32(4, 1);
            ctx.smcomy.set_i32(5, 2);
            ctx.smcomy.set_i32(6, 3);
            ctx.smcomy.set_i32(7, 4);
            ctx.smcomy.set_i32(8, 1);
            ctx.smcomy.set_i32(9, 2);
            ctx.smcomy.set_i32(10, 3);
            ctx.smcomy.set_i32(11, 4);
            ctx.smcomy.set_i32(12, 1);
            ctx.smcomy.set_i32(13, 2);
            ctx.smcomy.set_i32(14, 3);
            ctx.smcomy.set_i32(15, 4);
            ctx.smcomy.set_i32(16, 1);
            ctx.sturmx = etch_f77_rt::WordBuf::new(2048);
            ctx.sturmx.set_i32(1, 2);
            ctx.sturmx.set_i32(2, 3);
            ctx.sturmx.set_i32(3, 4);
            ctx.sturmx.set_i32(4, 1);
            ctx.sturmx.set_i32(5, 2);
            ctx.sturmx.set_i32(6, 3);
            ctx.sturmx.set_i32(7, 4);
            ctx.sturmx.set_i32(8, 1);
            ctx.sturmx.set_i32(9, 2);
            ctx.sturmx.set_i32(10, 3);
            ctx.sturmx.set_i32(11, 4);
            ctx.sturmx.set_i32(12, 1);
            ctx.sturmx.set_i32(13, 2);
            ctx.sturmx.set_i32(14, 3);
            ctx.sturmx.set_i32(15, 4);
            ctx.sturmx.set_i32(16, 1);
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
            smchlp(&mut ctx);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 1));
            for w in 1..=2048i32 {
                let v = ctx.sfact.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("   SFACT({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.smcomx.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  SMCOMX({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.smcomy.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  SMCOMY({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.sturmx.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  STURMX({:4})={:08X}\n", w, v as u32));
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
            ctx.sfact = etch_f77_rt::WordBuf::new(2048);
            ctx.sfact.set_i32(1, 1);
            ctx.sfact.set_i32(2, 2);
            ctx.sfact.set_i32(3, 3);
            ctx.sfact.set_i32(4, 4);
            ctx.sfact.set_i32(5, 1);
            ctx.sfact.set_i32(6, 2);
            ctx.sfact.set_i32(7, 3);
            ctx.sfact.set_i32(8, 4);
            ctx.sfact.set_i32(9, 1);
            ctx.sfact.set_i32(10, 2);
            ctx.sfact.set_i32(11, 3);
            ctx.sfact.set_i32(12, 4);
            ctx.sfact.set_i32(13, 1);
            ctx.sfact.set_i32(14, 2);
            ctx.sfact.set_i32(15, 3);
            ctx.sfact.set_i32(16, 4);
            ctx.smcomx = etch_f77_rt::WordBuf::new(2048);
            ctx.smcomx.set_i32(1, 1);
            ctx.smcomx.set_i32(2, 2);
            ctx.smcomx.set_i32(3, 3);
            ctx.smcomx.set_i32(4, 4);
            ctx.smcomx.set_i32(5, 1);
            ctx.smcomx.set_i32(6, 2);
            ctx.smcomx.set_i32(7, 3);
            ctx.smcomx.set_i32(8, 4);
            ctx.smcomx.set_i32(9, 1);
            ctx.smcomx.set_i32(10, 2);
            ctx.smcomx.set_i32(11, 3);
            ctx.smcomx.set_i32(12, 4);
            ctx.smcomx.set_i32(13, 1);
            ctx.smcomx.set_i32(14, 2);
            ctx.smcomx.set_i32(15, 3);
            ctx.smcomx.set_i32(16, 4);
            ctx.smcomy = etch_f77_rt::WordBuf::new(2048);
            ctx.smcomy.set_i32(1, 1);
            ctx.smcomy.set_i32(2, 2);
            ctx.smcomy.set_i32(3, 3);
            ctx.smcomy.set_i32(4, 4);
            ctx.smcomy.set_i32(5, 1);
            ctx.smcomy.set_i32(6, 2);
            ctx.smcomy.set_i32(7, 3);
            ctx.smcomy.set_i32(8, 4);
            ctx.smcomy.set_i32(9, 1);
            ctx.smcomy.set_i32(10, 2);
            ctx.smcomy.set_i32(11, 3);
            ctx.smcomy.set_i32(12, 4);
            ctx.smcomy.set_i32(13, 1);
            ctx.smcomy.set_i32(14, 2);
            ctx.smcomy.set_i32(15, 3);
            ctx.smcomy.set_i32(16, 4);
            ctx.sturmx = etch_f77_rt::WordBuf::new(2048);
            ctx.sturmx.set_i32(1, 1);
            ctx.sturmx.set_i32(2, 2);
            ctx.sturmx.set_i32(3, 3);
            ctx.sturmx.set_i32(4, 4);
            ctx.sturmx.set_i32(5, 1);
            ctx.sturmx.set_i32(6, 2);
            ctx.sturmx.set_i32(7, 3);
            ctx.sturmx.set_i32(8, 4);
            ctx.sturmx.set_i32(9, 1);
            ctx.sturmx.set_i32(10, 2);
            ctx.sturmx.set_i32(11, 3);
            ctx.sturmx.set_i32(12, 4);
            ctx.sturmx.set_i32(13, 1);
            ctx.sturmx.set_i32(14, 2);
            ctx.sturmx.set_i32(15, 3);
            ctx.sturmx.set_i32(16, 4);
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
            smchlp(&mut ctx);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 2));
            for w in 1..=2048i32 {
                let v = ctx.sfact.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("   SFACT({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.smcomx.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  SMCOMX({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.smcomy.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  SMCOMY({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.sturmx.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  STURMX({:4})={:08X}\n", w, v as u32));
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
            ctx.sfact = etch_f77_rt::WordBuf::new(2048);
            ctx.sfact.set_i32(1, 4);
            ctx.sfact.set_i32(2, 1);
            ctx.sfact.set_i32(3, 2);
            ctx.sfact.set_i32(4, 3);
            ctx.sfact.set_i32(5, 4);
            ctx.sfact.set_i32(6, 1);
            ctx.sfact.set_i32(7, 2);
            ctx.sfact.set_i32(8, 3);
            ctx.sfact.set_i32(9, 4);
            ctx.sfact.set_i32(10, 1);
            ctx.sfact.set_i32(11, 2);
            ctx.sfact.set_i32(12, 3);
            ctx.sfact.set_i32(13, 4);
            ctx.sfact.set_i32(14, 1);
            ctx.sfact.set_i32(15, 2);
            ctx.sfact.set_i32(16, 3);
            ctx.smcomx = etch_f77_rt::WordBuf::new(2048);
            ctx.smcomx.set_i32(1, 4);
            ctx.smcomx.set_i32(2, 1);
            ctx.smcomx.set_i32(3, 2);
            ctx.smcomx.set_i32(4, 3);
            ctx.smcomx.set_i32(5, 4);
            ctx.smcomx.set_i32(6, 1);
            ctx.smcomx.set_i32(7, 2);
            ctx.smcomx.set_i32(8, 3);
            ctx.smcomx.set_i32(9, 4);
            ctx.smcomx.set_i32(10, 1);
            ctx.smcomx.set_i32(11, 2);
            ctx.smcomx.set_i32(12, 3);
            ctx.smcomx.set_i32(13, 4);
            ctx.smcomx.set_i32(14, 1);
            ctx.smcomx.set_i32(15, 2);
            ctx.smcomx.set_i32(16, 3);
            ctx.smcomy = etch_f77_rt::WordBuf::new(2048);
            ctx.smcomy.set_i32(1, 4);
            ctx.smcomy.set_i32(2, 1);
            ctx.smcomy.set_i32(3, 2);
            ctx.smcomy.set_i32(4, 3);
            ctx.smcomy.set_i32(5, 4);
            ctx.smcomy.set_i32(6, 1);
            ctx.smcomy.set_i32(7, 2);
            ctx.smcomy.set_i32(8, 3);
            ctx.smcomy.set_i32(9, 4);
            ctx.smcomy.set_i32(10, 1);
            ctx.smcomy.set_i32(11, 2);
            ctx.smcomy.set_i32(12, 3);
            ctx.smcomy.set_i32(13, 4);
            ctx.smcomy.set_i32(14, 1);
            ctx.smcomy.set_i32(15, 2);
            ctx.smcomy.set_i32(16, 3);
            ctx.sturmx = etch_f77_rt::WordBuf::new(2048);
            ctx.sturmx.set_i32(1, 4);
            ctx.sturmx.set_i32(2, 1);
            ctx.sturmx.set_i32(3, 2);
            ctx.sturmx.set_i32(4, 3);
            ctx.sturmx.set_i32(5, 4);
            ctx.sturmx.set_i32(6, 1);
            ctx.sturmx.set_i32(7, 2);
            ctx.sturmx.set_i32(8, 3);
            ctx.sturmx.set_i32(9, 4);
            ctx.sturmx.set_i32(10, 1);
            ctx.sturmx.set_i32(11, 2);
            ctx.sturmx.set_i32(12, 3);
            ctx.sturmx.set_i32(13, 4);
            ctx.sturmx.set_i32(14, 1);
            ctx.sturmx.set_i32(15, 2);
            ctx.sturmx.set_i32(16, 3);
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
            smchlp(&mut ctx);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 3));
            for w in 1..=2048i32 {
                let v = ctx.sfact.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("   SFACT({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.smcomx.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  SMCOMX({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.smcomy.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  SMCOMY({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.sturmx.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  STURMX({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.system.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  SYSTEM({:4})={:08X}\n", w, v as u32));
                }
            }
        }
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/smchlp.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
