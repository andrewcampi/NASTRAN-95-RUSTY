//! Port of `vendor/nastran95/mis/fname.f` (`SUBROUTINE FNAME`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

/// `DATA NBLANK / 4H /` (`0x20202020`).
pub const NBLANK: i32 = etch_f77_rt::a4(b"    ");
/// `DATA NON1 / 4H (NO /` (`0x4F4E2820`).
pub const NON1: i32 = etch_f77_rt::a4(b" (NO");
/// `DATA NON2 / 4HNE) /` (`0x2029454E`).
pub const NON2: i32 = etch_f77_rt::a4(b"NE) ");

#[allow(unused_mut, unused_variables, unused_assignments, clippy::all)]
/// Port of Fortran `SUBROUTINE FNAME`.
pub fn fname(ctx: &mut crate::commons::Context, file: i32, name: &mut [i32; 2]) {
    let mut ix: i32 = 0i32;
    let mut j: i32 = 0i32;
    let mut k: i32 = 0i32;
    let mut n: i32 = 0i32;
    let mut __label: i32 = 0;
    'dispatch: loop {
        match __label {
            0 => {
                // *******
                // SEARCH THE FIST FOR THE FILE
                // *******
                n = ctx.xfist.get_i32(1 + (((2) - 1)))*2 + 2;
                j = 3;
                let __do_end_14 = n;
                let __do_step_14 = 2;
                while (__do_step_14 > 0 && j <= __do_end_14) || (__do_step_14 < 0 && j >= __do_end_14) {
                    if file == ctx.xfist.get_i32(1 + (((j) - 1))) {
                        __label = 20;
                        continue 'dispatch;
                    }
                    j += __do_step_14;
                }
                // *******
                // FILE DOES NOT EXIST, RETURN -(NONE)-
                // *******
                name[etch_f77_rt::f_idx(1)] = NON1;
                name[etch_f77_rt::f_idx(2)] = NON2;
                return;
            }
            20 => {
                k = ctx.xfist.get_i32(1 + (((j+1) - 1)));
                if etch_f77_rt::arith_cmp(k) <= 0 {
                    __label = 21;
                } else {
                    __label = 30;
                }
                continue 'dispatch;
            }
            21 => {
                // *******
                // RETURN BCD DESCRIPTOR
                // *******
                name[etch_f77_rt::f_idx(1)] = file;
                name[etch_f77_rt::f_idx(2)] = NBLANK;
                return;
            }
            30 => {
                ix = ctx.xfist.get_i32(1 + (((j+1) - 1))) + 2;
                name[etch_f77_rt::f_idx(1)] = ctx.xfiat.get_i32(1 + (((ix) - 1)));
                name[etch_f77_rt::f_idx(2)] = ctx.xfiat.get_i32(1 + (((ix+1) - 1)));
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
    fn fname_matches_gfortran_oracle_bit_exact() {
        let mut out = String::new();
        // ---- CASE 1 ----
        {
            let mut ctx = crate::commons::Context::new();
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
            let mut a_file: i32 = 5i32;
            let mut a_name: [i32; 2] = [0i32; 2];
            a_name[0] = 19i32;
            a_name[1] = 2i32;
            fname(&mut ctx, a_file, &mut a_name);
            out.push_str(&format!("CASE {:2}\n", 1));
            for (idx0, &val) in a_name.iter().enumerate() {
                out.push_str(&format!("    NAME({:4})={:08X}\n", idx0 + 1, val as u32));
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
        }
        // ---- CASE 2 ----
        {
            let mut ctx = crate::commons::Context::new();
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
            let mut a_file: i32 = 0i32;
            let mut a_name: [i32; 2] = [0i32; 2];
            a_name[0] = 19i32;
            a_name[1] = -1i32;
            fname(&mut ctx, a_file, &mut a_name);
            out.push_str(&format!("CASE {:2}\n", 2));
            for (idx0, &val) in a_name.iter().enumerate() {
                out.push_str(&format!("    NAME({:4})={:08X}\n", idx0 + 1, val as u32));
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
        }
        // ---- CASE 3 ----
        {
            let mut ctx = crate::commons::Context::new();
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
            let mut a_file: i32 = -3i32;
            let mut a_name: [i32; 2] = [0i32; 2];
            a_name[0] = 8i32;
            a_name[1] = -5i32;
            fname(&mut ctx, a_file, &mut a_name);
            out.push_str(&format!("CASE {:2}\n", 3));
            for (idx0, &val) in a_name.iter().enumerate() {
                out.push_str(&format!("    NAME({:4})={:08X}\n", idx0 + 1, val as u32));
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
        }
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/fname.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
