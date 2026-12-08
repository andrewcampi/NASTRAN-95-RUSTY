//! Port of `vendor/nastran95/mis/ff100.f` (`FUNCTION FF100`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

#[allow(unused_mut, unused_variables, unused_assignments, clippy::all)]
/// Port of Fortran `FUNCTION FF100`.
pub fn ff100(i: i32, a: f32, b: f32, m: i32, n: i32, x: &[f32]) -> f32 {
    let mut ff100: f32 = 0.0f32;
    let mut am1f: f32 = 0.0f32;
    let mut amn2f: f32 = 0.0f32;
    let mut amn2sf: f32 = 0.0f32;
    let mut an1: f32 = 0.0f32;
    let mut an1f: f32 = 0.0f32;
    let mut an1p1: f32 = 0.0f32;
    let mut an2: f32 = 0.0f32;
    let mut capx: f32 = 0.0f32;
    let mut f100: f32 = 0.0f32;
    let mut ifac: i32 = 0i32;
    let mut iret: i32 = 0i32;
    let mut is: i32 = 0i32;
    let mut lfac: i32 = 0i32;
    let mut n1: i32 = 0i32;
    let mut n2: i32 = 0i32;
    let mut n3: i32 = 0i32;
    let mut n4: i32 = 0i32;
    let mut n40: i32 = 0i32;
    let mut nfac: i32 = 0i32;
    let mut s: f32 = 0.0f32;
    let mut sf: f32 = 0.0f32;
    let mut xx: f32 = 0.0f32;
    let mut __label: i32 = 0;
    'dispatch: loop {
        match __label {
            0 => {
                f100 = 0.0_f32;
                capx = a + b * x[etch_f77_rt::f_idx(i)];
                xx = x[etch_f77_rt::f_idx(i)];
                n1 = m + n - 2;
                n2 = m - 1;
                n3 = n1 + 1;
                an1 = (n1) as f32;
                an2 = (n2) as f32;
                nfac = n1;
                iret = 5;
                __label = 1000;
                continue 'dispatch;
            }
            5 => {
                amn2f = (ifac) as f32;
                an1p1 = an1 + 1.0_f32;
                is = 0;
                s = 0.0_f32;
                sf = 1.0_f32;
                amn2sf = amn2f;
                __label = 50;
                continue 'dispatch;
            }
            10 => {
                is = is + 1;
                s = (is) as f32;
                sf = sf * s;
                amn2sf = amn2sf / (an1p1 - s);
                __label = 50;
            }
            50 => {
                n4 = n2 - is;
                if n4 == 0 {
                    __label = 100;
                    continue 'dispatch;
                }
                f100 = f100 + amn2f * ((capx).powi(n4)) *(((-b)).powi(is)) / (amn2sf * sf * (an2 - s) * ((xx).powi(n4)));
                __label = 200;
                continue 'dispatch;
            }
            100 => {
                nfac = n2;
                iret = 110;
                __label = 1000;
                continue 'dispatch;
            }
            110 => {
                am1f = (ifac) as f32;
                nfac = n-1;
                iret = 120;
                __label = 1000;
                continue 'dispatch;
            }
            120 => {
                an1f = (ifac) as f32;
                f100 = f100 + amn2f *(((-b)).powi(n2)) * f32::ln(f32::abs(capx/xx)) / (am1f * an1f);
                __label = 200;
            }
            200 => {
                if is < n1 {
                    __label = 10;
                    continue 'dispatch;
                }
                f100 = -f100 / ((a).powi(n3));
                ff100 = f100;
                return ff100;
            }
            1000 => {
                ifac = 1;
                if nfac < 2 {
                    __label = 1020;
                    continue 'dispatch;
                }
                lfac = 2;
                let __do_end_49 = nfac;
                let __do_step_49 = 1;
                while (__do_step_49 > 0 && lfac <= __do_end_49) || (__do_step_49 < 0 && lfac >= __do_end_49) {
                    ifac = ifac*lfac;
                    lfac += __do_step_49;
                }
                __label = 1020;
            }
            1020 => {
                __label = iret;
                continue 'dispatch;
            }
            _ => break,
        }
    }
    ff100
}

#[cfg(test)]
#[allow(unused_mut)]
mod rusty_parity_tests {
    use super::*;

    #[test]
    fn ff100_matches_gfortran_oracle_bit_exact() {
        let mut out = String::new();
        // ---- CASE 1 ----
        {
            let mut a_i: i32 = 2i32;
            let mut a_a: f32 = 0.500000_f32;
            let mut a_b: f32 = -2.500000_f32;
            let mut a_m: i32 = 3i32;
            let mut a_n: i32 = 4i32;
            let mut a_x: Vec<f32> = vec![0.0f32; 2048];
            a_x[0] = 2.500000_f32;
            a_x[1] = -1.500000_f32;
            a_x[2] = -0.250000_f32;
            a_x[3] = -3.000000_f32;
            a_x[4] = 2.250000_f32;
            a_x[5] = 2.000000_f32;
            a_x[6] = -0.500000_f32;
            a_x[7] = 3.000000_f32;
            a_x[8] = 2.000000_f32;
            a_x[9] = -0.250000_f32;
            a_x[10] = 2.000000_f32;
            a_x[11] = -2.750000_f32;
            a_x[12] = -2.000000_f32;
            a_x[13] = -1.250000_f32;
            a_x[14] = 3.000000_f32;
            a_x[15] = -1.500000_f32;
            a_x[16] = 0.750000_f32;
            a_x[17] = 2.000000_f32;
            a_x[18] = 3.000000_f32;
            a_x[19] = 0.500000_f32;
            a_x[20] = 2.000000_f32;
            a_x[21] = 1.750000_f32;
            a_x[22] = 2.750000_f32;
            a_x[23] = 0.750000_f32;
            a_x[24] = -2.250000_f32;
            a_x[25] = -1.250000_f32;
            a_x[26] = 1.000000_f32;
            a_x[27] = 1.750000_f32;
            a_x[28] = -1.250000_f32;
            a_x[29] = -1.250000_f32;
            a_x[30] = 3.250000_f32;
            a_x[31] = 1.750000_f32;
            let res_val = ff100(a_i, a_a, a_b, a_m, a_n, &a_x);
            out.push_str(&format!("CASE {:2}\n", 1));
            out.push_str(&format!("     RET({:4})={:08X}\n", 1, res_val.to_bits()));
        }
        // ---- CASE 2 ----
        {
            let mut a_i: i32 = 1i32;
            let mut a_a: f32 = -0.500000_f32;
            let mut a_b: f32 = 2.500000_f32;
            let mut a_m: i32 = 1i32;
            let mut a_n: i32 = 3i32;
            let mut a_x: Vec<f32> = vec![0.0f32; 2048];
            a_x[0] = 0.000000_f32;
            a_x[1] = 0.000000_f32;
            a_x[2] = 0.000000_f32;
            a_x[3] = 0.750000_f32;
            a_x[4] = -0.750000_f32;
            a_x[5] = 3.000000_f32;
            a_x[6] = 1.750000_f32;
            a_x[7] = -2.750000_f32;
            a_x[8] = -3.250000_f32;
            a_x[9] = 3.000000_f32;
            a_x[10] = -3.000000_f32;
            a_x[11] = 1.250000_f32;
            a_x[12] = -1.250000_f32;
            a_x[13] = 1.500000_f32;
            a_x[14] = -2.000000_f32;
            a_x[15] = -3.000000_f32;
            a_x[16] = 0.500000_f32;
            a_x[17] = -2.750000_f32;
            a_x[18] = 0.500000_f32;
            a_x[19] = -0.500000_f32;
            a_x[20] = 3.750000_f32;
            a_x[21] = 2.750000_f32;
            a_x[22] = -3.500000_f32;
            a_x[23] = -2.500000_f32;
            a_x[24] = -3.500000_f32;
            a_x[25] = -2.500000_f32;
            a_x[26] = -3.750000_f32;
            a_x[27] = 1.250000_f32;
            a_x[28] = 0.250000_f32;
            a_x[29] = -0.250000_f32;
            a_x[30] = -2.000000_f32;
            a_x[31] = -2.000000_f32;
            let res_val = ff100(a_i, a_a, a_b, a_m, a_n, &a_x);
            out.push_str(&format!("CASE {:2}\n", 2));
            out.push_str(&format!("     RET({:4})={:08X}\n", 1, res_val.to_bits()));
        }
        // ---- CASE 3 ----
        {
            let mut a_i: i32 = 4i32;
            let mut a_a: f32 = -1.500000_f32;
            let mut a_b: f32 = 0.250000_f32;
            let mut a_m: i32 = 3i32;
            let mut a_n: i32 = 6i32;
            let mut a_x: Vec<f32> = vec![0.0f32; 2048];
            a_x[0] = 2.500000_f32;
            a_x[1] = 0.750000_f32;
            a_x[2] = 1.250000_f32;
            a_x[3] = -1.250000_f32;
            a_x[4] = -0.250000_f32;
            a_x[5] = 0.750000_f32;
            a_x[6] = 2.750000_f32;
            a_x[7] = -1.000000_f32;
            a_x[8] = -0.250000_f32;
            a_x[9] = 1.000000_f32;
            a_x[10] = -2.000000_f32;
            a_x[11] = -0.500000_f32;
            a_x[12] = 1.250000_f32;
            a_x[13] = -2.500000_f32;
            a_x[14] = -3.000000_f32;
            a_x[15] = -1.500000_f32;
            a_x[16] = -2.250000_f32;
            a_x[17] = 0.750000_f32;
            a_x[18] = -3.250000_f32;
            a_x[19] = -1.750000_f32;
            a_x[20] = 2.500000_f32;
            a_x[21] = 3.000000_f32;
            a_x[22] = -2.000000_f32;
            a_x[23] = 0.750000_f32;
            a_x[24] = -2.500000_f32;
            a_x[25] = -3.750000_f32;
            a_x[26] = 1.750000_f32;
            a_x[27] = 2.250000_f32;
            a_x[28] = 2.250000_f32;
            a_x[29] = 3.000000_f32;
            a_x[30] = 0.750000_f32;
            a_x[31] = 0.750000_f32;
            let res_val = ff100(a_i, a_a, a_b, a_m, a_n, &a_x);
            out.push_str(&format!("CASE {:2}\n", 3));
            out.push_str(&format!("     RET({:4})={:08X}\n", 1, res_val.to_bits()));
        }
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/ff100.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
