//! Port of `vendor/nastran95/mds/dsmsg1.f` (`SUBROUTINE DSMSG1`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

#[allow(unused_mut, unused_variables, unused_assignments, unused_parens, clippy::all)]
/// Port of Fortran `SUBROUTINE DSMSG1`.
pub fn dsmsg1(ctx: &mut crate::commons::Context, block: &[i32]) {
    {
        let mut __io_args: Vec<etch_f77_rt::FmtArg> = Vec::new();
        let __unit: i32 = ctx.system.get_i32(2);
        ctx.io.write_formatted(__unit, "' *** ERROR OCCURRED IN PAKUNPK I/O SUBSYSTEM ***'", &__io_args);
    }
    {
        let mut __io_args: Vec<etch_f77_rt::FmtArg> = Vec::new();
        let __unit: i32 = ctx.system.get_i32(2);
        ctx.io.write_formatted(__unit, "' CONTENTS OF THE STRING CONTROL BLOCK'", &__io_args);
    }
    {
        let mut __io_args: Vec<etch_f77_rt::FmtArg> = Vec::new();
        for __el in block.iter().take(15) {
            etch_f77_rt::push_fmt_arg(&mut __io_args, __el);
        }
        let __unit: i32 = ctx.system.get_i32(2);
        ctx.io.write_formatted(__unit, "10(5(1X,Z8),/)", &__io_args);
    }
    {
        let mut __io_args: Vec<etch_f77_rt::FmtArg> = Vec::new();
        let __unit: i32 = ctx.system.get_i32(2);
        ctx.io.write_formatted(__unit, "' CONTENTS OF /ZBLPKX/'", &__io_args);
    }
    {
        let mut __io_args: Vec<etch_f77_rt::FmtArg> = Vec::new();
        for __k in 0..4i32 {
            let __el = ctx.zblpkx.get_f32(1 + __k);
            etch_f77_rt::push_fmt_arg(&mut __io_args, &__el);
        }
        etch_f77_rt::push_fmt_arg(&mut __io_args, &(ctx.zblpkx.get_i32(5)));
        let __unit: i32 = ctx.system.get_i32(2);
        ctx.io.write_formatted(__unit, "10(5(1X,Z8),/)", &__io_args);
    }
    {
        let mut __io_args: Vec<etch_f77_rt::FmtArg> = Vec::new();
        let __unit: i32 = ctx.system.get_i32(2);
        ctx.io.write_formatted(__unit, "' CONTENTS OF /ZNTPKX/'", &__io_args);
    }
    {
        let mut __io_args: Vec<etch_f77_rt::FmtArg> = Vec::new();
        for __k in 0..4i32 {
            let __el = ctx.zntpkx.get_f32(1 + __k);
            etch_f77_rt::push_fmt_arg(&mut __io_args, &__el);
        }
        etch_f77_rt::push_fmt_arg(&mut __io_args, &(ctx.zntpkx.get_i32(5)));
        etch_f77_rt::push_fmt_arg(&mut __io_args, &(ctx.zntpkx.get_i32(6)));
        etch_f77_rt::push_fmt_arg(&mut __io_args, &(ctx.zntpkx.get_i32(7)));
        let __unit: i32 = ctx.system.get_i32(2);
        ctx.io.write_formatted(__unit, "10(5(1X,Z8),/)", &__io_args);
    }
    {
        let mut __io_args: Vec<etch_f77_rt::FmtArg> = Vec::new();
        let __unit: i32 = ctx.system.get_i32(2);
        ctx.io.write_formatted(__unit, "' CONTENTS OF /PACKX/ '", &__io_args);
    }
    {
        let mut __io_args: Vec<etch_f77_rt::FmtArg> = Vec::new();
        etch_f77_rt::push_fmt_arg(&mut __io_args, &(ctx.packx.get_i32(1)));
        etch_f77_rt::push_fmt_arg(&mut __io_args, &(ctx.packx.get_i32(2)));
        etch_f77_rt::push_fmt_arg(&mut __io_args, &(ctx.packx.get_i32(3)));
        etch_f77_rt::push_fmt_arg(&mut __io_args, &(ctx.packx.get_i32(4)));
        etch_f77_rt::push_fmt_arg(&mut __io_args, &(ctx.packx.get_i32(5)));
        let __unit: i32 = ctx.system.get_i32(2);
        ctx.io.write_formatted(__unit, "10(5(1X,Z8),/)", &__io_args);
    }
    {
        let mut __io_args: Vec<etch_f77_rt::FmtArg> = Vec::new();
        let __unit: i32 = ctx.system.get_i32(2);
        ctx.io.write_formatted(__unit, "' CONTENTS OF /UNPAKX/'", &__io_args);
    }
    {
        let mut __io_args: Vec<etch_f77_rt::FmtArg> = Vec::new();
        etch_f77_rt::push_fmt_arg(&mut __io_args, &(ctx.unpakx.get_i32(1)));
        etch_f77_rt::push_fmt_arg(&mut __io_args, &(ctx.unpakx.get_i32(2)));
        etch_f77_rt::push_fmt_arg(&mut __io_args, &(ctx.unpakx.get_i32(3)));
        etch_f77_rt::push_fmt_arg(&mut __io_args, &(ctx.unpakx.get_i32(4)));
        let __unit: i32 = ctx.system.get_i32(2);
        ctx.io.write_formatted(__unit, "10(5(1X,Z8),/)", &__io_args);
    }
    return;
}

#[cfg(test)]
#[allow(unused_mut)]
mod rusty_parity_tests {
    use super::*;

    #[test]
    fn dsmsg1_matches_gfortran_oracle_bit_exact() {
        let mut out = String::new();
        // ---- CASE 1 ----
        {
            let mut ctx = crate::commons::Context::new();
            ctx.packx = etch_f77_rt::WordBuf::new(2048);
            ctx.packx.set_i32(1, 2);
            ctx.packx.set_i32(2, 3);
            ctx.packx.set_i32(3, 4);
            ctx.packx.set_i32(4, 1);
            ctx.packx.set_i32(5, 2);
            ctx.packx.set_i32(6, 3);
            ctx.packx.set_i32(7, 4);
            ctx.packx.set_i32(8, 1);
            ctx.packx.set_i32(9, 2);
            ctx.packx.set_i32(10, 3);
            ctx.packx.set_i32(11, 4);
            ctx.packx.set_i32(12, 1);
            ctx.packx.set_i32(13, 2);
            ctx.packx.set_i32(14, 3);
            ctx.packx.set_i32(15, 4);
            ctx.packx.set_i32(16, 1);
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
            ctx.unpakx = etch_f77_rt::WordBuf::new(2048);
            ctx.unpakx.set_i32(1, 2);
            ctx.unpakx.set_i32(2, 3);
            ctx.unpakx.set_i32(3, 4);
            ctx.unpakx.set_i32(4, 1);
            ctx.unpakx.set_i32(5, 2);
            ctx.unpakx.set_i32(6, 3);
            ctx.unpakx.set_i32(7, 4);
            ctx.unpakx.set_i32(8, 1);
            ctx.unpakx.set_i32(9, 2);
            ctx.unpakx.set_i32(10, 3);
            ctx.unpakx.set_i32(11, 4);
            ctx.unpakx.set_i32(12, 1);
            ctx.unpakx.set_i32(13, 2);
            ctx.unpakx.set_i32(14, 3);
            ctx.unpakx.set_i32(15, 4);
            ctx.unpakx.set_i32(16, 1);
            ctx.zblpkx = etch_f77_rt::WordBuf::new(2048);
            ctx.zblpkx.set_i32(1, 2);
            ctx.zblpkx.set_i32(2, 3);
            ctx.zblpkx.set_i32(3, 4);
            ctx.zblpkx.set_i32(4, 1);
            ctx.zblpkx.set_i32(5, 2);
            ctx.zblpkx.set_i32(6, 3);
            ctx.zblpkx.set_i32(7, 4);
            ctx.zblpkx.set_i32(8, 1);
            ctx.zblpkx.set_i32(9, 2);
            ctx.zblpkx.set_i32(10, 3);
            ctx.zblpkx.set_i32(11, 4);
            ctx.zblpkx.set_i32(12, 1);
            ctx.zblpkx.set_i32(13, 2);
            ctx.zblpkx.set_i32(14, 3);
            ctx.zblpkx.set_i32(15, 4);
            ctx.zblpkx.set_i32(16, 1);
            ctx.zntpkx = etch_f77_rt::WordBuf::new(2048);
            ctx.zntpkx.set_i32(1, 2);
            ctx.zntpkx.set_i32(2, 3);
            ctx.zntpkx.set_i32(3, 4);
            ctx.zntpkx.set_i32(4, 1);
            ctx.zntpkx.set_i32(5, 2);
            ctx.zntpkx.set_i32(6, 3);
            ctx.zntpkx.set_i32(7, 4);
            ctx.zntpkx.set_i32(8, 1);
            ctx.zntpkx.set_i32(9, 2);
            ctx.zntpkx.set_i32(10, 3);
            ctx.zntpkx.set_i32(11, 4);
            ctx.zntpkx.set_i32(12, 1);
            ctx.zntpkx.set_i32(13, 2);
            ctx.zntpkx.set_i32(14, 3);
            ctx.zntpkx.set_i32(15, 4);
            ctx.zntpkx.set_i32(16, 1);
            let mut a_block: Vec<i32> = vec![0i32; 2048];
            a_block[0] = 1i32;
            a_block[1] = 2i32;
            a_block[2] = 3i32;
            a_block[3] = 4i32;
            a_block[4] = 1i32;
            a_block[5] = 2i32;
            a_block[6] = 3i32;
            a_block[7] = 4i32;
            a_block[8] = 1i32;
            a_block[9] = 2i32;
            a_block[10] = 3i32;
            a_block[11] = 4i32;
            a_block[12] = 1i32;
            a_block[13] = 2i32;
            a_block[14] = 3i32;
            a_block[15] = 4i32;
            a_block[16] = 1i32;
            a_block[17] = 2i32;
            a_block[18] = 3i32;
            a_block[19] = 4i32;
            a_block[20] = 1i32;
            a_block[21] = 2i32;
            a_block[22] = 3i32;
            a_block[23] = 4i32;
            a_block[24] = 1i32;
            a_block[25] = 2i32;
            a_block[26] = 3i32;
            a_block[27] = 4i32;
            a_block[28] = 1i32;
            a_block[29] = 2i32;
            a_block[30] = 3i32;
            a_block[31] = 4i32;
            dsmsg1(&mut ctx, &a_block);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 1));
            for w in 1..=2048i32 {
                let v = ctx.packx.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("   PACKX({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.system.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  SYSTEM({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.unpakx.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  UNPAKX({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.zblpkx.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  ZBLPKX({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.zntpkx.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  ZNTPKX({:4})={:08X}\n", w, v as u32));
                }
            }
        }
        // ---- CASE 2 ----
        {
            let mut ctx = crate::commons::Context::new();
            ctx.packx = etch_f77_rt::WordBuf::new(2048);
            ctx.packx.set_i32(1, 1);
            ctx.packx.set_i32(2, 2);
            ctx.packx.set_i32(3, 3);
            ctx.packx.set_i32(4, 4);
            ctx.packx.set_i32(5, 1);
            ctx.packx.set_i32(6, 2);
            ctx.packx.set_i32(7, 3);
            ctx.packx.set_i32(8, 4);
            ctx.packx.set_i32(9, 1);
            ctx.packx.set_i32(10, 2);
            ctx.packx.set_i32(11, 3);
            ctx.packx.set_i32(12, 4);
            ctx.packx.set_i32(13, 1);
            ctx.packx.set_i32(14, 2);
            ctx.packx.set_i32(15, 3);
            ctx.packx.set_i32(16, 4);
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
            ctx.unpakx = etch_f77_rt::WordBuf::new(2048);
            ctx.unpakx.set_i32(1, 1);
            ctx.unpakx.set_i32(2, 2);
            ctx.unpakx.set_i32(3, 3);
            ctx.unpakx.set_i32(4, 4);
            ctx.unpakx.set_i32(5, 1);
            ctx.unpakx.set_i32(6, 2);
            ctx.unpakx.set_i32(7, 3);
            ctx.unpakx.set_i32(8, 4);
            ctx.unpakx.set_i32(9, 1);
            ctx.unpakx.set_i32(10, 2);
            ctx.unpakx.set_i32(11, 3);
            ctx.unpakx.set_i32(12, 4);
            ctx.unpakx.set_i32(13, 1);
            ctx.unpakx.set_i32(14, 2);
            ctx.unpakx.set_i32(15, 3);
            ctx.unpakx.set_i32(16, 4);
            ctx.zblpkx = etch_f77_rt::WordBuf::new(2048);
            ctx.zblpkx.set_i32(1, 1);
            ctx.zblpkx.set_i32(2, 2);
            ctx.zblpkx.set_i32(3, 3);
            ctx.zblpkx.set_i32(4, 4);
            ctx.zblpkx.set_i32(5, 1);
            ctx.zblpkx.set_i32(6, 2);
            ctx.zblpkx.set_i32(7, 3);
            ctx.zblpkx.set_i32(8, 4);
            ctx.zblpkx.set_i32(9, 1);
            ctx.zblpkx.set_i32(10, 2);
            ctx.zblpkx.set_i32(11, 3);
            ctx.zblpkx.set_i32(12, 4);
            ctx.zblpkx.set_i32(13, 1);
            ctx.zblpkx.set_i32(14, 2);
            ctx.zblpkx.set_i32(15, 3);
            ctx.zblpkx.set_i32(16, 4);
            ctx.zntpkx = etch_f77_rt::WordBuf::new(2048);
            ctx.zntpkx.set_i32(1, 1);
            ctx.zntpkx.set_i32(2, 2);
            ctx.zntpkx.set_i32(3, 3);
            ctx.zntpkx.set_i32(4, 4);
            ctx.zntpkx.set_i32(5, 1);
            ctx.zntpkx.set_i32(6, 2);
            ctx.zntpkx.set_i32(7, 3);
            ctx.zntpkx.set_i32(8, 4);
            ctx.zntpkx.set_i32(9, 1);
            ctx.zntpkx.set_i32(10, 2);
            ctx.zntpkx.set_i32(11, 3);
            ctx.zntpkx.set_i32(12, 4);
            ctx.zntpkx.set_i32(13, 1);
            ctx.zntpkx.set_i32(14, 2);
            ctx.zntpkx.set_i32(15, 3);
            ctx.zntpkx.set_i32(16, 4);
            let mut a_block: Vec<i32> = vec![0i32; 2048];
            a_block[0] = 4i32;
            a_block[1] = 1i32;
            a_block[2] = 2i32;
            a_block[3] = 3i32;
            a_block[4] = 4i32;
            a_block[5] = 1i32;
            a_block[6] = 2i32;
            a_block[7] = 3i32;
            a_block[8] = 4i32;
            a_block[9] = 1i32;
            a_block[10] = 2i32;
            a_block[11] = 3i32;
            a_block[12] = 4i32;
            a_block[13] = 1i32;
            a_block[14] = 2i32;
            a_block[15] = 3i32;
            a_block[16] = 4i32;
            a_block[17] = 1i32;
            a_block[18] = 2i32;
            a_block[19] = 3i32;
            a_block[20] = 4i32;
            a_block[21] = 1i32;
            a_block[22] = 2i32;
            a_block[23] = 3i32;
            a_block[24] = 4i32;
            a_block[25] = 1i32;
            a_block[26] = 2i32;
            a_block[27] = 3i32;
            a_block[28] = 4i32;
            a_block[29] = 1i32;
            a_block[30] = 2i32;
            a_block[31] = 3i32;
            dsmsg1(&mut ctx, &a_block);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 2));
            for w in 1..=2048i32 {
                let v = ctx.packx.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("   PACKX({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.system.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  SYSTEM({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.unpakx.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  UNPAKX({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.zblpkx.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  ZBLPKX({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.zntpkx.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  ZNTPKX({:4})={:08X}\n", w, v as u32));
                }
            }
        }
        // ---- CASE 3 ----
        {
            let mut ctx = crate::commons::Context::new();
            ctx.packx = etch_f77_rt::WordBuf::new(2048);
            ctx.packx.set_i32(1, 4);
            ctx.packx.set_i32(2, 1);
            ctx.packx.set_i32(3, 2);
            ctx.packx.set_i32(4, 3);
            ctx.packx.set_i32(5, 4);
            ctx.packx.set_i32(6, 1);
            ctx.packx.set_i32(7, 2);
            ctx.packx.set_i32(8, 3);
            ctx.packx.set_i32(9, 4);
            ctx.packx.set_i32(10, 1);
            ctx.packx.set_i32(11, 2);
            ctx.packx.set_i32(12, 3);
            ctx.packx.set_i32(13, 4);
            ctx.packx.set_i32(14, 1);
            ctx.packx.set_i32(15, 2);
            ctx.packx.set_i32(16, 3);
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
            ctx.unpakx = etch_f77_rt::WordBuf::new(2048);
            ctx.unpakx.set_i32(1, 4);
            ctx.unpakx.set_i32(2, 1);
            ctx.unpakx.set_i32(3, 2);
            ctx.unpakx.set_i32(4, 3);
            ctx.unpakx.set_i32(5, 4);
            ctx.unpakx.set_i32(6, 1);
            ctx.unpakx.set_i32(7, 2);
            ctx.unpakx.set_i32(8, 3);
            ctx.unpakx.set_i32(9, 4);
            ctx.unpakx.set_i32(10, 1);
            ctx.unpakx.set_i32(11, 2);
            ctx.unpakx.set_i32(12, 3);
            ctx.unpakx.set_i32(13, 4);
            ctx.unpakx.set_i32(14, 1);
            ctx.unpakx.set_i32(15, 2);
            ctx.unpakx.set_i32(16, 3);
            ctx.zblpkx = etch_f77_rt::WordBuf::new(2048);
            ctx.zblpkx.set_i32(1, 4);
            ctx.zblpkx.set_i32(2, 1);
            ctx.zblpkx.set_i32(3, 2);
            ctx.zblpkx.set_i32(4, 3);
            ctx.zblpkx.set_i32(5, 4);
            ctx.zblpkx.set_i32(6, 1);
            ctx.zblpkx.set_i32(7, 2);
            ctx.zblpkx.set_i32(8, 3);
            ctx.zblpkx.set_i32(9, 4);
            ctx.zblpkx.set_i32(10, 1);
            ctx.zblpkx.set_i32(11, 2);
            ctx.zblpkx.set_i32(12, 3);
            ctx.zblpkx.set_i32(13, 4);
            ctx.zblpkx.set_i32(14, 1);
            ctx.zblpkx.set_i32(15, 2);
            ctx.zblpkx.set_i32(16, 3);
            ctx.zntpkx = etch_f77_rt::WordBuf::new(2048);
            ctx.zntpkx.set_i32(1, 4);
            ctx.zntpkx.set_i32(2, 1);
            ctx.zntpkx.set_i32(3, 2);
            ctx.zntpkx.set_i32(4, 3);
            ctx.zntpkx.set_i32(5, 4);
            ctx.zntpkx.set_i32(6, 1);
            ctx.zntpkx.set_i32(7, 2);
            ctx.zntpkx.set_i32(8, 3);
            ctx.zntpkx.set_i32(9, 4);
            ctx.zntpkx.set_i32(10, 1);
            ctx.zntpkx.set_i32(11, 2);
            ctx.zntpkx.set_i32(12, 3);
            ctx.zntpkx.set_i32(13, 4);
            ctx.zntpkx.set_i32(14, 1);
            ctx.zntpkx.set_i32(15, 2);
            ctx.zntpkx.set_i32(16, 3);
            let mut a_block: Vec<i32> = vec![0i32; 2048];
            a_block[0] = 3i32;
            a_block[1] = 4i32;
            a_block[2] = 1i32;
            a_block[3] = 2i32;
            a_block[4] = 3i32;
            a_block[5] = 4i32;
            a_block[6] = 1i32;
            a_block[7] = 2i32;
            a_block[8] = 3i32;
            a_block[9] = 4i32;
            a_block[10] = 1i32;
            a_block[11] = 2i32;
            a_block[12] = 3i32;
            a_block[13] = 4i32;
            a_block[14] = 1i32;
            a_block[15] = 2i32;
            a_block[16] = 3i32;
            a_block[17] = 4i32;
            a_block[18] = 1i32;
            a_block[19] = 2i32;
            a_block[20] = 3i32;
            a_block[21] = 4i32;
            a_block[22] = 1i32;
            a_block[23] = 2i32;
            a_block[24] = 3i32;
            a_block[25] = 4i32;
            a_block[26] = 1i32;
            a_block[27] = 2i32;
            a_block[28] = 3i32;
            a_block[29] = 4i32;
            a_block[30] = 1i32;
            a_block[31] = 2i32;
            dsmsg1(&mut ctx, &a_block);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 3));
            for w in 1..=2048i32 {
                let v = ctx.packx.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("   PACKX({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.system.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  SYSTEM({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.unpakx.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  UNPAKX({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.zblpkx.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  ZBLPKX({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.zntpkx.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  ZNTPKX({:4})={:08X}\n", w, v as u32));
                }
            }
        }
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/dsmsg1.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
