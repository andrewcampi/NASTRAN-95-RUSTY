//! Port of `vendor/nastran95/mds/dsinqr.f` (`SUBROUTINE DSINQR`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

#[allow(unused_mut, unused_variables, unused_assignments, unused_parens, clippy::all)]
/// Port of Fortran `SUBROUTINE DSINQR`.
pub fn dsinqr(ctx: &mut crate::commons::Context, dsn: &etch_f77_rt::FStr, istat: &mut i32, isize: &mut i32) {
    let mut avail: bool = false;
    let mut nrec: i32 = 0i32;
    {
        let (__inq_ex, __inq_nr) = ctx.io.inquire_file(Some((dsn).as_ref().as_str()), None);
        avail = __inq_ex;
        nrec = __inq_nr;
        let __iostat: i32 = 0;
        let _ = __iostat;
    }
    (*istat) = 0;
    if avail {
        (*istat) = 1;
    }
    (*isize) = nrec - 1;
    return;
}

#[cfg(test)]
#[allow(unused_mut)]
mod rusty_parity_tests {
    use super::*;

    #[test]
    fn dsinqr_matches_gfortran_oracle_bit_exact() {
        let mut out = String::new();
        // ---- CASE 1 ----
        {
            let mut ctx = crate::commons::Context::new();
            let mut a_dsn: etch_f77_rt::FStr = etch_f77_rt::FStr::from_str(16, "AB10XYZW1234MNOP");
            let mut a_istat: i32 = 3i32;
            let mut a_isize: i32 = 2i32;
            dsinqr(&mut ctx, &a_dsn, &mut a_istat, &mut a_isize);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 1));
            out.push_str(&format!("   ISTAT({:4})={:08X}\n", 1, a_istat as u32));
            out.push_str(&format!("   ISIZE({:4})={:08X}\n", 1, a_isize as u32));
        }
        // ---- CASE 2 ----
        {
            let mut ctx = crate::commons::Context::new();
            let mut a_dsn: etch_f77_rt::FStr = etch_f77_rt::FStr::from_str(16, "AB20XYZW1234MNOP");
            let mut a_istat: i32 = 0i32;
            let mut a_isize: i32 = 0i32;
            dsinqr(&mut ctx, &a_dsn, &mut a_istat, &mut a_isize);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 2));
            out.push_str(&format!("   ISTAT({:4})={:08X}\n", 1, a_istat as u32));
            out.push_str(&format!("   ISIZE({:4})={:08X}\n", 1, a_isize as u32));
        }
        // ---- CASE 3 ----
        {
            let mut ctx = crate::commons::Context::new();
            let mut a_dsn: etch_f77_rt::FStr = etch_f77_rt::FStr::from_str(16, "AB30XYZW1234MNOP");
            let mut a_istat: i32 = -1i32;
            let mut a_isize: i32 = -4i32;
            dsinqr(&mut ctx, &a_dsn, &mut a_istat, &mut a_isize);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 3));
            out.push_str(&format!("   ISTAT({:4})={:08X}\n", 1, a_istat as u32));
            out.push_str(&format!("   ISIZE({:4})={:08X}\n", 1, a_isize as u32));
        }
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/dsinqr.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
