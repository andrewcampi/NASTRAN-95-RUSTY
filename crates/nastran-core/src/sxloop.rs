//! Port of `vendor/nastran95/mis/sxloop.f` (`SUBROUTINE SXLOOP`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

#[allow(unused_mut, unused_variables, unused_assignments, unused_parens, clippy::all)]
fn sxloop_impl(__entry: i32, x: &mut [f32], y: &[f32], n: i32, xx: &mut [f32], yy: &[f32], mpy: &[f32], m: i32) {
    let mut i: i32 = 0i32;
    let mut mm: i32 = 0i32;
    let mut nn: i32 = 0i32;
    let mut __label: i32 = __entry;
    'dispatch: loop {
        match __label {
            0 => {
                nn = n + n;
                i = 1;
                let __do_end_8 = nn;
                let __do_step_8 = 1;
                while (__do_step_8 > 0 && i <= __do_end_8) || (__do_step_8 < 0 && i >= __do_end_8) {
                    x[etch_f77_rt::f_idx(i)] = y[etch_f77_rt::f_idx(i)];
                    i = i + __do_step_8;
                }
                return;
            }
            3000000 => {
                mm = m + m;
                i = 1;
                let __do_end_14 = mm;
                let __do_step_14 = 2;
                while (__do_step_14 > 0 && i <= __do_end_14) || (__do_step_14 < 0 && i >= __do_end_14) {
                    xx[etch_f77_rt::f_idx(i)] = xx[etch_f77_rt::f_idx(i)] - mpy[etch_f77_rt::f_idx(1)]*yy[etch_f77_rt::f_idx(i)] + mpy[etch_f77_rt::f_idx(2)]*yy[etch_f77_rt::f_idx(i+1)];
                    xx[etch_f77_rt::f_idx(i+1)] = xx[etch_f77_rt::f_idx(i+1)] - mpy[etch_f77_rt::f_idx(2)]*yy[etch_f77_rt::f_idx(i)] - mpy[etch_f77_rt::f_idx(1)]*yy[etch_f77_rt::f_idx(i+1)];
                    i = i + __do_step_14;
                }
                return;
            }
            _ => break,
        }
    }
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_parens, clippy::all)]
/// Port of Fortran `SUBROUTINE SXLOOP`.
pub fn sxloop(x: &mut [f32], y: &[f32], n: i32) {
    let mut _unused_xx: [f32; 1] = [0.0f32; 1];
    let mut _unused_yy: [f32; 1] = [0.0f32; 1];
    let mut _unused_mpy: [f32; 1] = [0.0f32; 1];
    sxloop_impl(0, x, y, n, &mut _unused_xx, &_unused_yy, &_unused_mpy, 0i32)
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_parens, clippy::all)]
/// Port of Fortran `ENTRY SLOOP` (inside `SXLOOP`).
pub fn sloop(xx: &mut [f32], yy: &[f32], mpy: &[f32], m: i32) {
    let mut _unused_x: [f32; 1] = [0.0f32; 1];
    let mut _unused_y: [f32; 1] = [0.0f32; 1];
    sxloop_impl(3000000, &mut _unused_x, &_unused_y, 0i32, xx, yy, mpy, m)
}

#[cfg(test)]
#[allow(unused_mut)]
mod rusty_parity_tests {
    use super::*;

    #[test]
    fn sxloop_matches_gfortran_oracle_bit_exact() {
        let mut out = String::new();
        // ---- CASE 1 ----
        {
            let mut a_x: Vec<f32> = vec![0.0f32; 2048];
            a_x[0] = -3.750000_f32;
            a_x[1] = -2.750000_f32;
            a_x[2] = 2.500000_f32;
            a_x[3] = -2.250000_f32;
            a_x[4] = 1.000000_f32;
            a_x[5] = 1.500000_f32;
            a_x[6] = -3.500000_f32;
            a_x[7] = 0.750000_f32;
            a_x[8] = -0.500000_f32;
            a_x[9] = 1.250000_f32;
            a_x[10] = -3.750000_f32;
            a_x[11] = -2.000000_f32;
            a_x[12] = 0.250000_f32;
            a_x[13] = 2.750000_f32;
            a_x[14] = 3.000000_f32;
            a_x[15] = 2.750000_f32;
            a_x[16] = 0.750000_f32;
            a_x[17] = 1.000000_f32;
            a_x[18] = -1.750000_f32;
            a_x[19] = 3.250000_f32;
            a_x[20] = 2.500000_f32;
            a_x[21] = 0.750000_f32;
            a_x[22] = -3.000000_f32;
            a_x[23] = 2.000000_f32;
            a_x[24] = -1.250000_f32;
            a_x[25] = -1.250000_f32;
            a_x[26] = 1.000000_f32;
            a_x[27] = -2.250000_f32;
            a_x[28] = 3.750000_f32;
            a_x[29] = -1.000000_f32;
            a_x[30] = 0.500000_f32;
            a_x[31] = 2.000000_f32;
            let mut a_y: Vec<f32> = vec![0.0f32; 2048];
            a_y[0] = -0.500000_f32;
            a_y[1] = -2.250000_f32;
            a_y[2] = -0.500000_f32;
            a_y[3] = -3.500000_f32;
            a_y[4] = -3.250000_f32;
            a_y[5] = -3.000000_f32;
            a_y[6] = -0.500000_f32;
            a_y[7] = -3.500000_f32;
            a_y[8] = -2.750000_f32;
            a_y[9] = 1.750000_f32;
            a_y[10] = -0.250000_f32;
            a_y[11] = 3.250000_f32;
            a_y[12] = 0.750000_f32;
            a_y[13] = -1.000000_f32;
            a_y[14] = -1.000000_f32;
            a_y[15] = 1.500000_f32;
            a_y[16] = -0.750000_f32;
            a_y[17] = 1.000000_f32;
            a_y[18] = 2.500000_f32;
            a_y[19] = 3.750000_f32;
            a_y[20] = 0.750000_f32;
            a_y[21] = 0.750000_f32;
            a_y[22] = 2.750000_f32;
            a_y[23] = 0.750000_f32;
            a_y[24] = -1.500000_f32;
            a_y[25] = 0.250000_f32;
            a_y[26] = -1.500000_f32;
            a_y[27] = -0.500000_f32;
            a_y[28] = -0.250000_f32;
            a_y[29] = -2.000000_f32;
            a_y[30] = -0.750000_f32;
            a_y[31] = -3.000000_f32;
            let mut a_n: i32 = 4i32;
            sxloop(&mut a_x, &a_y, a_n);
            out.push_str(&format!("CASE {:2}\n", 1));
            for (idx0, &val) in a_x.iter().enumerate() {
                if val == 0.0_f32 { continue; }
                out.push_str(&format!("       X({:4})={:08X}\n", idx0 + 1, val.to_bits()));
            }
        }
        // ---- CASE 2 ----
        {
            let mut a_x: Vec<f32> = vec![0.0f32; 2048];
            a_x[0] = 0.000000_f32;
            a_x[1] = 0.000000_f32;
            a_x[2] = 0.000000_f32;
            a_x[3] = -3.000000_f32;
            a_x[4] = 0.750000_f32;
            a_x[5] = 0.750000_f32;
            a_x[6] = -1.500000_f32;
            a_x[7] = 2.750000_f32;
            a_x[8] = 3.000000_f32;
            a_x[9] = 1.000000_f32;
            a_x[10] = -3.750000_f32;
            a_x[11] = 1.750000_f32;
            a_x[12] = 3.250000_f32;
            a_x[13] = 1.000000_f32;
            a_x[14] = -0.500000_f32;
            a_x[15] = 2.250000_f32;
            a_x[16] = 2.250000_f32;
            a_x[17] = 1.750000_f32;
            a_x[18] = 1.500000_f32;
            a_x[19] = -1.000000_f32;
            a_x[20] = 3.250000_f32;
            a_x[21] = 1.000000_f32;
            a_x[22] = -2.250000_f32;
            a_x[23] = -0.250000_f32;
            a_x[24] = 1.500000_f32;
            a_x[25] = -3.000000_f32;
            a_x[26] = -1.500000_f32;
            a_x[27] = -2.250000_f32;
            a_x[28] = 3.250000_f32;
            a_x[29] = -3.500000_f32;
            a_x[30] = 2.750000_f32;
            a_x[31] = 0.750000_f32;
            let mut a_y: Vec<f32> = vec![0.0f32; 2048];
            a_y[0] = 0.000000_f32;
            a_y[1] = 0.000000_f32;
            a_y[2] = 0.000000_f32;
            a_y[3] = 2.250000_f32;
            a_y[4] = 1.500000_f32;
            a_y[5] = -2.000000_f32;
            a_y[6] = -3.000000_f32;
            a_y[7] = 1.000000_f32;
            a_y[8] = 2.500000_f32;
            a_y[9] = 0.250000_f32;
            a_y[10] = -2.750000_f32;
            a_y[11] = -2.750000_f32;
            a_y[12] = 1.000000_f32;
            a_y[13] = 3.500000_f32;
            a_y[14] = 0.250000_f32;
            a_y[15] = -0.750000_f32;
            a_y[16] = -3.250000_f32;
            a_y[17] = 1.250000_f32;
            a_y[18] = -3.250000_f32;
            a_y[19] = -1.250000_f32;
            a_y[20] = -3.500000_f32;
            a_y[21] = -3.250000_f32;
            a_y[22] = 3.250000_f32;
            a_y[23] = 0.250000_f32;
            a_y[24] = -3.250000_f32;
            a_y[25] = -2.250000_f32;
            a_y[26] = 3.000000_f32;
            a_y[27] = 0.500000_f32;
            a_y[28] = -1.500000_f32;
            a_y[29] = -1.000000_f32;
            a_y[30] = -1.000000_f32;
            a_y[31] = -1.500000_f32;
            let mut a_n: i32 = 3i32;
            sxloop(&mut a_x, &a_y, a_n);
            out.push_str(&format!("CASE {:2}\n", 2));
            for (idx0, &val) in a_x.iter().enumerate() {
                if val == 0.0_f32 { continue; }
                out.push_str(&format!("       X({:4})={:08X}\n", idx0 + 1, val.to_bits()));
            }
        }
        // ---- CASE 3 ----
        {
            let mut a_x: Vec<f32> = vec![0.0f32; 2048];
            a_x[0] = -3.500000_f32;
            a_x[1] = 2.000000_f32;
            a_x[2] = 2.750000_f32;
            a_x[3] = -1.500000_f32;
            a_x[4] = 1.000000_f32;
            a_x[5] = -3.250000_f32;
            a_x[6] = -3.500000_f32;
            a_x[7] = -0.500000_f32;
            a_x[8] = 2.500000_f32;
            a_x[9] = -2.000000_f32;
            a_x[10] = -2.500000_f32;
            a_x[11] = 2.250000_f32;
            a_x[12] = 2.250000_f32;
            a_x[13] = 3.250000_f32;
            a_x[14] = -1.000000_f32;
            a_x[15] = -0.500000_f32;
            a_x[16] = -2.000000_f32;
            a_x[17] = -0.750000_f32;
            a_x[18] = -3.250000_f32;
            a_x[19] = -1.750000_f32;
            a_x[20] = 1.500000_f32;
            a_x[21] = 1.250000_f32;
            a_x[22] = -0.500000_f32;
            a_x[23] = 3.500000_f32;
            a_x[24] = -1.500000_f32;
            a_x[25] = 0.500000_f32;
            a_x[26] = -2.750000_f32;
            a_x[27] = -2.250000_f32;
            a_x[28] = -2.500000_f32;
            a_x[29] = 2.000000_f32;
            a_x[30] = 2.250000_f32;
            a_x[31] = -0.750000_f32;
            let mut a_y: Vec<f32> = vec![0.0f32; 2048];
            a_y[0] = -2.750000_f32;
            a_y[1] = -1.000000_f32;
            a_y[2] = -3.500000_f32;
            a_y[3] = 2.500000_f32;
            a_y[4] = 3.750000_f32;
            a_y[5] = -2.750000_f32;
            a_y[6] = -1.500000_f32;
            a_y[7] = 3.000000_f32;
            a_y[8] = 0.750000_f32;
            a_y[9] = 2.250000_f32;
            a_y[10] = 0.250000_f32;
            a_y[11] = -2.000000_f32;
            a_y[12] = -0.500000_f32;
            a_y[13] = -3.500000_f32;
            a_y[14] = -3.750000_f32;
            a_y[15] = 3.500000_f32;
            a_y[16] = -3.250000_f32;
            a_y[17] = 3.000000_f32;
            a_y[18] = 2.000000_f32;
            a_y[19] = 3.250000_f32;
            a_y[20] = -3.500000_f32;
            a_y[21] = -3.750000_f32;
            a_y[22] = -3.500000_f32;
            a_y[23] = -0.750000_f32;
            a_y[24] = -2.250000_f32;
            a_y[25] = 2.500000_f32;
            a_y[26] = -1.500000_f32;
            a_y[27] = 1.500000_f32;
            a_y[28] = -2.500000_f32;
            a_y[29] = 3.000000_f32;
            a_y[30] = -1.250000_f32;
            a_y[31] = -0.250000_f32;
            let mut a_n: i32 = 6i32;
            sxloop(&mut a_x, &a_y, a_n);
            out.push_str(&format!("CASE {:2}\n", 3));
            for (idx0, &val) in a_x.iter().enumerate() {
                if val == 0.0_f32 { continue; }
                out.push_str(&format!("       X({:4})={:08X}\n", idx0 + 1, val.to_bits()));
            }
        }
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/sxloop.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
