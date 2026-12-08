//! Port of `vendor/nastran95/mds/errtrc.f` (`SUBROUTINE ERRTRC`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

#[allow(unused_mut, unused_variables, unused_assignments, unused_parens, clippy::all)]
/// Port of Fortran `SUBROUTINE ERRTRC`.
pub fn errtrc(ctx: &mut crate::commons::Context, name: &etch_f77_rt::FStr, ival: i32) {
    {
        let mut __io_args: Vec<etch_f77_rt::FmtArg> = Vec::new();
        etch_f77_rt::push_fmt_arg(&mut __io_args, &(etch_f77_rt::FStr::from_literal(" ERRTRC CALLED")));
        let __unit: i32 = ctx.system.get_i32(2);
        ctx.io.write_list(__unit, &__io_args);
    }
    {
        let mut __io_args: Vec<etch_f77_rt::FmtArg> = Vec::new();
        etch_f77_rt::push_fmt_arg(&mut __io_args, &(etch_f77_rt::FStr::from_literal(" NAME=")));
        etch_f77_rt::push_fmt_arg(&mut __io_args, &(name));
        let __unit: i32 = ctx.system.get_i32(2);
        ctx.io.write_list(__unit, &__io_args);
    }
    {
        let mut __io_args: Vec<etch_f77_rt::FmtArg> = Vec::new();
        etch_f77_rt::push_fmt_arg(&mut __io_args, &(etch_f77_rt::FStr::from_literal(" IVAL=")));
        etch_f77_rt::push_fmt_arg(&mut __io_args, &(ival));
        let __unit: i32 = ctx.system.get_i32(2);
        ctx.io.write_list(__unit, &__io_args);
    }
    return;
}

#[cfg(test)]
#[allow(unused_mut)]
mod rusty_parity_tests {
    use super::*;

    #[test]
    fn errtrc_matches_gfortran_oracle_bit_exact() {
        let mut out = String::new();
        // ---- CASE 1 ----
        {
            let mut ctx = crate::commons::Context::new();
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
            let mut a_name: etch_f77_rt::FStr = etch_f77_rt::FStr::from_str(16, "AB10XYZW1234MNOP");
            let mut a_ival: i32 = 2i32;
            errtrc(&mut ctx, &a_name, a_ival);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 1));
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
            let mut a_name: etch_f77_rt::FStr = etch_f77_rt::FStr::from_str(16, "AB20XYZW1234MNOP");
            let mut a_ival: i32 = 0i32;
            errtrc(&mut ctx, &a_name, a_ival);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 2));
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
            let mut a_name: etch_f77_rt::FStr = etch_f77_rt::FStr::from_str(16, "AB30XYZW1234MNOP");
            let mut a_ival: i32 = -3i32;
            errtrc(&mut ctx, &a_name, a_ival);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 3));
            for w in 1..=2048i32 {
                let v = ctx.system.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  SYSTEM({:4})={:08X}\n", w, v as u32));
                }
            }
        }
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/errtrc.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
