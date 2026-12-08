//! Port of `vendor/nastran95/mis/alg17.f` (`SUBROUTINE ALG17`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

#[allow(unused_mut, unused_variables, unused_assignments, clippy::all)]
/// Port of Fortran `SUBROUTINE ALG17`.
pub fn alg17(istak: i32, pltsze: f32, itrig: i32, title: &[f32; 18], ikdum: i32, ifplot: i32) {
    let mut bal: f32 = 0.0f32;
    let mut plttit: f32 = 0.0f32;
    let mut xback1: f32 = 0.0f32;
    let mut xback2: f32 = 0.0f32;
    let mut xlen1: f32 = 0.0f32;
    let mut xlen2: f32 = 0.0f32;
    let mut yback1: f32 = 0.0f32;
    let mut yback2: f32 = 0.0f32;
    let mut ylen1: f32 = 0.0f32;
    let mut ylen2: f32 = 0.0f32;
    let mut __label: i32 = 0;
    'dispatch: loop {
        match __label {
            0 => {
                plttit = pltsze*0.1_f32;
                if istak < 2 {
                    __label = 10;
                    continue 'dispatch;
                }
                bal = 0.35_f32*pltsze;
                xlen1 = 0.3_f32*pltsze;
                xlen2 = xlen1;
                ylen1 = 0.25_f32*pltsze;
                ylen2 = -1.0_f32*ylen1;
                xback1 = -1.9_f32;
                xback2 = -6.2_f32;
                __label = 50;
                continue 'dispatch;
            }
            10 => {
                if istak == 0 {
                    __label = 20;
                    continue 'dispatch;
                }
                xlen1 = 0.70_f32*pltsze;
                xlen2 = 0.15_f32*pltsze;
                xback1 = -1.9_f32-0.20_f32*pltsze;
                xback2 = -6.2_f32-0.20_f32*pltsze;
                if ikdum == 1 {
                    __label = 30;
                    continue 'dispatch;
                }
                __label = 40;
                continue 'dispatch;
            }
            20 => {
                xlen1 = 0.15_f32*pltsze;
                xlen2 = 0.70_f32*pltsze;
                xback1 = -1.9_f32+0.20_f32*pltsze;
                xback2 = -6.2_f32+0.20_f32*pltsze;
                if ikdum == 1 {
                    __label = 40;
                    continue 'dispatch;
                }
                __label = 30;
            }
            30 => {
                bal = 0.25_f32*pltsze;
                ylen1 = 0.50_f32*pltsze;
                ylen2 = -0.15_f32*pltsze;
                __label = 50;
                continue 'dispatch;
            }
            40 => {
                bal = 0.50_f32*pltsze;
                ylen1 = 0.15_f32*pltsze;
                ylen2 = -0.50_f32*pltsze;
                __label = 50;
            }
            50 => {
                yback1 = -(0.35_f32+bal);
                yback2 = yback1-0.01_f32*pltsze-0.175_f32;
                match itrig {
                    1 => { __label = 60; continue 'dispatch; }
                    2 => { __label = 70; continue 'dispatch; }
                    _ => {}
                }
                __label = 60;
            }
            60 => {
                __label = 80;
                continue 'dispatch;
            }
            70 => {
                xback1 = xback1+0.35_f32;
                __label = 80;
            }
            80 => {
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
    fn alg17_matches_gfortran_oracle_bit_exact() {
        let mut out = String::new();
        // ---- CASE 1 ----
        {
            let mut a_istak: i32 = 3i32;
            let mut a_pltsze: f32 = -3.750000_f32;
            let mut a_itrig: i32 = 3i32;
            let mut a_title: [f32; 18] = [0.0f32; 18];
            a_title[0] = -3.250000_f32;
            a_title[1] = -1.000000_f32;
            a_title[2] = -2.000000_f32;
            a_title[3] = -1.250000_f32;
            a_title[4] = -3.250000_f32;
            a_title[5] = -2.500000_f32;
            a_title[6] = -1.000000_f32;
            a_title[7] = -3.000000_f32;
            a_title[8] = 3.500000_f32;
            a_title[9] = -1.250000_f32;
            a_title[10] = 2.500000_f32;
            a_title[11] = -3.250000_f32;
            a_title[12] = 1.750000_f32;
            a_title[13] = -0.500000_f32;
            a_title[14] = -3.000000_f32;
            a_title[15] = -3.750000_f32;
            a_title[16] = 0.750000_f32;
            a_title[17] = -1.750000_f32;
            let mut a_ikdum: i32 = 4i32;
            let mut a_ifplot: i32 = 2i32;
            alg17(a_istak, a_pltsze, a_itrig, &a_title, a_ikdum, a_ifplot);
            out.push_str(&format!("CASE {:2}\n", 1));
        }
        // ---- CASE 2 ----
        {
            let mut a_istak: i32 = 0i32;
            let mut a_pltsze: f32 = 0.000000_f32;
            let mut a_itrig: i32 = 0i32;
            let mut a_title: [f32; 18] = [0.0f32; 18];
            a_title[0] = 0.000000_f32;
            a_title[1] = 0.000000_f32;
            a_title[2] = 0.000000_f32;
            a_title[3] = -3.000000_f32;
            a_title[4] = -3.000000_f32;
            a_title[5] = 3.000000_f32;
            a_title[6] = 2.000000_f32;
            a_title[7] = 1.500000_f32;
            a_title[8] = 3.750000_f32;
            a_title[9] = -0.250000_f32;
            a_title[10] = 1.250000_f32;
            a_title[11] = 2.000000_f32;
            a_title[12] = 2.500000_f32;
            a_title[13] = 0.750000_f32;
            a_title[14] = -3.750000_f32;
            a_title[15] = -0.250000_f32;
            a_title[16] = 2.250000_f32;
            a_title[17] = -1.000000_f32;
            let mut a_ikdum: i32 = 0i32;
            let mut a_ifplot: i32 = 0i32;
            alg17(a_istak, a_pltsze, a_itrig, &a_title, a_ikdum, a_ifplot);
            out.push_str(&format!("CASE {:2}\n", 2));
        }
        // ---- CASE 3 ----
        {
            let mut a_istak: i32 = -2i32;
            let mut a_pltsze: f32 = -0.500000_f32;
            let mut a_itrig: i32 = -4i32;
            let mut a_title: [f32; 18] = [0.0f32; 18];
            a_title[0] = -1.750000_f32;
            a_title[1] = -0.500000_f32;
            a_title[2] = 2.750000_f32;
            a_title[3] = 2.250000_f32;
            a_title[4] = 2.000000_f32;
            a_title[5] = -0.250000_f32;
            a_title[6] = 2.250000_f32;
            a_title[7] = -2.500000_f32;
            a_title[8] = -3.500000_f32;
            a_title[9] = -3.000000_f32;
            a_title[10] = 2.750000_f32;
            a_title[11] = -3.750000_f32;
            a_title[12] = -0.250000_f32;
            a_title[13] = 3.250000_f32;
            a_title[14] = 0.500000_f32;
            a_title[15] = -2.250000_f32;
            a_title[16] = -3.500000_f32;
            a_title[17] = 2.000000_f32;
            let mut a_ikdum: i32 = -4i32;
            let mut a_ifplot: i32 = -1i32;
            alg17(a_istak, a_pltsze, a_itrig, &a_title, a_ikdum, a_ifplot);
            out.push_str(&format!("CASE {:2}\n", 3));
        }
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/alg17.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
