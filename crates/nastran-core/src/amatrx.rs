//! Port of `vendor/nastran95/mis/amatrx.f` (`SUBROUTINE AMATRX`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

#[allow(unused_mut, unused_variables, unused_assignments, clippy::all)]
/// Port of Fortran `SUBROUTINE AMATRX`.
pub fn amatrx(d: &mut [f32], v: f32, c: f32, ca: f32, ca2: f32, va: f32, dm: f32, db: f32, yi: &[f32]) {
    let mut i: i32 = 0i32;
    let mut j: i32 = 0i32;
    // ------------------------------------------------------------------
    d[etch_f77_rt::f_idx2(1, 1, 10)] = dm * (ca2*yi[etch_f77_rt::f_idx2(1, 1, 6)] + 2.0_f32*va*yi[etch_f77_rt::f_idx2(2, 1, 6)] + yi[etch_f77_rt::f_idx2(3, 1, 6)]);
    d[etch_f77_rt::f_idx2(2, 1, 10)] = dm * (ca2*yi[etch_f77_rt::f_idx2(1, 2, 6)] + 2.0_f32*va*yi[etch_f77_rt::f_idx2(2, 2, 6)] + yi[etch_f77_rt::f_idx2(3, 2, 6)]);
    d[etch_f77_rt::f_idx2(3, 1, 10)] = dm * (ca2*yi[etch_f77_rt::f_idx2(1, 3, 6)] + 2.0_f32*va*yi[etch_f77_rt::f_idx2(2, 3, 6)] + yi[etch_f77_rt::f_idx2(3, 3, 6)]);
    d[etch_f77_rt::f_idx2(4, 1, 10)] = dm * (ca2*yi[etch_f77_rt::f_idx2(1, 4, 6)] + 2.0_f32*va*yi[etch_f77_rt::f_idx2(2, 4, 6)] + yi[etch_f77_rt::f_idx2(3, 4, 6)]);
    d[etch_f77_rt::f_idx2(5, 1, 10)] = dm * (ca2*yi[etch_f77_rt::f_idx2(1, 5, 6)] + 2.0_f32*va*yi[etch_f77_rt::f_idx2(2, 5, 6)] + yi[etch_f77_rt::f_idx2(3, 5, 6)]);
    d[etch_f77_rt::f_idx2(6, 1, 10)] = dm * (ca2*yi[etch_f77_rt::f_idx2(1, 6, 6)] + 2.0_f32*va*yi[etch_f77_rt::f_idx2(2, 6, 6)] + yi[etch_f77_rt::f_idx2(3, 6, 6)]);
    d[etch_f77_rt::f_idx2(7, 1, 10)] = dm * (va*yi[etch_f77_rt::f_idx2(4, 1, 6)] + yi[etch_f77_rt::f_idx2(5, 1, 6)]);
    d[etch_f77_rt::f_idx2(8, 1, 10)] = dm * (ca*yi[etch_f77_rt::f_idx2(1, 1, 6)] + va*yi[etch_f77_rt::f_idx2(4, 2, 6)] + v*yi[etch_f77_rt::f_idx2(2, 1, 6)] + yi[etch_f77_rt::f_idx2(5, 2, 6)]);
    d[etch_f77_rt::f_idx2(9, 1, 10)] = dm * (2.0_f32*ca*yi[etch_f77_rt::f_idx2(1, 2, 6)] + va*yi[etch_f77_rt::f_idx2(4, 3, 6)] + 2.0_f32*v*yi[etch_f77_rt::f_idx2(2, 2, 6)] + yi[etch_f77_rt::f_idx2(5, 3, 6)]);
    d[etch_f77_rt::f_idx2(10, 1, 10)] = dm * (3.0_f32*ca*yi[etch_f77_rt::f_idx2(1, 3, 6)] + va*yi[etch_f77_rt::f_idx2(4, 4, 6)] + 3.0_f32*v*yi[etch_f77_rt::f_idx2(2, 3, 6)] + yi[etch_f77_rt::f_idx2(5, 4, 6)]);
    d[etch_f77_rt::f_idx2(2, 2, 10)] = db * yi[etch_f77_rt::f_idx2(6, 1, 6)] + d[etch_f77_rt::f_idx2(3, 1, 10)];
    d[etch_f77_rt::f_idx2(3, 2, 10)] = db * (2.0_f32*v*yi[etch_f77_rt::f_idx2(4, 1, 6)] + 2.0_f32*yi[etch_f77_rt::f_idx2(6, 2, 6)]) + d[etch_f77_rt::f_idx2(4, 1, 10)];
    d[etch_f77_rt::f_idx2(4, 2, 10)] = db * (6.0_f32*v*yi[etch_f77_rt::f_idx2(4, 2, 6)] + 3.0_f32*yi[etch_f77_rt::f_idx2(6, 3, 6)]) + d[etch_f77_rt::f_idx2(5, 1, 10)];
    d[etch_f77_rt::f_idx2(5, 2, 10)] = db * (12.0_f32*v*yi[etch_f77_rt::f_idx2(4, 3, 6)] + 4.0_f32*yi[etch_f77_rt::f_idx2(6, 4, 6)]) + d[etch_f77_rt::f_idx2(6, 1, 10)];
    d[etch_f77_rt::f_idx2(6, 2, 10)] = dm * (ca2*yi[etch_f77_rt::f_idx2(1, 7, 6)] + 2.0_f32*va*yi[etch_f77_rt::f_idx2(2, 7, 6)] + yi[etch_f77_rt::f_idx2(3, 7, 6)]) + db * (20.0_f32*v*yi[etch_f77_rt::f_idx2(4, 4, 6)] + 5.0_f32*yi[etch_f77_rt::f_idx2(6, 5, 6)]);
    d[etch_f77_rt::f_idx2(7, 2, 10)] = dm * (va*yi[etch_f77_rt::f_idx2(4, 2, 6)] + yi[etch_f77_rt::f_idx2(5, 2, 6)]);
    d[etch_f77_rt::f_idx2(8, 2, 10)] = dm * (ca*yi[etch_f77_rt::f_idx2(1, 2, 6)] + va*yi[etch_f77_rt::f_idx2(4, 3, 6)] + v*yi[etch_f77_rt::f_idx2(2, 2, 6)] + yi[etch_f77_rt::f_idx2(5, 3, 6)]);
    d[etch_f77_rt::f_idx2(9, 2, 10)] = dm * (2.0_f32*ca*yi[etch_f77_rt::f_idx2(1, 3, 6)] + va*yi[etch_f77_rt::f_idx2(4, 4, 6)] + 2.0_f32*v*yi[etch_f77_rt::f_idx2(2, 3, 6)] + yi[etch_f77_rt::f_idx2(5, 4, 6)]);
    d[etch_f77_rt::f_idx2(10, 2, 10)] = dm * (3.0_f32*ca*yi[etch_f77_rt::f_idx2(1, 4, 6)] + va*yi[etch_f77_rt::f_idx2(4, 5, 6)] + 3.0_f32*v*yi[etch_f77_rt::f_idx2(2, 4, 6)] + yi[etch_f77_rt::f_idx2(5, 5, 6)]);
    d[etch_f77_rt::f_idx2(3, 3, 10)] = db * 4.0_f32*(c*yi[etch_f77_rt::f_idx2(1, 1, 6)] + 2.0_f32*v*yi[etch_f77_rt::f_idx2(4, 2, 6)] + yi[etch_f77_rt::f_idx2(6, 3, 6)]) + d[etch_f77_rt::f_idx2(5, 1, 10)];
    d[etch_f77_rt::f_idx2(4, 3, 10)] = db * 6.0_f32*(2.0_f32*c*yi[etch_f77_rt::f_idx2(1, 2, 6)] + 3.0_f32*v*yi[etch_f77_rt::f_idx2(4, 3, 6)] + yi[etch_f77_rt::f_idx2(6, 4, 6)])+d[etch_f77_rt::f_idx2(6, 1, 10)];
    d[etch_f77_rt::f_idx2(5, 3, 10)] = dm * (ca2*yi[etch_f77_rt::f_idx2(1, 7, 6)] + 2.0_f32*va*yi[etch_f77_rt::f_idx2(2, 7, 6)] + yi[etch_f77_rt::f_idx2(3, 7, 6)]) + db * 2.0_f32*(12.0_f32*c*yi[etch_f77_rt::f_idx2(1, 3, 6)]+ 16.0_f32*v*yi[etch_f77_rt::f_idx2(4, 4, 6)]+ 4.0_f32*yi[etch_f77_rt::f_idx2(6, 5, 6)]);
    d[etch_f77_rt::f_idx2(6, 3, 10)] = dm * (ca2*yi[etch_f77_rt::f_idx2(1, 8, 6)] + 2.0_f32*va*yi[etch_f77_rt::f_idx2(2, 8, 6)] + yi[etch_f77_rt::f_idx2(3, 8, 6)]) + db * 10.0_f32*(4.0_f32*c*yi[etch_f77_rt::f_idx2(1, 4, 6)] + 5.0_f32*v*yi[etch_f77_rt::f_idx2(4, 5, 6)] + yi[etch_f77_rt::f_idx2(6, 6, 6)]);
    d[etch_f77_rt::f_idx2(7, 3, 10)] = dm * (va*yi[etch_f77_rt::f_idx2(4, 3, 6)] + yi[etch_f77_rt::f_idx2(5, 3, 6)]);
    d[etch_f77_rt::f_idx2(8, 3, 10)] = dm * (ca*yi[etch_f77_rt::f_idx2(1, 3, 6)] + va*yi[etch_f77_rt::f_idx2(4, 4, 6)] + v*yi[etch_f77_rt::f_idx2(2, 3, 6)] + yi[etch_f77_rt::f_idx2(5, 4, 6)]);
    d[etch_f77_rt::f_idx2(9, 3, 10)] = dm * (2.0_f32*ca*yi[etch_f77_rt::f_idx2(1, 4, 6)] + va*yi[etch_f77_rt::f_idx2(4, 5, 6)] + 2.0_f32*v*yi[etch_f77_rt::f_idx2(2, 4, 6)] + yi[etch_f77_rt::f_idx2(5, 5, 6)]);
    d[etch_f77_rt::f_idx2(10, 3, 10)] = dm * (3.0_f32*ca*yi[etch_f77_rt::f_idx2(1, 5, 6)] + va*yi[etch_f77_rt::f_idx2(4, 6, 6)] + 3.0_f32*v*yi[etch_f77_rt::f_idx2(2, 5, 6)] + yi[etch_f77_rt::f_idx2(5, 6, 6)]);
    d[etch_f77_rt::f_idx2(4, 4, 10)] = dm * (ca2*yi[etch_f77_rt::f_idx2(1, 7, 6)] + 2.0_f32*va*yi[etch_f77_rt::f_idx2(2, 7, 6)] + yi[etch_f77_rt::f_idx2(3, 7, 6)]) + db * 9.0_f32*(4.0_f32*c*yi[etch_f77_rt::f_idx2(1, 3, 6)] + 4.0_f32*v*yi[etch_f77_rt::f_idx2(4, 4, 6)] + yi[etch_f77_rt::f_idx2(6, 5, 6)]);
    d[etch_f77_rt::f_idx2(5, 4, 10)] = dm * (ca2*yi[etch_f77_rt::f_idx2(1, 8, 6)] + 2.0_f32*va*yi[etch_f77_rt::f_idx2(2, 8, 6)] + yi[etch_f77_rt::f_idx2(3, 8, 6)]) + db * 12.0_f32*(6.0_f32*c*yi[etch_f77_rt::f_idx2(1, 4, 6)] + 5.0_f32*v*yi[etch_f77_rt::f_idx2(4, 5, 6)] + yi[etch_f77_rt::f_idx2(6, 6, 6)]);
    d[etch_f77_rt::f_idx2(6, 4, 10)] = dm * (ca2*yi[etch_f77_rt::f_idx2(1, 9, 6)] + 2.0_f32*va*yi[etch_f77_rt::f_idx2(2, 9, 6)] + yi[etch_f77_rt::f_idx2(3, 9, 6)]) + db * 15.0_f32*(8.0_f32*c*yi[etch_f77_rt::f_idx2(1, 5, 6)] + 6.0_f32*v*yi[etch_f77_rt::f_idx2(4, 6, 6)] + yi[etch_f77_rt::f_idx2(6, 7, 6)]);
    d[etch_f77_rt::f_idx2(7, 4, 10)] = dm * (va*yi[etch_f77_rt::f_idx2(4, 4, 6)] + yi[etch_f77_rt::f_idx2(5, 4, 6)]);
    d[etch_f77_rt::f_idx2(8, 4, 10)] = dm * (ca*yi[etch_f77_rt::f_idx2(1, 4, 6)] + va*yi[etch_f77_rt::f_idx2(4, 5, 6)] + v*yi[etch_f77_rt::f_idx2(2, 4, 6)] + yi[etch_f77_rt::f_idx2(5, 5, 6)]);
    d[etch_f77_rt::f_idx2(9, 4, 10)] = dm * (2.0_f32*ca*yi[etch_f77_rt::f_idx2(1, 5, 6)] + va*yi[etch_f77_rt::f_idx2(4, 6, 6)] + 2.0_f32*v*yi[etch_f77_rt::f_idx2(2, 5, 6)] + yi[etch_f77_rt::f_idx2(5, 6, 6)]);
    d[etch_f77_rt::f_idx2(10, 4, 10)] = dm * (3.0_f32*ca*yi[etch_f77_rt::f_idx2(1, 6, 6)] + va*yi[etch_f77_rt::f_idx2(4, 7, 6)] + 3.0_f32*v*yi[etch_f77_rt::f_idx2(2, 6, 6)] + yi[etch_f77_rt::f_idx2(5, 7, 6)]);
    d[etch_f77_rt::f_idx2(5, 5, 10)] = dm * (ca2*yi[etch_f77_rt::f_idx2(1, 9, 6)] + 2.0_f32*va*yi[etch_f77_rt::f_idx2(2, 9, 6)] + yi[etch_f77_rt::f_idx2(3, 9, 6)]) + db * 16.0_f32*(9.0_f32*c*yi[etch_f77_rt::f_idx2(1, 5, 6)] + 6.0_f32*v*yi[etch_f77_rt::f_idx2(4, 6, 6)] + yi[etch_f77_rt::f_idx2(6, 7, 6)]);
    d[etch_f77_rt::f_idx2(6, 5, 10)] = dm * (ca2*yi[etch_f77_rt::f_idx2(1, 10, 6)] + 2.0_f32*va*yi[etch_f77_rt::f_idx2(2, 10, 6)] + yi[etch_f77_rt::f_idx2(3, 10, 6)]) + db * 20.0_f32*(12.0_f32*c*yi[etch_f77_rt::f_idx2(1, 6, 6)] + 7.0_f32*v*yi[etch_f77_rt::f_idx2(4, 7, 6)] + yi[etch_f77_rt::f_idx2(6, 8, 6)]);
    d[etch_f77_rt::f_idx2(7, 5, 10)] = dm * (va*yi[etch_f77_rt::f_idx2(4, 5, 6)] + yi[etch_f77_rt::f_idx2(5, 5, 6)]);
    d[etch_f77_rt::f_idx2(8, 5, 10)] = dm * (ca*yi[etch_f77_rt::f_idx2(1, 5, 6)] + va*yi[etch_f77_rt::f_idx2(4, 6, 6)] + v*yi[etch_f77_rt::f_idx2(2, 5, 6)] + yi[etch_f77_rt::f_idx2(5, 6, 6)]);
    d[etch_f77_rt::f_idx2(9, 5, 10)] = dm * (2.0_f32*ca*yi[etch_f77_rt::f_idx2(1, 6, 6)] + va*yi[etch_f77_rt::f_idx2(4, 7, 6)] + 2.0_f32*v*yi[etch_f77_rt::f_idx2(2, 6, 6)] + yi[etch_f77_rt::f_idx2(5, 7, 6)]);
    d[etch_f77_rt::f_idx2(10, 5, 10)] = dm * (3.0_f32*ca*yi[etch_f77_rt::f_idx2(1, 7, 6)] + va*yi[etch_f77_rt::f_idx2(4, 8, 6)] + 3.0_f32*v*yi[etch_f77_rt::f_idx2(2, 7, 6)] + yi[etch_f77_rt::f_idx2(5, 8, 6)]);
    d[etch_f77_rt::f_idx2(6, 6, 10)] = dm * (ca2*yi[etch_f77_rt::f_idx2(1, 11, 6)] + 2.0_f32*va*yi[etch_f77_rt::f_idx2(2, 11, 6)] + yi[etch_f77_rt::f_idx2(3, 11, 6)]) + db * 25.0_f32*(16.0_f32*c*yi[etch_f77_rt::f_idx2(1, 7, 6)] + 8.0_f32*v*yi[etch_f77_rt::f_idx2(4, 8, 6)] + yi[etch_f77_rt::f_idx2(6, 9, 6)]);
    d[etch_f77_rt::f_idx2(7, 6, 10)] = dm * (va*yi[etch_f77_rt::f_idx2(4, 6, 6)] + yi[etch_f77_rt::f_idx2(5, 6, 6)]);
    d[etch_f77_rt::f_idx2(8, 6, 10)] = dm * (ca*yi[etch_f77_rt::f_idx2(1, 6, 6)] + va*yi[etch_f77_rt::f_idx2(4, 7, 6)] + v*yi[etch_f77_rt::f_idx2(2, 6, 6)] + yi[etch_f77_rt::f_idx2(5, 7, 6)]);
    d[etch_f77_rt::f_idx2(9, 6, 10)] = dm * (2.0_f32*ca*yi[etch_f77_rt::f_idx2(1, 7, 6)] + va*yi[etch_f77_rt::f_idx2(4, 8, 6)] + 2.0_f32*v*yi[etch_f77_rt::f_idx2(2, 7, 6)] + yi[etch_f77_rt::f_idx2(5, 8, 6)]);
    d[etch_f77_rt::f_idx2(10, 6, 10)] = dm * (3.0_f32*ca*yi[etch_f77_rt::f_idx2(1, 8, 6)] + va*yi[etch_f77_rt::f_idx2(4, 9, 6)] + 3.0_f32*v*yi[etch_f77_rt::f_idx2(2, 8, 6)] + yi[etch_f77_rt::f_idx2(5, 9, 6)]);
    d[etch_f77_rt::f_idx2(7, 7, 10)] = dm * yi[etch_f77_rt::f_idx2(6, 1, 6)];
    d[etch_f77_rt::f_idx2(8, 7, 10)] = dm * (v*yi[etch_f77_rt::f_idx2(4, 1, 6)] + yi[etch_f77_rt::f_idx2(6, 2, 6)]);
    d[etch_f77_rt::f_idx2(9, 7, 10)] = dm * (2.0_f32*v*yi[etch_f77_rt::f_idx2(4, 2, 6)] + yi[etch_f77_rt::f_idx2(6, 3, 6)]);
    d[etch_f77_rt::f_idx2(10, 7, 10)] = dm * (3.0_f32*v*yi[etch_f77_rt::f_idx2(4, 3, 6)] + yi[etch_f77_rt::f_idx2(6, 4, 6)]);
    d[etch_f77_rt::f_idx2(8, 8, 10)] = dm * (c*yi[etch_f77_rt::f_idx2(1, 1, 6)] + 2.0_f32*v*yi[etch_f77_rt::f_idx2(4, 2, 6)] + yi[etch_f77_rt::f_idx2(6, 3, 6)]);
    d[etch_f77_rt::f_idx2(9, 8, 10)] = dm * (2.0_f32*c*yi[etch_f77_rt::f_idx2(1, 2, 6)] + 3.0_f32*v*yi[etch_f77_rt::f_idx2(4, 3, 6)] + yi[etch_f77_rt::f_idx2(6, 4, 6)]);
    d[etch_f77_rt::f_idx2(10, 8, 10)] = dm * (3.0_f32*c*yi[etch_f77_rt::f_idx2(1, 3, 6)] + 4.0_f32*v *yi[etch_f77_rt::f_idx2(4, 4, 6)]+ yi[etch_f77_rt::f_idx2(6, 5, 6)]);
    d[etch_f77_rt::f_idx2(9, 9, 10)] = dm * (4.0_f32*c*yi[etch_f77_rt::f_idx2(1, 3, 6)] + 4.0_f32*v*yi[etch_f77_rt::f_idx2(4, 4, 6)] + yi[etch_f77_rt::f_idx2(6, 5, 6)]);
    d[etch_f77_rt::f_idx2(10, 9, 10)] = dm * (6.0_f32*c*yi[etch_f77_rt::f_idx2(1, 4, 6)] + 5.0_f32*v*yi[etch_f77_rt::f_idx2(4, 5, 6)] + yi[etch_f77_rt::f_idx2(6, 6, 6)]);
    d[etch_f77_rt::f_idx2(10, 10, 10)] = dm * (9.0_f32*c*yi[etch_f77_rt::f_idx2(1, 5, 6)] + 6.0_f32*v*yi[etch_f77_rt::f_idx2(4, 6, 6)] + yi[etch_f77_rt::f_idx2(6, 7, 6)]);
    i = 1;
    let __do_end_95 = 10;
    let __do_step_95 = 1;
    while (__do_step_95 > 0 && i <= __do_end_95) || (__do_step_95 < 0 && i >= __do_end_95) {
        j = 1;
        let __do_end_96 = i;
        let __do_step_96 = 1;
        while (__do_step_96 > 0 && j <= __do_end_96) || (__do_step_96 < 0 && j >= __do_end_96) {
            d[etch_f77_rt::f_idx2(j, i, 10)] = d[etch_f77_rt::f_idx2(i, j, 10)];
            j += __do_step_96;
        }
        i += __do_step_95;
    }
    return;
}

#[cfg(test)]
#[allow(unused_mut)]
mod rusty_parity_tests {
    use super::*;

    #[test]
    fn amatrx_matches_gfortran_oracle_bit_exact() {
        let mut out = String::new();
        // ---- CASE 1 ----
        {
            let mut a_d: Vec<f32> = vec![0.0f32; 2048];
            a_d[0] = 0.250000_f32;
            a_d[1] = -1.250000_f32;
            a_d[2] = 1.750000_f32;
            a_d[3] = -2.500000_f32;
            a_d[4] = -3.500000_f32;
            a_d[5] = -3.500000_f32;
            a_d[6] = -3.250000_f32;
            a_d[7] = 3.250000_f32;
            a_d[8] = -1.250000_f32;
            a_d[9] = 1.250000_f32;
            a_d[10] = -1.250000_f32;
            a_d[11] = 1.250000_f32;
            a_d[12] = -2.250000_f32;
            a_d[13] = -2.250000_f32;
            a_d[14] = -0.250000_f32;
            a_d[15] = -0.250000_f32;
            a_d[16] = 1.000000_f32;
            a_d[17] = 2.250000_f32;
            a_d[18] = -2.750000_f32;
            a_d[19] = -2.500000_f32;
            a_d[20] = -3.250000_f32;
            a_d[21] = -2.250000_f32;
            a_d[22] = 1.500000_f32;
            a_d[23] = 2.250000_f32;
            a_d[24] = -0.250000_f32;
            a_d[25] = 0.500000_f32;
            a_d[26] = 2.750000_f32;
            a_d[27] = -1.750000_f32;
            a_d[28] = 2.250000_f32;
            a_d[29] = -0.250000_f32;
            a_d[30] = 0.750000_f32;
            a_d[31] = -1.250000_f32;
            let mut a_v: f32 = 2.500000_f32;
            let mut a_c: f32 = 0.500000_f32;
            let mut a_ca: f32 = -2.750000_f32;
            let mut a_ca2: f32 = -3.000000_f32;
            let mut a_va: f32 = 0.750000_f32;
            let mut a_dm: f32 = 2.750000_f32;
            let mut a_db: f32 = -3.500000_f32;
            let mut a_yi: Vec<f32> = vec![0.0f32; 2048];
            a_yi[0] = 3.500000_f32;
            a_yi[1] = 1.750000_f32;
            a_yi[2] = 2.250000_f32;
            a_yi[3] = -1.500000_f32;
            a_yi[4] = -3.250000_f32;
            a_yi[5] = -0.500000_f32;
            a_yi[6] = 0.750000_f32;
            a_yi[7] = -1.250000_f32;
            a_yi[8] = -2.000000_f32;
            a_yi[9] = 0.750000_f32;
            a_yi[10] = -2.000000_f32;
            a_yi[11] = 1.500000_f32;
            a_yi[12] = 2.750000_f32;
            a_yi[13] = -2.000000_f32;
            a_yi[14] = -1.250000_f32;
            a_yi[15] = 3.250000_f32;
            a_yi[16] = 3.250000_f32;
            a_yi[17] = 2.500000_f32;
            a_yi[18] = -0.750000_f32;
            a_yi[19] = -2.000000_f32;
            a_yi[20] = -2.250000_f32;
            a_yi[21] = -1.750000_f32;
            a_yi[22] = -1.750000_f32;
            a_yi[23] = 0.750000_f32;
            a_yi[24] = -2.750000_f32;
            a_yi[25] = 1.750000_f32;
            a_yi[26] = -3.000000_f32;
            a_yi[27] = 3.750000_f32;
            a_yi[28] = -2.000000_f32;
            a_yi[29] = -2.250000_f32;
            a_yi[30] = 0.250000_f32;
            a_yi[31] = -2.000000_f32;
            amatrx(&mut a_d, a_v, a_c, a_ca, a_ca2, a_va, a_dm, a_db, &a_yi);
            out.push_str(&format!("CASE {:2}\n", 1));
            for (idx0, &val) in a_d.iter().enumerate() {
                if val == 0.0_f32 { continue; }
                out.push_str(&format!("       D({:4})={:08X}\n", idx0 + 1, val.to_bits()));
            }
        }
        // ---- CASE 2 ----
        {
            let mut a_d: Vec<f32> = vec![0.0f32; 2048];
            a_d[0] = 0.000000_f32;
            a_d[1] = 0.000000_f32;
            a_d[2] = 0.000000_f32;
            a_d[3] = -2.000000_f32;
            a_d[4] = -0.500000_f32;
            a_d[5] = 2.500000_f32;
            a_d[6] = -0.750000_f32;
            a_d[7] = -3.500000_f32;
            a_d[8] = 2.500000_f32;
            a_d[9] = 2.000000_f32;
            a_d[10] = 1.750000_f32;
            a_d[11] = 2.750000_f32;
            a_d[12] = 1.250000_f32;
            a_d[13] = -3.250000_f32;
            a_d[14] = 2.750000_f32;
            a_d[15] = 1.750000_f32;
            a_d[16] = -1.750000_f32;
            a_d[17] = 0.500000_f32;
            a_d[18] = -1.250000_f32;
            a_d[19] = -2.000000_f32;
            a_d[20] = -3.500000_f32;
            a_d[21] = 3.250000_f32;
            a_d[22] = 0.250000_f32;
            a_d[23] = 3.000000_f32;
            a_d[24] = -3.750000_f32;
            a_d[25] = -3.750000_f32;
            a_d[26] = -1.250000_f32;
            a_d[27] = 2.750000_f32;
            a_d[28] = 3.000000_f32;
            a_d[29] = 2.500000_f32;
            a_d[30] = -2.500000_f32;
            a_d[31] = -3.500000_f32;
            let mut a_v: f32 = -2.250000_f32;
            let mut a_c: f32 = 2.500000_f32;
            let mut a_ca: f32 = 3.500000_f32;
            let mut a_ca2: f32 = 0.000000_f32;
            let mut a_va: f32 = 0.500000_f32;
            let mut a_dm: f32 = 1.750000_f32;
            let mut a_db: f32 = -2.750000_f32;
            let mut a_yi: Vec<f32> = vec![0.0f32; 2048];
            a_yi[0] = 0.000000_f32;
            a_yi[1] = 0.000000_f32;
            a_yi[2] = 0.000000_f32;
            a_yi[3] = 3.500000_f32;
            a_yi[4] = -1.250000_f32;
            a_yi[5] = -3.500000_f32;
            a_yi[6] = -3.750000_f32;
            a_yi[7] = 2.500000_f32;
            a_yi[8] = -1.250000_f32;
            a_yi[9] = -3.750000_f32;
            a_yi[10] = 0.500000_f32;
            a_yi[11] = -0.500000_f32;
            a_yi[12] = -1.500000_f32;
            a_yi[13] = 1.500000_f32;
            a_yi[14] = 2.000000_f32;
            a_yi[15] = 1.750000_f32;
            a_yi[16] = 2.000000_f32;
            a_yi[17] = 0.000000_f32;
            a_yi[18] = -0.250000_f32;
            a_yi[19] = -2.500000_f32;
            a_yi[20] = 0.750000_f32;
            a_yi[21] = -3.250000_f32;
            a_yi[22] = 2.750000_f32;
            a_yi[23] = -3.750000_f32;
            a_yi[24] = -2.750000_f32;
            a_yi[25] = 2.500000_f32;
            a_yi[26] = -0.750000_f32;
            a_yi[27] = -1.000000_f32;
            a_yi[28] = -2.250000_f32;
            a_yi[29] = -2.500000_f32;
            a_yi[30] = -1.750000_f32;
            a_yi[31] = -2.250000_f32;
            amatrx(&mut a_d, a_v, a_c, a_ca, a_ca2, a_va, a_dm, a_db, &a_yi);
            out.push_str(&format!("CASE {:2}\n", 2));
            for (idx0, &val) in a_d.iter().enumerate() {
                if val == 0.0_f32 { continue; }
                out.push_str(&format!("       D({:4})={:08X}\n", idx0 + 1, val.to_bits()));
            }
        }
        // ---- CASE 3 ----
        {
            let mut a_d: Vec<f32> = vec![0.0f32; 2048];
            a_d[0] = -2.750000_f32;
            a_d[1] = -1.750000_f32;
            a_d[2] = -2.250000_f32;
            a_d[3] = 1.250000_f32;
            a_d[4] = -0.250000_f32;
            a_d[5] = 1.500000_f32;
            a_d[6] = -3.750000_f32;
            a_d[7] = 1.500000_f32;
            a_d[8] = -3.500000_f32;
            a_d[9] = -3.000000_f32;
            a_d[10] = 2.500000_f32;
            a_d[11] = 2.000000_f32;
            a_d[12] = 0.500000_f32;
            a_d[13] = -1.000000_f32;
            a_d[14] = 0.750000_f32;
            a_d[15] = 3.500000_f32;
            a_d[16] = -0.250000_f32;
            a_d[17] = 2.750000_f32;
            a_d[18] = -3.750000_f32;
            a_d[19] = 0.500000_f32;
            a_d[20] = -3.000000_f32;
            a_d[21] = 1.500000_f32;
            a_d[22] = -1.250000_f32;
            a_d[23] = 3.250000_f32;
            a_d[24] = 0.250000_f32;
            a_d[25] = 3.250000_f32;
            a_d[26] = 0.750000_f32;
            a_d[27] = -3.250000_f32;
            a_d[28] = 1.000000_f32;
            a_d[29] = 0.500000_f32;
            a_d[30] = 0.500000_f32;
            a_d[31] = 3.500000_f32;
            let mut a_v: f32 = -3.500000_f32;
            let mut a_c: f32 = -2.000000_f32;
            let mut a_ca: f32 = 3.250000_f32;
            let mut a_ca2: f32 = 2.250000_f32;
            let mut a_va: f32 = -3.250000_f32;
            let mut a_dm: f32 = 2.750000_f32;
            let mut a_db: f32 = -1.500000_f32;
            let mut a_yi: Vec<f32> = vec![0.0f32; 2048];
            a_yi[0] = -2.000000_f32;
            a_yi[1] = -1.000000_f32;
            a_yi[2] = -3.250000_f32;
            a_yi[3] = -1.250000_f32;
            a_yi[4] = 2.000000_f32;
            a_yi[5] = -3.500000_f32;
            a_yi[6] = -0.250000_f32;
            a_yi[7] = 3.750000_f32;
            a_yi[8] = 1.250000_f32;
            a_yi[9] = -2.500000_f32;
            a_yi[10] = -2.500000_f32;
            a_yi[11] = -3.750000_f32;
            a_yi[12] = -1.000000_f32;
            a_yi[13] = 3.500000_f32;
            a_yi[14] = -2.000000_f32;
            a_yi[15] = -2.250000_f32;
            a_yi[16] = -2.000000_f32;
            a_yi[17] = -3.750000_f32;
            a_yi[18] = -3.000000_f32;
            a_yi[19] = -2.000000_f32;
            a_yi[20] = -0.250000_f32;
            a_yi[21] = -3.750000_f32;
            a_yi[22] = -0.500000_f32;
            a_yi[23] = 2.750000_f32;
            a_yi[24] = 1.750000_f32;
            a_yi[25] = -1.000000_f32;
            a_yi[26] = 0.750000_f32;
            a_yi[27] = -3.250000_f32;
            a_yi[28] = -0.750000_f32;
            a_yi[29] = -3.000000_f32;
            a_yi[30] = -2.250000_f32;
            a_yi[31] = -1.500000_f32;
            amatrx(&mut a_d, a_v, a_c, a_ca, a_ca2, a_va, a_dm, a_db, &a_yi);
            out.push_str(&format!("CASE {:2}\n", 3));
            for (idx0, &val) in a_d.iter().enumerate() {
                if val == 0.0_f32 { continue; }
                out.push_str(&format!("       D({:4})={:08X}\n", idx0 + 1, val.to_bits()));
            }
        }
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/amatrx.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
