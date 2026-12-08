//! Port of `vendor/nastran95/mis/mpyl.f` (`SUBROUTINE MPYL`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

#[allow(unused_mut, unused_variables, unused_assignments, unused_parens, clippy::all)]
fn mpyl_impl(__entry: i32, a: &[f32], b: &[f32], ncola: i32, nrowa: i32, ncolb: i32, c: &mut [f32], x: &mut [f32], y: &mut [f32], vect: &mut [f32], d: &[f32]) {
    let mut l: i32 = 0i32;
    let mut m: i32 = 0i32;
    let mut n: i32 = 0i32;
    let mut w: f32 = 0.0f32;
    let mut __label: i32 = __entry;
    'dispatch: loop {
        match __label {
            0 => {
                n = 1;
                let __do_end_12 = ncolb;
                let __do_step_12 = 1;
                while (__do_step_12 > 0 && n <= __do_end_12) || (__do_step_12 < 0 && n >= __do_end_12) {
                    l = 1;
                    let __do_end_13 = nrowa;
                    let __do_step_13 = 1;
                    while (__do_step_13 > 0 && l <= __do_end_13) || (__do_step_13 < 0 && l >= __do_end_13) {
                        c[etch_f77_rt::f_idx2(n, l, ncolb)] = 0.0_f32;
                        m = 1;
                        let __do_end_15 = ncola;
                        let __do_step_15 = 1;
                        while (__do_step_15 > 0 && m <= __do_end_15) || (__do_step_15 < 0 && m >= __do_end_15) {
                            c[etch_f77_rt::f_idx2(n, l, ncolb)] = c[etch_f77_rt::f_idx2(n, l, ncolb)]+b[etch_f77_rt::f_idx2(n, m, ncolb)]*a[etch_f77_rt::f_idx2(m, l, ncola)];
                            m = m + __do_step_15;
                        }
                        l = l + __do_step_13;
                    }
                    n = n + __do_step_12;
                }
                return;
            }
            3000000 => {
                // ================
                // NORMALIZE X VECTOR
                y[etch_f77_rt::f_idx(1)] = x[etch_f77_rt::f_idx(1)]*x[etch_f77_rt::f_idx(1)]+x[etch_f77_rt::f_idx(2)]*x[etch_f77_rt::f_idx(2)]+x[etch_f77_rt::f_idx(3)]*x[etch_f77_rt::f_idx(3)];
                if y[etch_f77_rt::f_idx(1)] == 0.0 {
                    __label = 15;
                    continue 'dispatch;
                }
                w = 1.0_f32/f32::sqrt(y[etch_f77_rt::f_idx(1)]);
                x[etch_f77_rt::f_idx(1)] = x[etch_f77_rt::f_idx(1)]*w;
                x[etch_f77_rt::f_idx(2)] = x[etch_f77_rt::f_idx(2)]*w;
                x[etch_f77_rt::f_idx(3)] = x[etch_f77_rt::f_idx(3)]*w;
                __label = 15;
            }
            15 => {
                return;
            }
            3000001 => {
                // ======================
                // CROSS PRODUCT
                vect[etch_f77_rt::f_idx(1)] = x[etch_f77_rt::f_idx(2)]*y[etch_f77_rt::f_idx(3)]-x[etch_f77_rt::f_idx(3)]*y[etch_f77_rt::f_idx(2)];
                vect[etch_f77_rt::f_idx(2)] = y[etch_f77_rt::f_idx(1)]*x[etch_f77_rt::f_idx(3)]-x[etch_f77_rt::f_idx(1)]*y[etch_f77_rt::f_idx(3)];
                vect[etch_f77_rt::f_idx(3)] = x[etch_f77_rt::f_idx(1)]*y[etch_f77_rt::f_idx(2)]-y[etch_f77_rt::f_idx(1)]*x[etch_f77_rt::f_idx(2)];
                return;
            }
            3000002 => {
                n = 1;
                let __do_end_47 = ncolb;
                let __do_step_47 = 1;
                while (__do_step_47 > 0 && n <= __do_end_47) || (__do_step_47 < 0 && n >= __do_end_47) {
                    l = 1;
                    let __do_end_48 = nrowa;
                    let __do_step_48 = 1;
                    while (__do_step_48 > 0 && l <= __do_end_48) || (__do_step_48 < 0 && l >= __do_end_48) {
                        c[etch_f77_rt::f_idx2(n, l, ncolb)] = 0.0_f32;
                        m = 1;
                        let __do_end_50 = ncola;
                        let __do_step_50 = 1;
                        while (__do_step_50 > 0 && m <= __do_end_50) || (__do_step_50 < 0 && m >= __do_end_50) {
                            c[etch_f77_rt::f_idx2(n, l, ncolb)] = c[etch_f77_rt::f_idx2(n, l, ncolb)]+d[etch_f77_rt::f_idx2(l, m, nrowa)]*b[etch_f77_rt::f_idx2(n, m, ncolb)];
                            m = m + __do_step_50;
                        }
                        l = l + __do_step_48;
                    }
                    n = n + __do_step_47;
                }
                return;
            }
            _ => break,
        }
    }
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_parens, clippy::all)]
/// Port of Fortran `SUBROUTINE MPYL`.
pub fn mpyl(a: &[f32], b: &[f32], ncola: i32, nrowa: i32, ncolb: i32, c: &mut [f32]) {
    let mut _unused_x: [f32; 1] = [0.0f32; 1];
    let mut _unused_y: [f32; 1] = [0.0f32; 1];
    let mut _unused_vect: [f32; 1] = [0.0f32; 1];
    let mut _unused_d: [f32; 1] = [0.0f32; 1];
    mpyl_impl(0, a, b, ncola, nrowa, ncolb, c, &mut _unused_x, &mut _unused_y, &mut _unused_vect, &_unused_d)
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_parens, clippy::all)]
/// Port of Fortran `ENTRY NORM` (inside `MPYL`).
pub fn norm(x: &mut [f32], y: &mut [f32]) {
    let mut _unused_a: [f32; 1] = [0.0f32; 1];
    let mut _unused_b: [f32; 1] = [0.0f32; 1];
    let mut _unused_c: [f32; 1] = [0.0f32; 1];
    let mut _unused_vect: [f32; 1] = [0.0f32; 1];
    let mut _unused_d: [f32; 1] = [0.0f32; 1];
    mpyl_impl(3000000, &_unused_a, &_unused_b, 0i32, 0i32, 0i32, &mut _unused_c, x, y, &mut _unused_vect, &_unused_d)
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_parens, clippy::all)]
/// Port of Fortran `ENTRY CROSS` (inside `MPYL`).
pub fn cross(x: &mut [f32], y: &mut [f32], vect: &mut [f32]) {
    let mut _unused_a: [f32; 1] = [0.0f32; 1];
    let mut _unused_b: [f32; 1] = [0.0f32; 1];
    let mut _unused_c: [f32; 1] = [0.0f32; 1];
    let mut _unused_d: [f32; 1] = [0.0f32; 1];
    mpyl_impl(3000001, &_unused_a, &_unused_b, 0i32, 0i32, 0i32, &mut _unused_c, x, y, vect, &_unused_d)
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_parens, clippy::all)]
/// Port of Fortran `ENTRY MPYLT` (inside `MPYL`).
pub fn mpylt(d: &[f32], b: &[f32], ncola: i32, nrowa: i32, ncolb: i32, c: &mut [f32]) {
    let mut _unused_a: [f32; 1] = [0.0f32; 1];
    let mut _unused_x: [f32; 1] = [0.0f32; 1];
    let mut _unused_y: [f32; 1] = [0.0f32; 1];
    let mut _unused_vect: [f32; 1] = [0.0f32; 1];
    mpyl_impl(3000002, &_unused_a, b, ncola, nrowa, ncolb, c, &mut _unused_x, &mut _unused_y, &mut _unused_vect, d)
}

#[cfg(test)]
#[allow(unused_mut)]
mod rusty_parity_tests {
    use super::*;

    #[test]
    fn mpyl_matches_gfortran_oracle_bit_exact() {
        let mut out = String::new();
        // ---- CASE 1 ----
        {
            let mut a_a: Vec<f32> = vec![1.0_f32; 2048];
            a_a[0] = 0.750000_f32;
            a_a[1] = 3.000000_f32;
            a_a[2] = -3.500000_f32;
            a_a[3] = 2.500000_f32;
            a_a[4] = 1.250000_f32;
            a_a[5] = -1.500000_f32;
            a_a[6] = -1.250000_f32;
            a_a[7] = 3.500000_f32;
            a_a[8] = 3.750000_f32;
            a_a[9] = -2.250000_f32;
            a_a[10] = -1.750000_f32;
            a_a[11] = -1.000000_f32;
            a_a[12] = 0.750000_f32;
            a_a[13] = -0.250000_f32;
            a_a[14] = -2.000000_f32;
            a_a[15] = 0.500000_f32;
            a_a[16] = -0.500000_f32;
            a_a[17] = 1.000000_f32;
            a_a[18] = -3.750000_f32;
            a_a[19] = 3.000000_f32;
            a_a[20] = -0.250000_f32;
            a_a[21] = 3.000000_f32;
            a_a[22] = 1.500000_f32;
            a_a[23] = -0.500000_f32;
            a_a[24] = 2.500000_f32;
            a_a[25] = 3.750000_f32;
            a_a[26] = 2.000000_f32;
            a_a[27] = 0.250000_f32;
            a_a[28] = 0.750000_f32;
            a_a[29] = 0.750000_f32;
            a_a[30] = -2.000000_f32;
            a_a[31] = -1.250000_f32;
            let mut a_b: Vec<f32> = vec![1.0_f32; 2048];
            a_b[0] = 2.750000_f32;
            a_b[1] = -0.750000_f32;
            a_b[2] = -0.250000_f32;
            a_b[3] = 0.500000_f32;
            a_b[4] = 3.750000_f32;
            a_b[5] = -1.500000_f32;
            a_b[6] = -1.750000_f32;
            a_b[7] = -1.000000_f32;
            a_b[8] = 3.500000_f32;
            a_b[9] = -2.500000_f32;
            a_b[10] = 1.500000_f32;
            a_b[11] = 0.500000_f32;
            a_b[12] = 2.750000_f32;
            a_b[13] = -1.500000_f32;
            a_b[14] = 0.750000_f32;
            a_b[15] = 2.750000_f32;
            a_b[16] = 0.750000_f32;
            a_b[17] = -3.000000_f32;
            a_b[18] = 1.000000_f32;
            a_b[19] = 0.250000_f32;
            a_b[20] = -3.750000_f32;
            a_b[21] = 1.000000_f32;
            a_b[22] = -1.750000_f32;
            a_b[23] = 0.250000_f32;
            a_b[24] = 1.750000_f32;
            a_b[25] = -3.750000_f32;
            a_b[26] = -0.250000_f32;
            a_b[27] = -3.000000_f32;
            a_b[28] = -1.750000_f32;
            a_b[29] = 0.250000_f32;
            a_b[30] = 3.250000_f32;
            a_b[31] = -2.500000_f32;
            let mut a_ncola: i32 = 1i32;
            let mut a_nrowa: i32 = 1i32;
            let mut a_ncolb: i32 = 1i32;
            let mut a_c: Vec<f32> = vec![1.0_f32; 2048];
            a_c[0] = 1.000000_f32;
            a_c[1] = 3.750000_f32;
            a_c[2] = -1.250000_f32;
            a_c[3] = 1.250000_f32;
            a_c[4] = -3.000000_f32;
            a_c[5] = 2.500000_f32;
            a_c[6] = -2.000000_f32;
            a_c[7] = -0.750000_f32;
            a_c[8] = 1.750000_f32;
            a_c[9] = -2.250000_f32;
            a_c[10] = 2.250000_f32;
            a_c[11] = -3.250000_f32;
            a_c[12] = 0.750000_f32;
            a_c[13] = 0.750000_f32;
            a_c[14] = -1.250000_f32;
            a_c[15] = -2.250000_f32;
            a_c[16] = 0.500000_f32;
            a_c[17] = 3.250000_f32;
            a_c[18] = -1.750000_f32;
            a_c[19] = -3.500000_f32;
            a_c[20] = -0.500000_f32;
            a_c[21] = 1.500000_f32;
            a_c[22] = 0.250000_f32;
            a_c[23] = -1.250000_f32;
            a_c[24] = 2.000000_f32;
            a_c[25] = 2.250000_f32;
            a_c[26] = -1.500000_f32;
            a_c[27] = -2.000000_f32;
            a_c[28] = -2.250000_f32;
            a_c[29] = -0.500000_f32;
            a_c[30] = 0.500000_f32;
            a_c[31] = 3.750000_f32;
            mpyl(&a_a, &a_b, a_ncola, a_nrowa, a_ncolb, &mut a_c);
            out.push_str(&format!("CASE {:2}\n", 1));
            for (idx0, &val) in a_c.iter().enumerate() {
                if val == 0.0_f32 { continue; }
                out.push_str(&format!("       C({:4})={:08X}\n", idx0 + 1, val.to_bits()));
            }
        }
        // ---- CASE 2 ----
        {
            let mut a_a: Vec<f32> = vec![1.0_f32; 2048];
            a_a[0] = -2.750000_f32;
            a_a[1] = 1.750000_f32;
            a_a[2] = 0.750000_f32;
            a_a[3] = -1.000000_f32;
            a_a[4] = -1.750000_f32;
            a_a[5] = 0.750000_f32;
            a_a[6] = 3.750000_f32;
            a_a[7] = -0.500000_f32;
            a_a[8] = 2.250000_f32;
            a_a[9] = 2.000000_f32;
            a_a[10] = -2.500000_f32;
            a_a[11] = 1.750000_f32;
            a_a[12] = -1.750000_f32;
            a_a[13] = 1.250000_f32;
            a_a[14] = 3.000000_f32;
            a_a[15] = 0.250000_f32;
            a_a[16] = 2.250000_f32;
            a_a[17] = -2.000000_f32;
            a_a[18] = 2.250000_f32;
            a_a[19] = 0.250000_f32;
            a_a[20] = 2.000000_f32;
            a_a[21] = 0.250000_f32;
            a_a[22] = 0.500000_f32;
            a_a[23] = 3.500000_f32;
            a_a[24] = 2.500000_f32;
            a_a[25] = 2.750000_f32;
            a_a[26] = 3.250000_f32;
            a_a[27] = -1.000000_f32;
            a_a[28] = -1.000000_f32;
            a_a[29] = -3.250000_f32;
            a_a[30] = 0.750000_f32;
            a_a[31] = -3.750000_f32;
            let mut a_b: Vec<f32> = vec![1.0_f32; 2048];
            a_b[0] = 2.500000_f32;
            a_b[1] = -2.750000_f32;
            a_b[2] = -3.250000_f32;
            a_b[3] = 2.750000_f32;
            a_b[4] = 3.250000_f32;
            a_b[5] = 1.500000_f32;
            a_b[6] = 3.250000_f32;
            a_b[7] = 0.750000_f32;
            a_b[8] = 0.250000_f32;
            a_b[9] = -0.750000_f32;
            a_b[10] = -2.000000_f32;
            a_b[11] = 1.750000_f32;
            a_b[12] = -3.250000_f32;
            a_b[13] = -2.500000_f32;
            a_b[14] = -3.000000_f32;
            a_b[15] = 1.750000_f32;
            a_b[16] = 1.000000_f32;
            a_b[17] = 2.750000_f32;
            a_b[18] = -2.500000_f32;
            a_b[19] = -1.500000_f32;
            a_b[20] = -1.250000_f32;
            a_b[21] = -2.750000_f32;
            a_b[22] = 3.250000_f32;
            a_b[23] = 2.250000_f32;
            a_b[24] = 1.250000_f32;
            a_b[25] = 3.000000_f32;
            a_b[26] = 1.750000_f32;
            a_b[27] = 0.250000_f32;
            a_b[28] = -0.750000_f32;
            a_b[29] = -1.000000_f32;
            a_b[30] = -2.250000_f32;
            a_b[31] = 0.750000_f32;
            let mut a_ncola: i32 = 2i32;
            let mut a_nrowa: i32 = 2i32;
            let mut a_ncolb: i32 = 2i32;
            let mut a_c: Vec<f32> = vec![1.0_f32; 2048];
            a_c[0] = -3.250000_f32;
            a_c[1] = 3.250000_f32;
            a_c[2] = -1.250000_f32;
            a_c[3] = -1.500000_f32;
            a_c[4] = 0.250000_f32;
            a_c[5] = -3.250000_f32;
            a_c[6] = -1.750000_f32;
            a_c[7] = 0.250000_f32;
            a_c[8] = 3.750000_f32;
            a_c[9] = 3.500000_f32;
            a_c[10] = -1.750000_f32;
            a_c[11] = 2.750000_f32;
            a_c[12] = -3.250000_f32;
            a_c[13] = -2.750000_f32;
            a_c[14] = 2.250000_f32;
            a_c[15] = 1.250000_f32;
            a_c[16] = -3.500000_f32;
            a_c[17] = -2.000000_f32;
            a_c[18] = -2.000000_f32;
            a_c[19] = 2.250000_f32;
            a_c[20] = -3.500000_f32;
            a_c[21] = 1.000000_f32;
            a_c[22] = 2.500000_f32;
            a_c[23] = -0.500000_f32;
            a_c[24] = -1.000000_f32;
            a_c[25] = 3.250000_f32;
            a_c[26] = -2.000000_f32;
            a_c[27] = 0.750000_f32;
            a_c[28] = 0.500000_f32;
            a_c[29] = 0.500000_f32;
            a_c[30] = -2.500000_f32;
            a_c[31] = -1.500000_f32;
            mpyl(&a_a, &a_b, a_ncola, a_nrowa, a_ncolb, &mut a_c);
            out.push_str(&format!("CASE {:2}\n", 2));
            for (idx0, &val) in a_c.iter().enumerate() {
                if val == 0.0_f32 { continue; }
                out.push_str(&format!("       C({:4})={:08X}\n", idx0 + 1, val.to_bits()));
            }
        }
        // ---- CASE 3 ----
        {
            let mut a_a: Vec<f32> = vec![1.0_f32; 2048];
            a_a[0] = -1.250000_f32;
            a_a[1] = -2.000000_f32;
            a_a[2] = 1.500000_f32;
            a_a[3] = -0.250000_f32;
            a_a[4] = -2.250000_f32;
            a_a[5] = -2.000000_f32;
            a_a[6] = -1.000000_f32;
            a_a[7] = 3.000000_f32;
            a_a[8] = -2.750000_f32;
            a_a[9] = -2.500000_f32;
            a_a[10] = -0.750000_f32;
            a_a[11] = -2.500000_f32;
            a_a[12] = 0.750000_f32;
            a_a[13] = 0.750000_f32;
            a_a[14] = -3.750000_f32;
            a_a[15] = 1.750000_f32;
            a_a[16] = -3.000000_f32;
            a_a[17] = 0.750000_f32;
            a_a[18] = 2.750000_f32;
            a_a[19] = 3.750000_f32;
            a_a[20] = 2.750000_f32;
            a_a[21] = 0.750000_f32;
            a_a[22] = -2.750000_f32;
            a_a[23] = 1.750000_f32;
            a_a[24] = 1.750000_f32;
            a_a[25] = -1.500000_f32;
            a_a[26] = -0.750000_f32;
            a_a[27] = -3.250000_f32;
            a_a[28] = 3.500000_f32;
            a_a[29] = -1.250000_f32;
            a_a[30] = 3.000000_f32;
            a_a[31] = -3.500000_f32;
            let mut a_b: Vec<f32> = vec![1.0_f32; 2048];
            a_b[0] = -2.500000_f32;
            a_b[1] = -0.500000_f32;
            a_b[2] = 1.500000_f32;
            a_b[3] = -1.750000_f32;
            a_b[4] = -0.500000_f32;
            a_b[5] = 2.500000_f32;
            a_b[6] = -2.750000_f32;
            a_b[7] = 0.250000_f32;
            a_b[8] = 3.750000_f32;
            a_b[9] = 0.750000_f32;
            a_b[10] = -2.250000_f32;
            a_b[11] = 1.750000_f32;
            a_b[12] = -1.250000_f32;
            a_b[13] = 2.250000_f32;
            a_b[14] = -3.750000_f32;
            a_b[15] = -2.000000_f32;
            a_b[16] = 3.000000_f32;
            a_b[17] = 3.500000_f32;
            a_b[18] = -0.500000_f32;
            a_b[19] = -3.250000_f32;
            a_b[20] = 1.750000_f32;
            a_b[21] = -1.250000_f32;
            a_b[22] = 3.750000_f32;
            a_b[23] = 1.000000_f32;
            a_b[24] = 1.750000_f32;
            a_b[25] = 1.250000_f32;
            a_b[26] = 0.750000_f32;
            a_b[27] = 1.000000_f32;
            a_b[28] = 2.000000_f32;
            a_b[29] = -3.500000_f32;
            a_b[30] = 1.000000_f32;
            a_b[31] = -3.000000_f32;
            let mut a_ncola: i32 = 2i32;
            let mut a_nrowa: i32 = 2i32;
            let mut a_ncolb: i32 = 2i32;
            let mut a_c: Vec<f32> = vec![1.0_f32; 2048];
            a_c[0] = -0.500000_f32;
            a_c[1] = 1.500000_f32;
            a_c[2] = 0.250000_f32;
            a_c[3] = 3.000000_f32;
            a_c[4] = -2.750000_f32;
            a_c[5] = -2.750000_f32;
            a_c[6] = -0.250000_f32;
            a_c[7] = 2.500000_f32;
            a_c[8] = 0.750000_f32;
            a_c[9] = 1.250000_f32;
            a_c[10] = 0.500000_f32;
            a_c[11] = -2.250000_f32;
            a_c[12] = -3.250000_f32;
            a_c[13] = 0.750000_f32;
            a_c[14] = 3.250000_f32;
            a_c[15] = 0.250000_f32;
            a_c[16] = 0.250000_f32;
            a_c[17] = -3.750000_f32;
            a_c[18] = -2.750000_f32;
            a_c[19] = -3.250000_f32;
            a_c[20] = 0.250000_f32;
            a_c[21] = -0.750000_f32;
            a_c[22] = -2.250000_f32;
            a_c[23] = -1.500000_f32;
            a_c[24] = -1.250000_f32;
            a_c[25] = -1.750000_f32;
            a_c[26] = -3.750000_f32;
            a_c[27] = 0.750000_f32;
            a_c[28] = 0.500000_f32;
            a_c[29] = 3.250000_f32;
            a_c[30] = -2.250000_f32;
            a_c[31] = -3.750000_f32;
            mpyl(&a_a, &a_b, a_ncola, a_nrowa, a_ncolb, &mut a_c);
            out.push_str(&format!("CASE {:2}\n", 3));
            for (idx0, &val) in a_c.iter().enumerate() {
                if val == 0.0_f32 { continue; }
                out.push_str(&format!("       C({:4})={:08X}\n", idx0 + 1, val.to_bits()));
            }
        }
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/mpyl.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
