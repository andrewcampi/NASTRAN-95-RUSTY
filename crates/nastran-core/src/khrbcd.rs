//! Port of `vendor/nastran95/mds/khrbcd.f` (`SUBROUTINE KHRBCD`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

#[allow(unused_mut, unused_variables, unused_assignments, unused_parens, clippy::all)]
fn khrbcd_impl(__entry: i32, khr80: &mut etch_f77_rt::FStr, bcd4: &mut [i32], khr100: &etch_f77_rt::FStr, khr8: &mut etch_f77_rt::FStr, khr72: &mut etch_f77_rt::FStr) {
    let mut __eq_0 = etch_f77_rt::WordBuf::new(25);
    let mut i: i32 = 0i32;
    let mut __label: i32 = __entry;
    'dispatch: loop {
        match __label {
            0 => {
                // ROUTINE KHRBCD (KAR80,BCD4)
                // ===========================
                // A80 ---> 20A4
                { let __rhs = (khr80).as_ref().clone(); __eq_0.set_str_bytes((1 - 1) * 4, 80, &__rhs); }
                i = 1;
                let __do_end_33 = 20;
                let __do_step_33 = 1;
                while (__do_step_33 > 0 && i <= __do_end_33) || (__do_step_33 < 0 && i >= __do_end_33) {
                    bcd4[etch_f77_rt::f_idx(i)] = __eq_0.get_i32(1 + (((i) - 1)));
                    i = i + __do_step_33;
                }
                return;
            }
            3000000 => {
                // ==========================
                // A100 ---> 25A4
                { let __rhs = (khr100).as_ref().clone(); __eq_0.set_str_bytes((1 - 1) * 4, 100, &__rhs); }
                i = 1;
                let __do_end_43 = 25;
                let __do_step_43 = 1;
                while (__do_step_43 > 0 && i <= __do_end_43) || (__do_step_43 < 0 && i >= __do_end_43) {
                    bcd4[etch_f77_rt::f_idx(i)] = __eq_0.get_i32(1 + (((i) - 1)));
                    i = i + __do_step_43;
                }
                return;
            }
            3000001 => {
                // ========================
                // A8 ---> 2A4
                { let __rhs = (khr8).as_ref().clone(); __eq_0.set_str_bytes((1 - 1) * 4, 8, &__rhs); }
                bcd4[etch_f77_rt::f_idx(1)] = __eq_0.get_i32(1 + (((1) - 1)));
                bcd4[etch_f77_rt::f_idx(2)] = __eq_0.get_i32(1 + (((2) - 1)));
                return;
            }
            3000002 => {
                i = 1;
                let __do_end_72 = 20;
                let __do_step_72 = 1;
                while (__do_step_72 > 0 && i <= __do_end_72) || (__do_step_72 < 0 && i >= __do_end_72) {
                    __eq_0.set_i32(1 + (((i) - 1)), bcd4[etch_f77_rt::f_idx(i)]);
                    i = i + __do_step_72;
                }
                { let __rhs = (__eq_0.get_str(1, 80)).as_ref().clone(); khr80.assign(&__rhs); }
                return;
            }
            3000003 => {
                i = 1;
                let __do_end_82 = 18;
                let __do_step_82 = 1;
                while (__do_step_82 > 0 && i <= __do_end_82) || (__do_step_82 < 0 && i >= __do_end_82) {
                    __eq_0.set_i32(1 + (((i) - 1)), bcd4[etch_f77_rt::f_idx(i)]);
                    i = i + __do_step_82;
                }
                { let __rhs = (__eq_0.get_str(1, 72)).as_ref().clone(); khr72.assign(&__rhs); }
                return;
            }
            3000004 => {
                // ========================
                // 2A4 ---> A8
                __eq_0.set_i32(1 + (((1) - 1)), bcd4[etch_f77_rt::f_idx(1)]);
                __eq_0.set_i32(1 + (((2) - 1)), bcd4[etch_f77_rt::f_idx(2)]);
                { let __rhs = (__eq_0.get_str(1, 8)).as_ref().clone(); khr8.assign(&__rhs); }
                return;
            }
            _ => break,
        }
    }
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_parens, clippy::all)]
/// Port of Fortran `SUBROUTINE KHRBCD`.
pub fn khrbcd(khr80: &mut etch_f77_rt::FStr, bcd4: &mut [i32]) {
    let mut _unused_khr100: etch_f77_rt::FStr = etch_f77_rt::FStr::new(100);
    let mut _unused_khr8: etch_f77_rt::FStr = etch_f77_rt::FStr::new(8);
    let mut _unused_khr72: etch_f77_rt::FStr = etch_f77_rt::FStr::new(72);
    khrbcd_impl(0, khr80, bcd4, &_unused_khr100, &mut _unused_khr8, &mut _unused_khr72)
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_parens, clippy::all)]
/// Port of Fortran `ENTRY KHRBC1` (inside `KHRBCD`).
pub fn khrbc1(khr100: &etch_f77_rt::FStr, bcd4: &mut [i32]) {
    let mut _unused_khr80: etch_f77_rt::FStr = etch_f77_rt::FStr::new(80);
    let mut _unused_khr8: etch_f77_rt::FStr = etch_f77_rt::FStr::new(8);
    let mut _unused_khr72: etch_f77_rt::FStr = etch_f77_rt::FStr::new(72);
    khrbcd_impl(3000000, &mut _unused_khr80, bcd4, khr100, &mut _unused_khr8, &mut _unused_khr72)
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_parens, clippy::all)]
/// Port of Fortran `ENTRY KHRBC2` (inside `KHRBCD`).
pub fn khrbc2(khr8: &mut etch_f77_rt::FStr, bcd4: &mut [i32]) {
    let mut _unused_khr80: etch_f77_rt::FStr = etch_f77_rt::FStr::new(80);
    let mut _unused_khr100: etch_f77_rt::FStr = etch_f77_rt::FStr::new(100);
    let mut _unused_khr72: etch_f77_rt::FStr = etch_f77_rt::FStr::new(72);
    khrbcd_impl(3000001, &mut _unused_khr80, bcd4, &_unused_khr100, khr8, &mut _unused_khr72)
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_parens, clippy::all)]
/// Port of Fortran `ENTRY BCDKH8` (inside `KHRBCD`).
pub fn bcdkh8(bcd4: &mut [i32], khr80: &mut etch_f77_rt::FStr) {
    let mut _unused_khr100: etch_f77_rt::FStr = etch_f77_rt::FStr::new(100);
    let mut _unused_khr8: etch_f77_rt::FStr = etch_f77_rt::FStr::new(8);
    let mut _unused_khr72: etch_f77_rt::FStr = etch_f77_rt::FStr::new(72);
    khrbcd_impl(3000002, khr80, bcd4, &_unused_khr100, &mut _unused_khr8, &mut _unused_khr72)
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_parens, clippy::all)]
/// Port of Fortran `ENTRY BCDKH7` (inside `KHRBCD`).
pub fn bcdkh7(bcd4: &mut [i32], khr72: &mut etch_f77_rt::FStr) {
    let mut _unused_khr80: etch_f77_rt::FStr = etch_f77_rt::FStr::new(80);
    let mut _unused_khr100: etch_f77_rt::FStr = etch_f77_rt::FStr::new(100);
    let mut _unused_khr8: etch_f77_rt::FStr = etch_f77_rt::FStr::new(8);
    khrbcd_impl(3000003, &mut _unused_khr80, bcd4, &_unused_khr100, &mut _unused_khr8, khr72)
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_parens, clippy::all)]
/// Port of Fortran `ENTRY BCDKH2` (inside `KHRBCD`).
pub fn bcdkh2(bcd4: &mut [i32], khr8: &mut etch_f77_rt::FStr) {
    let mut _unused_khr80: etch_f77_rt::FStr = etch_f77_rt::FStr::new(80);
    let mut _unused_khr100: etch_f77_rt::FStr = etch_f77_rt::FStr::new(100);
    let mut _unused_khr72: etch_f77_rt::FStr = etch_f77_rt::FStr::new(72);
    khrbcd_impl(3000004, &mut _unused_khr80, bcd4, &_unused_khr100, khr8, &mut _unused_khr72)
}

#[cfg(test)]
#[allow(unused_mut)]
mod rusty_parity_tests {
    use super::*;

    #[test]
    fn khrbcd_matches_gfortran_oracle_bit_exact() {
        let mut out = String::new();
        // ---- CASE 1 ----
        {
            let mut a_khr80: etch_f77_rt::FStr = etch_f77_rt::FStr::from_str(80, "AB10XYZW1234MNOPAB10XYZW1234MNOPAB10XYZW1234MNOPAB10XYZW1234MNOPAB10XYZW1234MNOP");
            let mut a_bcd4: Vec<i32> = vec![0i32; 2048];
            a_bcd4[0] = 1i32;
            a_bcd4[1] = 2i32;
            a_bcd4[2] = 3i32;
            a_bcd4[3] = 4i32;
            a_bcd4[4] = 1i32;
            a_bcd4[5] = 2i32;
            a_bcd4[6] = 3i32;
            a_bcd4[7] = 4i32;
            a_bcd4[8] = 1i32;
            a_bcd4[9] = 2i32;
            a_bcd4[10] = 3i32;
            a_bcd4[11] = 4i32;
            a_bcd4[12] = 1i32;
            a_bcd4[13] = 2i32;
            a_bcd4[14] = 3i32;
            a_bcd4[15] = 4i32;
            a_bcd4[16] = 1i32;
            a_bcd4[17] = 2i32;
            a_bcd4[18] = 3i32;
            a_bcd4[19] = 4i32;
            a_bcd4[20] = 1i32;
            a_bcd4[21] = 2i32;
            a_bcd4[22] = 3i32;
            a_bcd4[23] = 4i32;
            a_bcd4[24] = 1i32;
            a_bcd4[25] = 2i32;
            a_bcd4[26] = 3i32;
            a_bcd4[27] = 4i32;
            a_bcd4[28] = 1i32;
            a_bcd4[29] = 2i32;
            a_bcd4[30] = 3i32;
            a_bcd4[31] = 4i32;
            khrbcd(&mut a_khr80, &mut a_bcd4);
            out.push_str(&format!("CASE {:2}\n", 1));
            out.push_str(&format!("   KHR80({:4})=[{}]\n", 1, a_khr80.as_str()));
            for (idx0, &val) in a_bcd4.iter().enumerate() {
                if val == 0i32 { continue; }
                out.push_str(&format!("    BCD4({:4})={:08X}\n", idx0 + 1, val as u32));
            }
        }
        // ---- CASE 2 ----
        {
            let mut a_khr80: etch_f77_rt::FStr = etch_f77_rt::FStr::from_str(80, "AB20XYZW1234MNOPAB20XYZW1234MNOPAB20XYZW1234MNOPAB20XYZW1234MNOPAB20XYZW1234MNOP");
            let mut a_bcd4: Vec<i32> = vec![0i32; 2048];
            a_bcd4[0] = 4i32;
            a_bcd4[1] = 1i32;
            a_bcd4[2] = 2i32;
            a_bcd4[3] = 3i32;
            a_bcd4[4] = 4i32;
            a_bcd4[5] = 1i32;
            a_bcd4[6] = 2i32;
            a_bcd4[7] = 3i32;
            a_bcd4[8] = 4i32;
            a_bcd4[9] = 1i32;
            a_bcd4[10] = 2i32;
            a_bcd4[11] = 3i32;
            a_bcd4[12] = 4i32;
            a_bcd4[13] = 1i32;
            a_bcd4[14] = 2i32;
            a_bcd4[15] = 3i32;
            a_bcd4[16] = 4i32;
            a_bcd4[17] = 1i32;
            a_bcd4[18] = 2i32;
            a_bcd4[19] = 3i32;
            a_bcd4[20] = 4i32;
            a_bcd4[21] = 1i32;
            a_bcd4[22] = 2i32;
            a_bcd4[23] = 3i32;
            a_bcd4[24] = 4i32;
            a_bcd4[25] = 1i32;
            a_bcd4[26] = 2i32;
            a_bcd4[27] = 3i32;
            a_bcd4[28] = 4i32;
            a_bcd4[29] = 1i32;
            a_bcd4[30] = 2i32;
            a_bcd4[31] = 3i32;
            khrbcd(&mut a_khr80, &mut a_bcd4);
            out.push_str(&format!("CASE {:2}\n", 2));
            out.push_str(&format!("   KHR80({:4})=[{}]\n", 1, a_khr80.as_str()));
            for (idx0, &val) in a_bcd4.iter().enumerate() {
                if val == 0i32 { continue; }
                out.push_str(&format!("    BCD4({:4})={:08X}\n", idx0 + 1, val as u32));
            }
        }
        // ---- CASE 3 ----
        {
            let mut a_khr80: etch_f77_rt::FStr = etch_f77_rt::FStr::from_str(80, "AB30XYZW1234MNOPAB30XYZW1234MNOPAB30XYZW1234MNOPAB30XYZW1234MNOPAB30XYZW1234MNOP");
            let mut a_bcd4: Vec<i32> = vec![0i32; 2048];
            a_bcd4[0] = 3i32;
            a_bcd4[1] = 4i32;
            a_bcd4[2] = 1i32;
            a_bcd4[3] = 2i32;
            a_bcd4[4] = 3i32;
            a_bcd4[5] = 4i32;
            a_bcd4[6] = 1i32;
            a_bcd4[7] = 2i32;
            a_bcd4[8] = 3i32;
            a_bcd4[9] = 4i32;
            a_bcd4[10] = 1i32;
            a_bcd4[11] = 2i32;
            a_bcd4[12] = 3i32;
            a_bcd4[13] = 4i32;
            a_bcd4[14] = 1i32;
            a_bcd4[15] = 2i32;
            a_bcd4[16] = 3i32;
            a_bcd4[17] = 4i32;
            a_bcd4[18] = 1i32;
            a_bcd4[19] = 2i32;
            a_bcd4[20] = 3i32;
            a_bcd4[21] = 4i32;
            a_bcd4[22] = 1i32;
            a_bcd4[23] = 2i32;
            a_bcd4[24] = 3i32;
            a_bcd4[25] = 4i32;
            a_bcd4[26] = 1i32;
            a_bcd4[27] = 2i32;
            a_bcd4[28] = 3i32;
            a_bcd4[29] = 4i32;
            a_bcd4[30] = 1i32;
            a_bcd4[31] = 2i32;
            khrbcd(&mut a_khr80, &mut a_bcd4);
            out.push_str(&format!("CASE {:2}\n", 3));
            out.push_str(&format!("   KHR80({:4})=[{}]\n", 1, a_khr80.as_str()));
            for (idx0, &val) in a_bcd4.iter().enumerate() {
                if val == 0i32 { continue; }
                out.push_str(&format!("    BCD4({:4})={:08X}\n", idx0 + 1, val as u32));
            }
        }
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/khrbcd.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
