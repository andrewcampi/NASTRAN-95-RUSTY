//! Port of `vendor/nastran95/mds/numtyp.f` (`FUNCTION NUMTYP`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

#[allow(unused_mut, unused_variables, unused_assignments, unused_parens, clippy::all)]
/// Port of Fortran `FUNCTION NUMTYP`.
pub fn numtyp(ctx: &mut crate::commons::Context, ivalue: i32) -> i32 {
    let mut numtyp: i32 = 0i32;
    let mut __eq_0 = etch_f77_rt::WordBuf::new(16);
    let mut i: i32 = 0i32;
    let mut __label: i32 = 0;
    'dispatch: loop {
        match __label {
            0 => {
                if ivalue == 0 {
                    __label = 200;
                    continue 'dispatch;
                }
                {
                    let mut __io_args: Vec<etch_f77_rt::FmtArg> = Vec::new();
                    etch_f77_rt::push_fmt_arg(&mut __io_args, &(ivalue));
                    let __rec = etch_f77_rt::format_record("Z8", &__io_args);
                    let __f = etch_f77_rt::FStr::from_str(8, &__rec);
                    __eq_0.set_str_bytes((1 - 1) * 4, 8, &__f);
                }
                if __eq_0.get_str_bytes(((1 - 1) * 4) + (((1) - 1)) * 2, 2) == etch_f77_rt::FStr::from_literal(" ") {
                    __label = 210;
                    continue 'dispatch;
                }
                if __eq_0.get_str_bytes(((1 - 1) * 4) + (((1) - 1)) * 2, 2) == etch_f77_rt::FStr::from_literal("00") {
                    __label = 210;
                    continue 'dispatch;
                }
                if (__eq_0.get_str_bytes(((1 - 1) * 4) + (((1) - 1)) * 2, 2) == etch_f77_rt::FStr::from_literal("07") || __eq_0.get_str_bytes(((1 - 1) * 4) + (((1) - 1)) * 2, 2) == etch_f77_rt::FStr::from_literal(" 7")) && __eq_0.get_str_bytes(((1 - 1) * 4) + (((2) - 1)) * 2, 2) == etch_f77_rt::FStr::from_literal("FF") && __eq_0.get_str_bytes(((1 - 1) * 4) + (((3) - 1)) * 2, 2) == etch_f77_rt::FStr::from_literal("FF") && __eq_0.get_str_bytes(((1 - 1) * 4) + (((4) - 1)) * 2, 2) == etch_f77_rt::FStr::from_literal("FF") {
                    __label = 210;
                    continue 'dispatch;
                }
                if __eq_0.get_str_bytes(((1 - 1) * 4) + (((1) - 1)) * 2, 2) == etch_f77_rt::FStr::from_literal("7F") && __eq_0.get_str_bytes(((1 - 1) * 4) + (((2) - 1)) * 2, 2) == etch_f77_rt::FStr::from_literal("FF") && __eq_0.get_str_bytes(((1 - 1) * 4) + (((3) - 1)) * 2, 2) == etch_f77_rt::FStr::from_literal("FF") && __eq_0.get_str_bytes(((1 - 1) * 4) + (((4) - 1)) * 2, 2) == etch_f77_rt::FStr::from_literal("FF") {
                    __label = 210;
                    continue 'dispatch;
                }
                if __eq_0.get_str_bytes(((1 - 1) * 4) + (((1) - 1)) * 2, 2) == etch_f77_rt::FStr::from_literal("FF") {
                    __label = 210;
                    continue 'dispatch;
                }
                i = 1;
                let __do_end_25 = 4;
                let __do_step_25 = 1;
                while (__do_step_25 > 0 && i <= __do_end_25) || (__do_step_25 < 0 && i >= __do_end_25) {
                    if __eq_0.get_str_bytes(((1 - 1) * 4) + (((i) - 1)) * 2, 2) < etch_f77_rt::FStr::from_literal("1F") || __eq_0.get_str_bytes(((1 - 1) * 4) + (((i) - 1)) * 2, 2) > etch_f77_rt::FStr::from_literal("5E") {
                        __label = 220;
                        continue 'dispatch;
                    }
                    i = i + __do_step_25;
                }
                __label = 230;
                continue 'dispatch;
            }
            200 => {
                // VALUE IS ZERO
                numtyp = 0;
                __label = 700;
                continue 'dispatch;
            }
            210 => {
                // VALUE IS INTEGER
                numtyp = 1;
                __label = 700;
                continue 'dispatch;
            }
            220 => {
                // VALUE IS REAL
                numtyp = 2;
                __label = 700;
                continue 'dispatch;
            }
            230 => {
                // VALUE IS ALPHA
                numtyp = 3;
                __label = 700;
            }
            700 => {
                return numtyp;
            }
            _ => break,
        }
    }
    numtyp
}

#[cfg(test)]
#[allow(unused_mut)]
mod rusty_parity_tests {
    use super::*;

    #[test]
    fn numtyp_matches_gfortran_oracle_bit_exact() {
        let mut out = String::new();
        // ---- CASE 1 ----
        {
            let mut ctx = crate::commons::Context::new();
            let mut a_ivalue: i32 = 4i32;
            let res_val = numtyp(&mut ctx, a_ivalue);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 1));
            out.push_str(&format!("     RET({:4})={:08X}\n", 1, res_val as u32));
        }
        // ---- CASE 2 ----
        {
            let mut ctx = crate::commons::Context::new();
            let mut a_ivalue: i32 = 0i32;
            let res_val = numtyp(&mut ctx, a_ivalue);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 2));
            out.push_str(&format!("     RET({:4})={:08X}\n", 1, res_val as u32));
        }
        // ---- CASE 3 ----
        {
            let mut ctx = crate::commons::Context::new();
            let mut a_ivalue: i32 = -2i32;
            let res_val = numtyp(&mut ctx, a_ivalue);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 3));
            out.push_str(&format!("     RET({:4})={:08X}\n", 1, res_val as u32));
        }
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/numtyp.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
