//! Port of `vendor/nastran95/mis/f89.f` (`FUNCTION F89`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

#[allow(unused_mut, unused_variables, unused_assignments, clippy::all)]
/// Port of Fortran `FUNCTION F89`.
pub fn f89(i: i32, a: f32, b: f32, m: i32, n: i32, x: &[f32]) -> f32 {
    let mut f89: f32 = 0.0f32;
    let mut amf: f32 = 0.0f32;
    let mut ammsf: f32 = 0.0f32;
    let mut amn1f: f32 = 0.0f32;
    let mut an1: f32 = 0.0f32;
    let mut an2: f32 = 0.0f32;
    let mut anm1f: f32 = 0.0f32;
    let mut capx: f32 = 0.0f32;
    let mut ifac: i32 = 0i32;
    let mut iret: i32 = 0i32;
    let mut is: i32 = 0i32;
    let mut lfac: i32 = 0i32;
    let mut n1: i32 = 0i32;
    let mut n2: i32 = 0i32;
    let mut n3: i32 = 0i32;
    let mut n30: i32 = 0i32;
    let mut nfac: i32 = 0i32;
    let mut s: f32 = 0.0f32;
    let mut sf: f32 = 0.0f32;
    let mut __label: i32 = 0;
    'dispatch: loop {
        match __label {
            0 => {
                f89 = 0.0_f32;
                capx = a + b*x[etch_f77_rt::f_idx(i)];
                nfac = m;
                iret = 5;
                __label = 1000;
                continue 'dispatch;
            }
            5 => {
                amf = (ifac) as f32;
                n1 = m + 1;
                n2 = n1 - n;
                an1 = (n1) as f32;
                an2 = (n2) as f32;
                is = 0;
                s = 0.0_f32;
                sf = 1.0_f32;
                ammsf = amf;
                __label = 50;
                continue 'dispatch;
            }
            10 => {
                is = is + 1;
                s = (is) as f32;
                sf = sf*s;
                ammsf = ammsf/(an1-s);
                __label = 50;
            }
            50 => {
                n3 = n2 - is;
                if n3 == 0 {
                    __label = 100;
                    continue 'dispatch;
                }
                f89 = f89 + amf*(((-a)).powi(is))*((capx).powi(n3))/(ammsf*sf*(an2-s));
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
                amn1f = (ifac) as f32;
                nfac = n - 1;
                iret = 120;
                __label = 1000;
                continue 'dispatch;
            }
            120 => {
                anm1f = (ifac) as f32;
                f89 = f89 + amf*(((-a)).powi(n2))*f32::ln(f32::abs(capx))/(amn1f*anm1f);
                __label = 200;
            }
            200 => {
                if is < m {
                    __label = 10;
                    continue 'dispatch;
                }
                if b == 0.0 {
                    __label = 300;
                    continue 'dispatch;
                }
                f89 = f89/((b).powi(n1));
                return f89;
            }
            300 => {
                f89 = 0.0_f32;
                return f89;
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
    f89
}

#[cfg(test)]
#[allow(unused_mut)]
mod rusty_parity_tests {
    use super::*;

    #[test]
    fn f89_matches_gfortran_oracle_bit_exact() {
        let mut out = String::new();
        // ---- CASE 1 ----
        {
            let mut a_i: i32 = 3i32;
            let mut a_a: f32 = 2.250000_f32;
            let mut a_b: f32 = 1.500000_f32;
            let mut a_m: i32 = 3i32;
            let mut a_n: i32 = 4i32;
            let mut a_x: Vec<f32> = vec![0.0f32; 2048];
            a_x[0] = -1.250000_f32;
            a_x[1] = 3.000000_f32;
            a_x[2] = -1.000000_f32;
            a_x[3] = -1.750000_f32;
            a_x[4] = 2.250000_f32;
            a_x[5] = 2.500000_f32;
            a_x[6] = -1.750000_f32;
            a_x[7] = 0.500000_f32;
            a_x[8] = 2.750000_f32;
            a_x[9] = -2.000000_f32;
            a_x[10] = 2.250000_f32;
            a_x[11] = -2.000000_f32;
            a_x[12] = -0.750000_f32;
            a_x[13] = 3.000000_f32;
            a_x[14] = -3.250000_f32;
            a_x[15] = 2.750000_f32;
            a_x[16] = -3.000000_f32;
            a_x[17] = 2.750000_f32;
            a_x[18] = -3.250000_f32;
            a_x[19] = -2.000000_f32;
            a_x[20] = -3.500000_f32;
            a_x[21] = 2.000000_f32;
            a_x[22] = 1.000000_f32;
            a_x[23] = 0.500000_f32;
            a_x[24] = -3.250000_f32;
            a_x[25] = -3.500000_f32;
            a_x[26] = 0.250000_f32;
            a_x[27] = 0.750000_f32;
            a_x[28] = 1.250000_f32;
            a_x[29] = 1.500000_f32;
            a_x[30] = 1.500000_f32;
            a_x[31] = 0.750000_f32;
            let res_val = f89(a_i, a_a, a_b, a_m, a_n, &a_x);
            out.push_str(&format!("CASE {:2}\n", 1));
            out.push_str(&format!("     RET({:4})={:08X}\n", 1, res_val.to_bits()));
        }
        // ---- CASE 2 ----
        {
            let mut a_i: i32 = 1i32;
            let mut a_a: f32 = -2.000000_f32;
            let mut a_b: f32 = 3.000000_f32;
            let mut a_m: i32 = 1i32;
            let mut a_n: i32 = 3i32;
            let mut a_x: Vec<f32> = vec![0.0f32; 2048];
            a_x[0] = 0.000000_f32;
            a_x[1] = 0.000000_f32;
            a_x[2] = 0.000000_f32;
            a_x[3] = 0.750000_f32;
            a_x[4] = -0.750000_f32;
            a_x[5] = 2.500000_f32;
            a_x[6] = 3.500000_f32;
            a_x[7] = 1.000000_f32;
            a_x[8] = 1.250000_f32;
            a_x[9] = 1.000000_f32;
            a_x[10] = -2.500000_f32;
            a_x[11] = -1.250000_f32;
            a_x[12] = 0.500000_f32;
            a_x[13] = 0.000000_f32;
            a_x[14] = 3.750000_f32;
            a_x[15] = 3.750000_f32;
            a_x[16] = -3.250000_f32;
            a_x[17] = 1.750000_f32;
            a_x[18] = -1.250000_f32;
            a_x[19] = 1.500000_f32;
            a_x[20] = -2.250000_f32;
            a_x[21] = -3.250000_f32;
            a_x[22] = -3.250000_f32;
            a_x[23] = -1.000000_f32;
            a_x[24] = -1.250000_f32;
            a_x[25] = -0.750000_f32;
            a_x[26] = -2.250000_f32;
            a_x[27] = -1.000000_f32;
            a_x[28] = 0.250000_f32;
            a_x[29] = 2.250000_f32;
            a_x[30] = -3.250000_f32;
            a_x[31] = -2.250000_f32;
            let res_val = f89(a_i, a_a, a_b, a_m, a_n, &a_x);
            out.push_str(&format!("CASE {:2}\n", 2));
            out.push_str(&format!("     RET({:4})={:08X}\n", 1, res_val.to_bits()));
        }
        // ---- CASE 3 ----
        {
            let mut a_i: i32 = 2i32;
            let mut a_a: f32 = -0.750000_f32;
            let mut a_b: f32 = 3.750000_f32;
            let mut a_m: i32 = 2i32;
            let mut a_n: i32 = 6i32;
            let mut a_x: Vec<f32> = vec![0.0f32; 2048];
            a_x[0] = 2.500000_f32;
            a_x[1] = -2.000000_f32;
            a_x[2] = -3.750000_f32;
            a_x[3] = -3.750000_f32;
            a_x[4] = 2.250000_f32;
            a_x[5] = -2.250000_f32;
            a_x[6] = 1.000000_f32;
            a_x[7] = 3.500000_f32;
            a_x[8] = 3.000000_f32;
            a_x[9] = -3.000000_f32;
            a_x[10] = 3.250000_f32;
            a_x[11] = -2.250000_f32;
            a_x[12] = 2.000000_f32;
            a_x[13] = -0.250000_f32;
            a_x[14] = 1.000000_f32;
            a_x[15] = 2.000000_f32;
            a_x[16] = 2.750000_f32;
            a_x[17] = -3.500000_f32;
            a_x[18] = -3.250000_f32;
            a_x[19] = 3.250000_f32;
            a_x[20] = 0.750000_f32;
            a_x[21] = -2.250000_f32;
            a_x[22] = 1.500000_f32;
            a_x[23] = 1.750000_f32;
            a_x[24] = 3.250000_f32;
            a_x[25] = 2.000000_f32;
            a_x[26] = 0.750000_f32;
            a_x[27] = 1.750000_f32;
            a_x[28] = 2.500000_f32;
            a_x[29] = -2.250000_f32;
            a_x[30] = -3.500000_f32;
            a_x[31] = -3.000000_f32;
            let res_val = f89(a_i, a_a, a_b, a_m, a_n, &a_x);
            out.push_str(&format!("CASE {:2}\n", 3));
            out.push_str(&format!("     RET({:4})={:08X}\n", 1, res_val.to_bits()));
        }
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/f89.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
