//! Port of `vendor/nastran95/mds/dbmnam.f` (`SUBROUTINE DBMNAM`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

/// `DATA POOL / 4HPOOL /` (`0x4C4F4F50`).
pub const POOL: i32 = etch_f77_rt::a4(b"POOL");
/// `DATA BLANK / 4H /` (`0x20202020`).
pub const BLANK: i32 = etch_f77_rt::a4(b"    ");

#[allow(unused_mut, unused_variables, unused_assignments, clippy::all)]
/// Port of Fortran `SUBROUTINE DBMNAM`.
pub fn dbmnam(ctx: &mut crate::commons::Context, igname: i32, name: &mut [i32; 2], ifilex: i32) {
    let mut i: i32 = 0i32;
    let mut index: i32 = 0i32;
    let mut lim: i32 = 0i32;
    let mut __label: i32 = 0;
    'dispatch: loop {
        match __label {
            0 => {
                if igname <= 100 || igname >= 400 {
                    __label = 100;
                    continue 'dispatch;
                }
                lim = ctx.xfist.get_i32(1 + (((2) - 1)))*2 - 1;
                i = 1;
                let __do_end_17 = lim;
                let __do_step_17 = 2;
                while (__do_step_17 > 0 && i <= __do_end_17) || (__do_step_17 < 0 && i >= __do_end_17) {
                    if igname != ctx.xfist.get_i32(1 + (((2+i) - 1))) {
                        __label = 10;
                        continue 'dispatch;
                    }
                    index = ctx.xfist.get_i32(1 + (((3+i) - 1)));
                    name[etch_f77_rt::f_idx(1)] = ctx.xfiat.get_i32(1 + (((index+2) - 1)));
                    name[etch_f77_rt::f_idx(2)] = ctx.xfiat.get_i32(1 + (((index+3) - 1)));
                    __label = 700;
                    continue 'dispatch;
                    i += __do_step_17;
                }
                name[etch_f77_rt::f_idx(1)] = 0;
                name[etch_f77_rt::f_idx(2)] = 0;
                __label = 700;
                continue 'dispatch;
            }
            100 => {
                name[etch_f77_rt::f_idx(1)] = igname;
                name[etch_f77_rt::f_idx(2)] = BLANK;
                if ifilex == 22 {
                    name[etch_f77_rt::f_idx(1)] = POOL;
                }
                __label = 700;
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
    fn dbmnam_matches_gfortran_oracle_bit_exact() {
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
            let mut a_igname: i32 = 4i32;
            let mut a_name: [i32; 2] = [0i32; 2];
            a_name[0] = -3i32;
            a_name[1] = -1i32;
            let mut a_ifilex: i32 = 5i32;
            dbmnam(&mut ctx, a_igname, &mut a_name, a_ifilex);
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
            let mut a_igname: i32 = 0i32;
            let mut a_name: [i32; 2] = [0i32; 2];
            a_name[0] = 9i32;
            a_name[1] = 18i32;
            let mut a_ifilex: i32 = 0i32;
            dbmnam(&mut ctx, a_igname, &mut a_name, a_ifilex);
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
            let mut a_igname: i32 = -2i32;
            let mut a_name: [i32; 2] = [0i32; 2];
            a_name[0] = -7i32;
            a_name[1] = -9i32;
            let mut a_ifilex: i32 = -4i32;
            dbmnam(&mut ctx, a_igname, &mut a_name, a_ifilex);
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
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/dbmnam.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
