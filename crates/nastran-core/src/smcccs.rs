//! Port of `vendor/nastran95/mis/smcccs.f` (`SUBROUTINE SMCCCS`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

#[allow(unused_mut, unused_variables, unused_assignments, unused_parens, clippy::all)]
/// Port of Fortran `SUBROUTINE SMCCCS`.
pub fn smcccs(ctemp: &mut [etch_f77_rt::Complex32], zil: &[etch_f77_rt::Complex32], ilim: i32, zol: etch_f77_rt::Complex32) {
    let mut i: i32 = 0i32;
    i = 1;
    let __do_end_3 = ilim;
    let __do_step_3 = 1;
    while (__do_step_3 > 0 && i <= __do_end_3) || (__do_step_3 < 0 && i >= __do_end_3) {
        ctemp[etch_f77_rt::f_idx(i)] = ctemp[etch_f77_rt::f_idx(i)] + zil[etch_f77_rt::f_idx(i)] * zol;
        i = i + __do_step_3;
    }
    return;
}

#[cfg(test)]
#[allow(unused_mut)]
mod rusty_parity_tests {
    use super::*;

    #[test]
    fn smcccs_matches_gfortran_oracle_bit_exact() {
        let mut out = String::new();
        // ---- CASE 1 ----
        {
            let mut a_ctemp: Vec<etch_f77_rt::Complex32> = vec![etch_f77_rt::Complex32::new(0.0f32, 0.0f32); 2048];
            a_ctemp[0] = etch_f77_rt::Complex32::new(-2.250000_f32, 0.500000_f32);
            a_ctemp[1] = etch_f77_rt::Complex32::new(0.750000_f32, 3.250000_f32);
            a_ctemp[2] = etch_f77_rt::Complex32::new(-2.750000_f32, 2.750000_f32);
            a_ctemp[3] = etch_f77_rt::Complex32::new(1.250000_f32, -0.750000_f32);
            a_ctemp[4] = etch_f77_rt::Complex32::new(-1.250000_f32, -3.250000_f32);
            a_ctemp[5] = etch_f77_rt::Complex32::new(-3.500000_f32, -3.500000_f32);
            a_ctemp[6] = etch_f77_rt::Complex32::new(-1.000000_f32, 1.750000_f32);
            a_ctemp[7] = etch_f77_rt::Complex32::new(3.000000_f32, 3.750000_f32);
            a_ctemp[8] = etch_f77_rt::Complex32::new(1.250000_f32, -0.250000_f32);
            a_ctemp[9] = etch_f77_rt::Complex32::new(2.250000_f32, -3.250000_f32);
            a_ctemp[10] = etch_f77_rt::Complex32::new(3.250000_f32, -3.000000_f32);
            a_ctemp[11] = etch_f77_rt::Complex32::new(3.250000_f32, -0.500000_f32);
            a_ctemp[12] = etch_f77_rt::Complex32::new(3.500000_f32, -2.000000_f32);
            a_ctemp[13] = etch_f77_rt::Complex32::new(1.000000_f32, -3.250000_f32);
            a_ctemp[14] = etch_f77_rt::Complex32::new(3.500000_f32, 1.000000_f32);
            a_ctemp[15] = etch_f77_rt::Complex32::new(3.000000_f32, -3.000000_f32);
            a_ctemp[16] = etch_f77_rt::Complex32::new(-0.750000_f32, -0.750000_f32);
            a_ctemp[17] = etch_f77_rt::Complex32::new(3.000000_f32, 0.500000_f32);
            a_ctemp[18] = etch_f77_rt::Complex32::new(-1.750000_f32, -2.750000_f32);
            a_ctemp[19] = etch_f77_rt::Complex32::new(-0.750000_f32, -3.250000_f32);
            a_ctemp[20] = etch_f77_rt::Complex32::new(0.250000_f32, -2.750000_f32);
            a_ctemp[21] = etch_f77_rt::Complex32::new(-2.750000_f32, 1.500000_f32);
            a_ctemp[22] = etch_f77_rt::Complex32::new(2.750000_f32, -2.250000_f32);
            a_ctemp[23] = etch_f77_rt::Complex32::new(-1.500000_f32, 2.250000_f32);
            a_ctemp[24] = etch_f77_rt::Complex32::new(2.500000_f32, -2.250000_f32);
            a_ctemp[25] = etch_f77_rt::Complex32::new(-0.250000_f32, 0.500000_f32);
            a_ctemp[26] = etch_f77_rt::Complex32::new(2.000000_f32, -1.000000_f32);
            a_ctemp[27] = etch_f77_rt::Complex32::new(0.750000_f32, -1.000000_f32);
            a_ctemp[28] = etch_f77_rt::Complex32::new(2.500000_f32, 2.000000_f32);
            a_ctemp[29] = etch_f77_rt::Complex32::new(1.000000_f32, 0.500000_f32);
            a_ctemp[30] = etch_f77_rt::Complex32::new(-1.750000_f32, 1.750000_f32);
            a_ctemp[31] = etch_f77_rt::Complex32::new(-3.250000_f32, -2.250000_f32);
            let mut a_zil: Vec<etch_f77_rt::Complex32> = vec![etch_f77_rt::Complex32::new(0.0f32, 0.0f32); 2048];
            a_zil[0] = etch_f77_rt::Complex32::new(-2.250000_f32, 3.000000_f32);
            a_zil[1] = etch_f77_rt::Complex32::new(-2.500000_f32, 3.250000_f32);
            a_zil[2] = etch_f77_rt::Complex32::new(-0.750000_f32, -3.250000_f32);
            a_zil[3] = etch_f77_rt::Complex32::new(0.750000_f32, 0.750000_f32);
            a_zil[4] = etch_f77_rt::Complex32::new(0.250000_f32, -3.250000_f32);
            a_zil[5] = etch_f77_rt::Complex32::new(-2.250000_f32, 1.500000_f32);
            a_zil[6] = etch_f77_rt::Complex32::new(2.500000_f32, 2.750000_f32);
            a_zil[7] = etch_f77_rt::Complex32::new(3.750000_f32, -0.250000_f32);
            a_zil[8] = etch_f77_rt::Complex32::new(-0.750000_f32, -3.000000_f32);
            a_zil[9] = etch_f77_rt::Complex32::new(3.750000_f32, 1.500000_f32);
            a_zil[10] = etch_f77_rt::Complex32::new(1.000000_f32, -0.250000_f32);
            a_zil[11] = etch_f77_rt::Complex32::new(-1.000000_f32, 1.750000_f32);
            a_zil[12] = etch_f77_rt::Complex32::new(-2.500000_f32, -3.750000_f32);
            a_zil[13] = etch_f77_rt::Complex32::new(-1.000000_f32, 0.750000_f32);
            a_zil[14] = etch_f77_rt::Complex32::new(3.250000_f32, -1.000000_f32);
            a_zil[15] = etch_f77_rt::Complex32::new(3.250000_f32, 0.750000_f32);
            a_zil[16] = etch_f77_rt::Complex32::new(0.750000_f32, 2.750000_f32);
            a_zil[17] = etch_f77_rt::Complex32::new(-1.000000_f32, -3.000000_f32);
            a_zil[18] = etch_f77_rt::Complex32::new(-2.750000_f32, -2.000000_f32);
            a_zil[19] = etch_f77_rt::Complex32::new(1.750000_f32, -0.250000_f32);
            a_zil[20] = etch_f77_rt::Complex32::new(-0.750000_f32, 3.250000_f32);
            a_zil[21] = etch_f77_rt::Complex32::new(-1.750000_f32, -0.750000_f32);
            a_zil[22] = etch_f77_rt::Complex32::new(2.000000_f32, -0.500000_f32);
            a_zil[23] = etch_f77_rt::Complex32::new(1.000000_f32, -2.750000_f32);
            a_zil[24] = etch_f77_rt::Complex32::new(-2.250000_f32, -0.250000_f32);
            a_zil[25] = etch_f77_rt::Complex32::new(-0.250000_f32, -2.250000_f32);
            a_zil[26] = etch_f77_rt::Complex32::new(-1.500000_f32, -2.250000_f32);
            a_zil[27] = etch_f77_rt::Complex32::new(-3.250000_f32, -2.500000_f32);
            a_zil[28] = etch_f77_rt::Complex32::new(0.750000_f32, -1.500000_f32);
            a_zil[29] = etch_f77_rt::Complex32::new(3.750000_f32, 3.500000_f32);
            a_zil[30] = etch_f77_rt::Complex32::new(-1.000000_f32, -2.000000_f32);
            a_zil[31] = etch_f77_rt::Complex32::new(-1.000000_f32, -2.750000_f32);
            let mut a_ilim: i32 = 1i32;
            let mut a_zol: etch_f77_rt::Complex32 = etch_f77_rt::Complex32::new(3.750000_f32, 0.250000_f32);
            smcccs(&mut a_ctemp, &a_zil, a_ilim, a_zol);
            out.push_str(&format!("CASE {:2}\n", 1));
            for (idx0, &val) in a_ctemp.iter().enumerate() {
                if val == etch_f77_rt::Complex32::new(0.0_f32, 0.0_f32) { continue; }
                out.push_str(&format!("   CTEMP({:4})={:08X},{:08X}\n", idx0 + 1, val.re.to_bits(), val.im.to_bits()));
            }
        }
        // ---- CASE 2 ----
        {
            let mut a_ctemp: Vec<etch_f77_rt::Complex32> = vec![etch_f77_rt::Complex32::new(0.0f32, 0.0f32); 2048];
            a_ctemp[0] = etch_f77_rt::Complex32::new(0.000000_f32, 2.500000_f32);
            a_ctemp[1] = etch_f77_rt::Complex32::new(0.000000_f32, 3.750000_f32);
            a_ctemp[2] = etch_f77_rt::Complex32::new(0.000000_f32, 3.000000_f32);
            a_ctemp[3] = etch_f77_rt::Complex32::new(2.000000_f32, 1.500000_f32);
            a_ctemp[4] = etch_f77_rt::Complex32::new(3.000000_f32, -2.500000_f32);
            a_ctemp[5] = etch_f77_rt::Complex32::new(-0.750000_f32, -0.250000_f32);
            a_ctemp[6] = etch_f77_rt::Complex32::new(-3.250000_f32, -0.750000_f32);
            a_ctemp[7] = etch_f77_rt::Complex32::new(1.250000_f32, -3.750000_f32);
            a_ctemp[8] = etch_f77_rt::Complex32::new(-3.250000_f32, 0.000000_f32);
            a_ctemp[9] = etch_f77_rt::Complex32::new(3.750000_f32, 1.000000_f32);
            a_ctemp[10] = etch_f77_rt::Complex32::new(-2.750000_f32, -3.000000_f32);
            a_ctemp[11] = etch_f77_rt::Complex32::new(-0.500000_f32, -3.250000_f32);
            a_ctemp[12] = etch_f77_rt::Complex32::new(-2.000000_f32, 2.000000_f32);
            a_ctemp[13] = etch_f77_rt::Complex32::new(0.750000_f32, 3.000000_f32);
            a_ctemp[14] = etch_f77_rt::Complex32::new(-1.000000_f32, 3.250000_f32);
            a_ctemp[15] = etch_f77_rt::Complex32::new(2.750000_f32, -3.250000_f32);
            a_ctemp[16] = etch_f77_rt::Complex32::new(2.500000_f32, 1.500000_f32);
            a_ctemp[17] = etch_f77_rt::Complex32::new(1.250000_f32, 3.500000_f32);
            a_ctemp[18] = etch_f77_rt::Complex32::new(-3.750000_f32, -3.250000_f32);
            a_ctemp[19] = etch_f77_rt::Complex32::new(1.250000_f32, -1.250000_f32);
            a_ctemp[20] = etch_f77_rt::Complex32::new(2.750000_f32, 3.250000_f32);
            a_ctemp[21] = etch_f77_rt::Complex32::new(3.500000_f32, -1.250000_f32);
            a_ctemp[22] = etch_f77_rt::Complex32::new(1.500000_f32, 0.000000_f32);
            a_ctemp[23] = etch_f77_rt::Complex32::new(0.250000_f32, 3.500000_f32);
            a_ctemp[24] = etch_f77_rt::Complex32::new(2.000000_f32, 1.250000_f32);
            a_ctemp[25] = etch_f77_rt::Complex32::new(1.750000_f32, -1.500000_f32);
            a_ctemp[26] = etch_f77_rt::Complex32::new(-3.750000_f32, -2.000000_f32);
            a_ctemp[27] = etch_f77_rt::Complex32::new(3.500000_f32, 3.750000_f32);
            a_ctemp[28] = etch_f77_rt::Complex32::new(2.750000_f32, 3.750000_f32);
            a_ctemp[29] = etch_f77_rt::Complex32::new(-3.000000_f32, 2.250000_f32);
            a_ctemp[30] = etch_f77_rt::Complex32::new(-0.500000_f32, 3.250000_f32);
            a_ctemp[31] = etch_f77_rt::Complex32::new(-0.750000_f32, 3.000000_f32);
            let mut a_zil: Vec<etch_f77_rt::Complex32> = vec![etch_f77_rt::Complex32::new(0.0f32, 0.0f32); 2048];
            a_zil[0] = etch_f77_rt::Complex32::new(0.000000_f32, 1.500000_f32);
            a_zil[1] = etch_f77_rt::Complex32::new(0.000000_f32, -1.750000_f32);
            a_zil[2] = etch_f77_rt::Complex32::new(0.000000_f32, -3.250000_f32);
            a_zil[3] = etch_f77_rt::Complex32::new(0.750000_f32, 2.000000_f32);
            a_zil[4] = etch_f77_rt::Complex32::new(2.000000_f32, -0.750000_f32);
            a_zil[5] = etch_f77_rt::Complex32::new(-1.000000_f32, -2.500000_f32);
            a_zil[6] = etch_f77_rt::Complex32::new(-2.250000_f32, 1.000000_f32);
            a_zil[7] = etch_f77_rt::Complex32::new(-2.750000_f32, 2.500000_f32);
            a_zil[8] = etch_f77_rt::Complex32::new(-2.750000_f32, -3.500000_f32);
            a_zil[9] = etch_f77_rt::Complex32::new(1.000000_f32, 2.750000_f32);
            a_zil[10] = etch_f77_rt::Complex32::new(-0.750000_f32, 3.250000_f32);
            a_zil[11] = etch_f77_rt::Complex32::new(1.250000_f32, -0.250000_f32);
            a_zil[12] = etch_f77_rt::Complex32::new(-1.750000_f32, 3.250000_f32);
            a_zil[13] = etch_f77_rt::Complex32::new(0.500000_f32, 3.500000_f32);
            a_zil[14] = etch_f77_rt::Complex32::new(-1.750000_f32, 1.250000_f32);
            a_zil[15] = etch_f77_rt::Complex32::new(0.500000_f32, 2.750000_f32);
            a_zil[16] = etch_f77_rt::Complex32::new(-2.500000_f32, 1.000000_f32);
            a_zil[17] = etch_f77_rt::Complex32::new(0.250000_f32, -3.000000_f32);
            a_zil[18] = etch_f77_rt::Complex32::new(0.500000_f32, -2.750000_f32);
            a_zil[19] = etch_f77_rt::Complex32::new(1.500000_f32, 0.250000_f32);
            a_zil[20] = etch_f77_rt::Complex32::new(-0.500000_f32, -1.750000_f32);
            a_zil[21] = etch_f77_rt::Complex32::new(-3.000000_f32, 2.250000_f32);
            a_zil[22] = etch_f77_rt::Complex32::new(2.750000_f32, 2.750000_f32);
            a_zil[23] = etch_f77_rt::Complex32::new(-1.250000_f32, 0.000000_f32);
            a_zil[24] = etch_f77_rt::Complex32::new(0.500000_f32, -2.000000_f32);
            a_zil[25] = etch_f77_rt::Complex32::new(-3.250000_f32, -0.750000_f32);
            a_zil[26] = etch_f77_rt::Complex32::new(-2.000000_f32, -2.750000_f32);
            a_zil[27] = etch_f77_rt::Complex32::new(0.500000_f32, 0.500000_f32);
            a_zil[28] = etch_f77_rt::Complex32::new(2.750000_f32, 2.000000_f32);
            a_zil[29] = etch_f77_rt::Complex32::new(0.250000_f32, -1.000000_f32);
            a_zil[30] = etch_f77_rt::Complex32::new(0.000000_f32, 3.750000_f32);
            a_zil[31] = etch_f77_rt::Complex32::new(1.000000_f32, -1.750000_f32);
            let mut a_ilim: i32 = 1i32;
            let mut a_zol: etch_f77_rt::Complex32 = etch_f77_rt::Complex32::new(0.250000_f32, 2.000000_f32);
            smcccs(&mut a_ctemp, &a_zil, a_ilim, a_zol);
            out.push_str(&format!("CASE {:2}\n", 2));
            for (idx0, &val) in a_ctemp.iter().enumerate() {
                if val == etch_f77_rt::Complex32::new(0.0_f32, 0.0_f32) { continue; }
                out.push_str(&format!("   CTEMP({:4})={:08X},{:08X}\n", idx0 + 1, val.re.to_bits(), val.im.to_bits()));
            }
        }
        // ---- CASE 3 ----
        {
            let mut a_ctemp: Vec<etch_f77_rt::Complex32> = vec![etch_f77_rt::Complex32::new(0.0f32, 0.0f32); 2048];
            a_ctemp[0] = etch_f77_rt::Complex32::new(-1.750000_f32, 2.000000_f32);
            a_ctemp[1] = etch_f77_rt::Complex32::new(3.000000_f32, 0.750000_f32);
            a_ctemp[2] = etch_f77_rt::Complex32::new(1.750000_f32, 1.750000_f32);
            a_ctemp[3] = etch_f77_rt::Complex32::new(2.000000_f32, -1.250000_f32);
            a_ctemp[4] = etch_f77_rt::Complex32::new(1.500000_f32, 3.750000_f32);
            a_ctemp[5] = etch_f77_rt::Complex32::new(-2.750000_f32, -2.250000_f32);
            a_ctemp[6] = etch_f77_rt::Complex32::new(-1.000000_f32, 3.000000_f32);
            a_ctemp[7] = etch_f77_rt::Complex32::new(0.750000_f32, -1.750000_f32);
            a_ctemp[8] = etch_f77_rt::Complex32::new(1.250000_f32, -1.000000_f32);
            a_ctemp[9] = etch_f77_rt::Complex32::new(-3.500000_f32, 0.500000_f32);
            a_ctemp[10] = etch_f77_rt::Complex32::new(1.250000_f32, -1.250000_f32);
            a_ctemp[11] = etch_f77_rt::Complex32::new(0.750000_f32, -2.500000_f32);
            a_ctemp[12] = etch_f77_rt::Complex32::new(2.000000_f32, -2.000000_f32);
            a_ctemp[13] = etch_f77_rt::Complex32::new(-3.250000_f32, 2.250000_f32);
            a_ctemp[14] = etch_f77_rt::Complex32::new(-0.250000_f32, -0.750000_f32);
            a_ctemp[15] = etch_f77_rt::Complex32::new(0.750000_f32, 0.750000_f32);
            a_ctemp[16] = etch_f77_rt::Complex32::new(-3.500000_f32, -1.500000_f32);
            a_ctemp[17] = etch_f77_rt::Complex32::new(-0.250000_f32, 0.750000_f32);
            a_ctemp[18] = etch_f77_rt::Complex32::new(-2.750000_f32, -3.000000_f32);
            a_ctemp[19] = etch_f77_rt::Complex32::new(-3.750000_f32, 3.500000_f32);
            a_ctemp[20] = etch_f77_rt::Complex32::new(1.750000_f32, -1.000000_f32);
            a_ctemp[21] = etch_f77_rt::Complex32::new(2.500000_f32, 3.000000_f32);
            a_ctemp[22] = etch_f77_rt::Complex32::new(1.750000_f32, -3.250000_f32);
            a_ctemp[23] = etch_f77_rt::Complex32::new(0.500000_f32, -1.500000_f32);
            a_ctemp[24] = etch_f77_rt::Complex32::new(2.750000_f32, -1.000000_f32);
            a_ctemp[25] = etch_f77_rt::Complex32::new(2.750000_f32, -0.500000_f32);
            a_ctemp[26] = etch_f77_rt::Complex32::new(0.750000_f32, 1.500000_f32);
            a_ctemp[27] = etch_f77_rt::Complex32::new(3.500000_f32, -0.500000_f32);
            a_ctemp[28] = etch_f77_rt::Complex32::new(2.250000_f32, -0.500000_f32);
            a_ctemp[29] = etch_f77_rt::Complex32::new(2.250000_f32, 2.000000_f32);
            a_ctemp[30] = etch_f77_rt::Complex32::new(0.250000_f32, 0.500000_f32);
            a_ctemp[31] = etch_f77_rt::Complex32::new(3.000000_f32, -1.750000_f32);
            let mut a_zil: Vec<etch_f77_rt::Complex32> = vec![etch_f77_rt::Complex32::new(0.0f32, 0.0f32); 2048];
            a_zil[0] = etch_f77_rt::Complex32::new(0.750000_f32, 0.750000_f32);
            a_zil[1] = etch_f77_rt::Complex32::new(3.000000_f32, 2.250000_f32);
            a_zil[2] = etch_f77_rt::Complex32::new(3.500000_f32, 0.250000_f32);
            a_zil[3] = etch_f77_rt::Complex32::new(-2.000000_f32, -2.000000_f32);
            a_zil[4] = etch_f77_rt::Complex32::new(1.000000_f32, -3.000000_f32);
            a_zil[5] = etch_f77_rt::Complex32::new(3.750000_f32, 0.250000_f32);
            a_zil[6] = etch_f77_rt::Complex32::new(3.500000_f32, 1.750000_f32);
            a_zil[7] = etch_f77_rt::Complex32::new(2.750000_f32, -2.750000_f32);
            a_zil[8] = etch_f77_rt::Complex32::new(3.750000_f32, -1.250000_f32);
            a_zil[9] = etch_f77_rt::Complex32::new(3.750000_f32, -3.000000_f32);
            a_zil[10] = etch_f77_rt::Complex32::new(2.500000_f32, -2.250000_f32);
            a_zil[11] = etch_f77_rt::Complex32::new(-2.500000_f32, -0.250000_f32);
            a_zil[12] = etch_f77_rt::Complex32::new(0.250000_f32, 1.000000_f32);
            a_zil[13] = etch_f77_rt::Complex32::new(2.000000_f32, 2.750000_f32);
            a_zil[14] = etch_f77_rt::Complex32::new(-2.500000_f32, -0.750000_f32);
            a_zil[15] = etch_f77_rt::Complex32::new(0.500000_f32, 1.500000_f32);
            a_zil[16] = etch_f77_rt::Complex32::new(1.750000_f32, 1.750000_f32);
            a_zil[17] = etch_f77_rt::Complex32::new(-2.500000_f32, 3.500000_f32);
            a_zil[18] = etch_f77_rt::Complex32::new(3.000000_f32, 3.250000_f32);
            a_zil[19] = etch_f77_rt::Complex32::new(-0.250000_f32, -1.250000_f32);
            a_zil[20] = etch_f77_rt::Complex32::new(-1.000000_f32, 2.250000_f32);
            a_zil[21] = etch_f77_rt::Complex32::new(-2.250000_f32, -3.250000_f32);
            a_zil[22] = etch_f77_rt::Complex32::new(-1.000000_f32, 3.500000_f32);
            a_zil[23] = etch_f77_rt::Complex32::new(2.500000_f32, -2.250000_f32);
            a_zil[24] = etch_f77_rt::Complex32::new(1.000000_f32, -2.250000_f32);
            a_zil[25] = etch_f77_rt::Complex32::new(1.500000_f32, -3.000000_f32);
            a_zil[26] = etch_f77_rt::Complex32::new(-2.500000_f32, 2.750000_f32);
            a_zil[27] = etch_f77_rt::Complex32::new(-0.250000_f32, -2.500000_f32);
            a_zil[28] = etch_f77_rt::Complex32::new(-2.500000_f32, 1.250000_f32);
            a_zil[29] = etch_f77_rt::Complex32::new(-0.500000_f32, 0.500000_f32);
            a_zil[30] = etch_f77_rt::Complex32::new(-1.000000_f32, 1.250000_f32);
            a_zil[31] = etch_f77_rt::Complex32::new(1.000000_f32, -3.500000_f32);
            let mut a_ilim: i32 = 4i32;
            let mut a_zol: etch_f77_rt::Complex32 = etch_f77_rt::Complex32::new(3.500000_f32, -3.750000_f32);
            smcccs(&mut a_ctemp, &a_zil, a_ilim, a_zol);
            out.push_str(&format!("CASE {:2}\n", 3));
            for (idx0, &val) in a_ctemp.iter().enumerate() {
                if val == etch_f77_rt::Complex32::new(0.0_f32, 0.0_f32) { continue; }
                out.push_str(&format!("   CTEMP({:4})={:08X},{:08X}\n", idx0 + 1, val.re.to_bits(), val.im.to_bits()));
            }
        }
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/smcccs.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
