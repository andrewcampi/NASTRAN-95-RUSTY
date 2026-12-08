//! Port of `vendor/nastran95/mis/itcode.f` (`FUNCTION ITCODE`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

#[allow(unused_mut, unused_variables, unused_assignments, unused_parens, clippy::all)]
/// Port of Fortran `FUNCTION ITCODE`.
pub fn itcode(ctx: &mut crate::commons::Context, itemx: i32) -> i32 {
    let mut itcode: i32 = 0i32;
    let mut i: i32 = 0i32;
    let mut __label: i32 = 0;
    'dispatch: loop {
        match __label {
            0 => {
                i = 1;
                let __do_end_10 = ctx.itemdt.get_i32(1);
                let __do_step_10 = 1;
                while (__do_step_10 > 0 && i <= __do_end_10) || (__do_step_10 < 0 && i >= __do_end_10) {
                    if itemx == ctx.itemdt.get_i32(2 + (((1) - 1) + ((i) - 1) * (7))) {
                        __label = 20;
                        continue 'dispatch;
                    }
                    i = i + __do_step_10;
                }
                // INVALID ITEM - RETURN -1
                itcode = -1;
                return itcode;
            }
            20 => {
                // ITEM FOUND - RETURN MDI POSITION POINTER
                itcode = i + ctx.sys.get_i32(6) - 1;
                return itcode;
            }
            _ => break,
        }
    }
    itcode
}

#[cfg(test)]
#[allow(unused_mut)]
mod rusty_parity_tests {
    use super::*;

    #[test]
    fn itcode_matches_gfortran_oracle_bit_exact() {
        let mut out = String::new();
        // ---- CASE 1 ----
        {
            let mut ctx = crate::commons::Context::new();
            ctx.itemdt = etch_f77_rt::WordBuf::new_filled(2048, 0);
            ctx.itemdt.set_i32(1, 2);
            ctx.itemdt.set_i32(2, 3);
            ctx.itemdt.set_i32(3, 4);
            ctx.itemdt.set_i32(4, 1);
            ctx.itemdt.set_i32(5, 2);
            ctx.itemdt.set_i32(6, 3);
            ctx.itemdt.set_i32(7, 4);
            ctx.itemdt.set_i32(8, 1);
            ctx.itemdt.set_i32(9, 2);
            ctx.itemdt.set_i32(10, 3);
            ctx.itemdt.set_i32(11, 4);
            ctx.itemdt.set_i32(12, 1);
            ctx.itemdt.set_i32(13, 2);
            ctx.itemdt.set_i32(14, 3);
            ctx.itemdt.set_i32(15, 4);
            ctx.itemdt.set_i32(16, 1);
            ctx.sys = etch_f77_rt::WordBuf::new_filled(2048, 0);
            ctx.sys.set_i32(1, 2);
            ctx.sys.set_i32(2, 3);
            ctx.sys.set_i32(3, 4);
            ctx.sys.set_i32(4, 1);
            ctx.sys.set_i32(5, 2);
            ctx.sys.set_i32(6, 3);
            ctx.sys.set_i32(7, 4);
            ctx.sys.set_i32(8, 1);
            ctx.sys.set_i32(9, 2);
            ctx.sys.set_i32(10, 3);
            ctx.sys.set_i32(11, 4);
            ctx.sys.set_i32(12, 1);
            ctx.sys.set_i32(13, 2);
            ctx.sys.set_i32(14, 3);
            ctx.sys.set_i32(15, 4);
            ctx.sys.set_i32(16, 1);
            let mut a_itemx: i32 = 1i32;
            let res_val = itcode(&mut ctx, a_itemx);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 1));
            out.push_str(&format!("     RET({:4})={:08X}\n", 1, res_val as u32));
            for w in 1..=2048i32 {
                let v = ctx.itemdt.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  ITEMDT({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.sys.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("     SYS({:4})={:08X}\n", w, v as u32));
                }
            }
        }
        // ---- CASE 2 ----
        {
            let mut ctx = crate::commons::Context::new();
            ctx.itemdt = etch_f77_rt::WordBuf::new_filled(2048, 0);
            ctx.itemdt.set_i32(1, 1);
            ctx.itemdt.set_i32(2, 2);
            ctx.itemdt.set_i32(3, 3);
            ctx.itemdt.set_i32(4, 4);
            ctx.itemdt.set_i32(5, 1);
            ctx.itemdt.set_i32(6, 2);
            ctx.itemdt.set_i32(7, 3);
            ctx.itemdt.set_i32(8, 4);
            ctx.itemdt.set_i32(9, 1);
            ctx.itemdt.set_i32(10, 2);
            ctx.itemdt.set_i32(11, 3);
            ctx.itemdt.set_i32(12, 4);
            ctx.itemdt.set_i32(13, 1);
            ctx.itemdt.set_i32(14, 2);
            ctx.itemdt.set_i32(15, 3);
            ctx.itemdt.set_i32(16, 4);
            ctx.sys = etch_f77_rt::WordBuf::new_filled(2048, 0);
            ctx.sys.set_i32(1, 1);
            ctx.sys.set_i32(2, 2);
            ctx.sys.set_i32(3, 3);
            ctx.sys.set_i32(4, 4);
            ctx.sys.set_i32(5, 1);
            ctx.sys.set_i32(6, 2);
            ctx.sys.set_i32(7, 3);
            ctx.sys.set_i32(8, 4);
            ctx.sys.set_i32(9, 1);
            ctx.sys.set_i32(10, 2);
            ctx.sys.set_i32(11, 3);
            ctx.sys.set_i32(12, 4);
            ctx.sys.set_i32(13, 1);
            ctx.sys.set_i32(14, 2);
            ctx.sys.set_i32(15, 3);
            ctx.sys.set_i32(16, 4);
            let mut a_itemx: i32 = 0i32;
            let res_val = itcode(&mut ctx, a_itemx);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 2));
            out.push_str(&format!("     RET({:4})={:08X}\n", 1, res_val as u32));
            for w in 1..=2048i32 {
                let v = ctx.itemdt.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  ITEMDT({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.sys.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("     SYS({:4})={:08X}\n", w, v as u32));
                }
            }
        }
        // ---- CASE 3 ----
        {
            let mut ctx = crate::commons::Context::new();
            ctx.itemdt = etch_f77_rt::WordBuf::new_filled(2048, 0);
            ctx.itemdt.set_i32(1, 4);
            ctx.itemdt.set_i32(2, 1);
            ctx.itemdt.set_i32(3, 2);
            ctx.itemdt.set_i32(4, 3);
            ctx.itemdt.set_i32(5, 4);
            ctx.itemdt.set_i32(6, 1);
            ctx.itemdt.set_i32(7, 2);
            ctx.itemdt.set_i32(8, 3);
            ctx.itemdt.set_i32(9, 4);
            ctx.itemdt.set_i32(10, 1);
            ctx.itemdt.set_i32(11, 2);
            ctx.itemdt.set_i32(12, 3);
            ctx.itemdt.set_i32(13, 4);
            ctx.itemdt.set_i32(14, 1);
            ctx.itemdt.set_i32(15, 2);
            ctx.itemdt.set_i32(16, 3);
            ctx.sys = etch_f77_rt::WordBuf::new_filled(2048, 0);
            ctx.sys.set_i32(1, 4);
            ctx.sys.set_i32(2, 1);
            ctx.sys.set_i32(3, 2);
            ctx.sys.set_i32(4, 3);
            ctx.sys.set_i32(5, 4);
            ctx.sys.set_i32(6, 1);
            ctx.sys.set_i32(7, 2);
            ctx.sys.set_i32(8, 3);
            ctx.sys.set_i32(9, 4);
            ctx.sys.set_i32(10, 1);
            ctx.sys.set_i32(11, 2);
            ctx.sys.set_i32(12, 3);
            ctx.sys.set_i32(13, 4);
            ctx.sys.set_i32(14, 1);
            ctx.sys.set_i32(15, 2);
            ctx.sys.set_i32(16, 3);
            let mut a_itemx: i32 = -2i32;
            let res_val = itcode(&mut ctx, a_itemx);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 3));
            out.push_str(&format!("     RET({:4})={:08X}\n", 1, res_val as u32));
            for w in 1..=2048i32 {
                let v = ctx.itemdt.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  ITEMDT({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.sys.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("     SYS({:4})={:08X}\n", w, v as u32));
                }
            }
        }
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/itcode.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
