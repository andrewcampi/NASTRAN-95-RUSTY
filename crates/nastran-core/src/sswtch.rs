//! Port of `vendor/nastran95/mis/sswtch.f` (`SUBROUTINE SSWTCH`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

/// `DATA RENTER / 4HREEN /` (`0x4E454552`).
pub const RENTER: i32 = etch_f77_rt::a4(b"REEN");

#[allow(unused_mut, unused_variables, unused_assignments, unused_parens, clippy::all)]
fn sswtch_impl(__entry: i32, ctx: &mut crate::commons::Context, nbit: i32, l: &mut i32) {
    let mut i: i32 = 0i32;
    let mut iret: i32 = 0i32;
    let mut nbit2: i32 = 0i32;
    let mut __label: i32 = __entry;
    'dispatch: loop {
        match __label {
            0 => {
                (*l) = 0;
                if iret == 1 {
                    return;
                }
                if nbit > 31 {
                    __label = 10;
                    continue 'dispatch;
                }
                if etch_f77_rt::andf(etch_f77_rt::lshift(1, nbit-1), ctx.system.get_i32(79 + (((1) - 1)))) != 0 {
                    (*l) = 1;
                }
                return;
            }
            10 => {
                nbit2 = nbit - 31;
                if etch_f77_rt::andf(etch_f77_rt::lshift(1, nbit2-1), ctx.system.get_i32(79 + (((2) - 1)))) != 0 {
                    (*l) = 1;
                }
                return;
            }
            3000000 => {
                // =====================
                // PRESSW IS CALLED ONLY BY BGNSYS AND XCSA TO SETUP DIAGNOSTIC BITS
                // FOR A PARTICULAR LINK.
                // BITS  0 THRU 47 ARE USED FOR 48 DIAGNOSTICS
                // BITS 49 THRU 63 ARE RESERVED FOR 15 LINK NOS.
                // NBIT HERE (INPUT) CONTAINS BCD WORD NSXX WHERE XX IS LINK NO.
                iret = 0;
                if nbit == RENTER {
                    return;
                }
                if ctx.system.get_i32(79 + (((3) - 1)))+ctx.system.get_i32(79 + (((2) - 1))) == 0 {
                    iret = 1;
                }
                i = 32 - ctx.xlink.get_i32(2);
                if etch_f77_rt::rshift(ctx.system.get_i32(79 + (((2) - 1))), i) == 0 {
                    __label = 40;
                    continue 'dispatch;
                }
                i = 1;
                let __do_end_59 = ctx.xlink.get_i32(2);
                let __do_step_59 = 1;
                while (__do_step_59 > 0 && i <= __do_end_59) || (__do_step_59 < 0 && i >= __do_end_59) {
                    if nbit == ctx.sem.get_i32(4 + (((i) - 1))) {
                        __label = 30;
                        continue 'dispatch;
                    }
                    i = i + __do_step_59;
                }
                i = 0;
                if nbit == ctx.sem.get_i32(4 + (((16) - 1))) {
                    i = 5;
                }
                if nbit == ctx.sem.get_i32(4 + (((17) - 1))) {
                    i = 8;
                }
                if nbit == ctx.sem.get_i32(4 + (((18) - 1))) {
                    i = 13;
                }
                if nbit == ctx.sem.get_i32(4 + (((19) - 1))) {
                    i = 6;
                }
                if nbit == ctx.sem.get_i32(4 + (((20) - 1))) {
                    i = 2;
                }
                if nbit == ctx.sem.get_i32(4 + (((21) - 1))) {
                    i = 9;
                }
                if nbit == ctx.sem.get_i32(4 + (((22) - 1))) {
                    i = 11;
                }
                if nbit == ctx.sem.get_i32(4 + (((23) - 1))) {
                    i = 15;
                }
                if i != 0 {
                    __label = 30;
                    continue 'dispatch;
                }
                __label = 40;
                continue 'dispatch;
            }
            30 => {
                nbit2 = i + 31 - ctx.xlink.get_i32(2);
                if etch_f77_rt::andf(etch_f77_rt::lshift(1, nbit2), ctx.system.get_i32(79 + (((2) - 1)))) == 0 {
                    iret = 1;
                }
                __label = 40;
            }
            40 => {
                if iret == 0 {
                    { let __idx = 79 + (((1) - 1)); let __val = ctx.system.get_i32(79 + (((3) - 1))); ctx.system.set_i32(__idx, __val); }
                }
                return;
            }
            _ => break,
        }
    }
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_parens, clippy::all)]
/// Port of Fortran `SUBROUTINE SSWTCH`.
pub fn sswtch(ctx: &mut crate::commons::Context, nbit: i32, l: &mut i32) {
    sswtch_impl(0, ctx, nbit, l)
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_parens, clippy::all)]
/// Port of Fortran `ENTRY PRESSW` (inside `SSWTCH`).
pub fn pressw(ctx: &mut crate::commons::Context, nbit: i32, l: &mut i32) {
    sswtch_impl(3000000, ctx, nbit, l)
}

#[cfg(test)]
#[allow(unused_mut)]
mod rusty_parity_tests {
    use super::*;

    #[test]
    fn sswtch_matches_gfortran_oracle_bit_exact() {
        let mut out = String::new();
        // ---- CASE 1 ----
        {
            let mut ctx = crate::commons::Context::new();
            ctx.sem = etch_f77_rt::WordBuf::new(2048);
            ctx.sem.set_i32(1, 2);
            ctx.sem.set_i32(2, 3);
            ctx.sem.set_i32(3, 4);
            ctx.sem.set_i32(4, 1);
            ctx.sem.set_i32(5, 2);
            ctx.sem.set_i32(6, 3);
            ctx.sem.set_i32(7, 4);
            ctx.sem.set_i32(8, 1);
            ctx.sem.set_i32(9, 2);
            ctx.sem.set_i32(10, 3);
            ctx.sem.set_i32(11, 4);
            ctx.sem.set_i32(12, 1);
            ctx.sem.set_i32(13, 2);
            ctx.sem.set_i32(14, 3);
            ctx.sem.set_i32(15, 4);
            ctx.sem.set_i32(16, 1);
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
            ctx.xlink = etch_f77_rt::WordBuf::new(2048);
            ctx.xlink.set_i32(1, 2);
            ctx.xlink.set_i32(2, 3);
            ctx.xlink.set_i32(3, 4);
            ctx.xlink.set_i32(4, 1);
            ctx.xlink.set_i32(5, 2);
            ctx.xlink.set_i32(6, 3);
            ctx.xlink.set_i32(7, 4);
            ctx.xlink.set_i32(8, 1);
            ctx.xlink.set_i32(9, 2);
            ctx.xlink.set_i32(10, 3);
            ctx.xlink.set_i32(11, 4);
            ctx.xlink.set_i32(12, 1);
            ctx.xlink.set_i32(13, 2);
            ctx.xlink.set_i32(14, 3);
            ctx.xlink.set_i32(15, 4);
            ctx.xlink.set_i32(16, 1);
            let mut a_nbit: i32 = 2i32;
            let mut a_l: i32 = 3i32;
            sswtch(&mut ctx, a_nbit, &mut a_l);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 1));
            out.push_str(&format!("       L({:4})={:08X}\n", 1, a_l as u32));
            for w in 1..=2048i32 {
                let v = ctx.sem.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("     SEM({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.system.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  SYSTEM({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.xlink.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("   XLINK({:4})={:08X}\n", w, v as u32));
                }
            }
        }
        // ---- CASE 2 ----
        {
            let mut ctx = crate::commons::Context::new();
            ctx.sem = etch_f77_rt::WordBuf::new(2048);
            ctx.sem.set_i32(1, 1);
            ctx.sem.set_i32(2, 2);
            ctx.sem.set_i32(3, 3);
            ctx.sem.set_i32(4, 4);
            ctx.sem.set_i32(5, 1);
            ctx.sem.set_i32(6, 2);
            ctx.sem.set_i32(7, 3);
            ctx.sem.set_i32(8, 4);
            ctx.sem.set_i32(9, 1);
            ctx.sem.set_i32(10, 2);
            ctx.sem.set_i32(11, 3);
            ctx.sem.set_i32(12, 4);
            ctx.sem.set_i32(13, 1);
            ctx.sem.set_i32(14, 2);
            ctx.sem.set_i32(15, 3);
            ctx.sem.set_i32(16, 4);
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
            ctx.xlink = etch_f77_rt::WordBuf::new(2048);
            ctx.xlink.set_i32(1, 1);
            ctx.xlink.set_i32(2, 2);
            ctx.xlink.set_i32(3, 3);
            ctx.xlink.set_i32(4, 4);
            ctx.xlink.set_i32(5, 1);
            ctx.xlink.set_i32(6, 2);
            ctx.xlink.set_i32(7, 3);
            ctx.xlink.set_i32(8, 4);
            ctx.xlink.set_i32(9, 1);
            ctx.xlink.set_i32(10, 2);
            ctx.xlink.set_i32(11, 3);
            ctx.xlink.set_i32(12, 4);
            ctx.xlink.set_i32(13, 1);
            ctx.xlink.set_i32(14, 2);
            ctx.xlink.set_i32(15, 3);
            ctx.xlink.set_i32(16, 4);
            let mut a_nbit: i32 = 0i32;
            let mut a_l: i32 = 0i32;
            sswtch(&mut ctx, a_nbit, &mut a_l);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 2));
            out.push_str(&format!("       L({:4})={:08X}\n", 1, a_l as u32));
            for w in 1..=2048i32 {
                let v = ctx.sem.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("     SEM({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.system.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  SYSTEM({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.xlink.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("   XLINK({:4})={:08X}\n", w, v as u32));
                }
            }
        }
        // ---- CASE 3 ----
        {
            let mut ctx = crate::commons::Context::new();
            ctx.sem = etch_f77_rt::WordBuf::new(2048);
            ctx.sem.set_i32(1, 4);
            ctx.sem.set_i32(2, 1);
            ctx.sem.set_i32(3, 2);
            ctx.sem.set_i32(4, 3);
            ctx.sem.set_i32(5, 4);
            ctx.sem.set_i32(6, 1);
            ctx.sem.set_i32(7, 2);
            ctx.sem.set_i32(8, 3);
            ctx.sem.set_i32(9, 4);
            ctx.sem.set_i32(10, 1);
            ctx.sem.set_i32(11, 2);
            ctx.sem.set_i32(12, 3);
            ctx.sem.set_i32(13, 4);
            ctx.sem.set_i32(14, 1);
            ctx.sem.set_i32(15, 2);
            ctx.sem.set_i32(16, 3);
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
            ctx.xlink = etch_f77_rt::WordBuf::new(2048);
            ctx.xlink.set_i32(1, 4);
            ctx.xlink.set_i32(2, 1);
            ctx.xlink.set_i32(3, 2);
            ctx.xlink.set_i32(4, 3);
            ctx.xlink.set_i32(5, 4);
            ctx.xlink.set_i32(6, 1);
            ctx.xlink.set_i32(7, 2);
            ctx.xlink.set_i32(8, 3);
            ctx.xlink.set_i32(9, 4);
            ctx.xlink.set_i32(10, 1);
            ctx.xlink.set_i32(11, 2);
            ctx.xlink.set_i32(12, 3);
            ctx.xlink.set_i32(13, 4);
            ctx.xlink.set_i32(14, 1);
            ctx.xlink.set_i32(15, 2);
            ctx.xlink.set_i32(16, 3);
            let mut a_nbit: i32 = -2i32;
            let mut a_l: i32 = -1i32;
            sswtch(&mut ctx, a_nbit, &mut a_l);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 3));
            out.push_str(&format!("       L({:4})={:08X}\n", 1, a_l as u32));
            for w in 1..=2048i32 {
                let v = ctx.sem.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("     SEM({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.system.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  SYSTEM({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.xlink.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("   XLINK({:4})={:08X}\n", w, v as u32));
                }
            }
        }
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/sswtch.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
