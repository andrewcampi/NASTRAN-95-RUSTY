//! Port of `vendor/nastran95/mis/ifte2.f` (`SUBROUTINE IFTE2`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

/// `DATA THAO / .1 /`.
pub const THAO: f32 = 0.1_f32;
/// `DATA EPSI / 1.E-9 /`.
pub const EPSI: f32 = 1.0E-9_f32;

#[allow(unused_mut, unused_variables, unused_assignments, unused_parens, clippy::all)]
/// Port of Fortran `SUBROUTINE IFTE2`.
pub fn ifte2(tha: f32, rp: &mut f32, cp: &mut f32) {
    let mut d: f32 = 0.0f32;
    let mut i: i32 = 0i32;
    let mut it: i32 = 0i32;
    let mut rn: f32 = 0.0f32;
    let mut rps: f32 = 0.0f32;
    let mut sign: f32 = 0.0f32;
    let mut t1: f32 = 0.0f32;
    let mut t2: f32 = 0.0f32;
    let mut trm: f32 = 0.0f32;
    let mut tsq: f32 = 0.0f32;
    let mut __label: i32 = 0;
    'dispatch: loop {
        match __label {
            0 => {
                if f32::abs(tha) < THAO {
                    __label = 100;
                    continue 'dispatch;
                }
                d = 0.5_f32* tha*tha;
                (*rp) = (1.0_f32 - f32::cos(tha))/d;
                (*cp) = (tha - f32::sin(tha))/d;
                return;
            }
            100 => {
                // EVALUATE SERIES
                rn = 1.0_f32;
                d = 1.0_f32;
                sign = -1.0_f32;
                rps = 1.0_f32;
                tsq = tha*tha;
                t1 = 3.0_f32;
                t2 = 4.0_f32;
                it = 1;
                __label = 101;
            }
            101 => {
                i = 1;
                let __do_end_21 = 50;
                let __do_step_21 = 1;
                while (__do_step_21 > 0 && i <= __do_end_21) || (__do_step_21 < 0 && i >= __do_end_21) {
                    rn = rn*tsq;
                    d = d*t1*t2;
                    trm = rn/d*sign;
                    rps = rps+trm;
                    if f32::abs(trm) < EPSI {
                        __label = 120;
                        continue 'dispatch;
                    }
                    sign = -sign;
                    t1 = t1+2.0_f32;
                    t2 = t2+2.0_f32;
                    i = i + __do_step_21;
                }
                __label = 120;
            }
            120 => {
                if it == 2 {
                    __label = 125;
                    continue 'dispatch;
                }
                (*rp) = rps;
                rn = tha;
                d = 3.0_f32;
                sign = -1.0_f32;
                rps = tha/3.0_f32;
                t1 = 4.0_f32;
                t2 = 5.0_f32;
                it = 2;
                __label = 101;
                continue 'dispatch;
            }
            125 => {
                (*cp) = rps;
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
    fn ifte2_matches_gfortran_oracle_bit_exact() {
        let mut out = String::new();
        // ---- CASE 1 ----
        {
            let mut a_tha: f32 = 0.500000_f32;
            let mut a_rp: f32 = 3.750000_f32;
            let mut a_cp: f32 = 3.250000_f32;
            ifte2(a_tha, &mut a_rp, &mut a_cp);
            out.push_str(&format!("CASE {:2}\n", 1));
            out.push_str(&format!("      RP({:4})={:08X}\n", 1, a_rp.to_bits()));
            out.push_str(&format!("      CP({:4})={:08X}\n", 1, a_cp.to_bits()));
        }
        // ---- CASE 2 ----
        {
            let mut a_tha: f32 = -0.500000_f32;
            let mut a_rp: f32 = -3.500000_f32;
            let mut a_cp: f32 = 3.500000_f32;
            ifte2(a_tha, &mut a_rp, &mut a_cp);
            out.push_str(&format!("CASE {:2}\n", 2));
            out.push_str(&format!("      RP({:4})={:08X}\n", 1, a_rp.to_bits()));
            out.push_str(&format!("      CP({:4})={:08X}\n", 1, a_cp.to_bits()));
        }
        // ---- CASE 3 ----
        {
            let mut a_tha: f32 = -0.250000_f32;
            let mut a_rp: f32 = 3.250000_f32;
            let mut a_cp: f32 = 3.000000_f32;
            ifte2(a_tha, &mut a_rp, &mut a_cp);
            out.push_str(&format!("CASE {:2}\n", 3));
            out.push_str(&format!("      RP({:4})={:08X}\n", 1, a_rp.to_bits()));
            out.push_str(&format!("      CP({:4})={:08X}\n", 1, a_cp.to_bits()));
        }
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/ifte2.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
