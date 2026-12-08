//! Port of `vendor/nastran95/mis/sumphi.f` (`FUNCTION SUMPHI`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

#[allow(unused_mut, unused_variables, unused_assignments, unused_parens, clippy::all)]
/// Port of Fortran `FUNCTION SUMPHI`.
pub fn sumphi(ixr: i32, iyr: i32, nd1: &[i32], ndn: &[i32], capphi: &[etch_f77_rt::Complex32], dss: &[etch_f77_rt::Complex32], n: i32, m: i32, asym: bool) -> etch_f77_rt::Complex32 {
    let mut sumphi: etch_f77_rt::Complex32 = etch_f77_rt::Complex32::new(0.0f32, 0.0f32);
    let mut i: i32 = 0i32;
    let mut ijphi: i32 = 0i32;
    let mut ip: i32 = 0i32;
    let mut iphi: i32 = 0i32;
    let mut ixs: i32 = 0i32;
    let mut iys: i32 = 0i32;
    let mut j: i32 = 0i32;
    let mut l: i32 = 0i32;
    let mut ltot: i32 = 0i32;
    let mut s: f32 = 0.0f32;
    let mut __do_end_2: i32 = 0;
    let mut __do_step_2: i32 = 1;
    let mut __do_end_8: i32 = 0;
    let mut __do_step_8: i32 = 1;
    let mut __label: i32 = 0;
    'dispatch: loop {
        match __label {
            0 => {
                sumphi = etch_f77_rt::Complex32::new(0.0_f32, 0.0_f32);
                if ixr == 0 {
                    return sumphi;
                }
                i = 1;
                __do_end_2 = ixr;
                __do_step_2 = 1;
                if (__do_step_2 > 0 && i <= __do_end_2) || (__do_step_2 < 0 && i >= __do_end_2) {
                    __label = 1000002;
                } else {
                    __label = 2000002;
                }
            }
            1000002 => {
                ixs = i - 1;
                ip = ixr - ixs;
                ltot = 2 * ip + 1;
                iphi = ( ip * ( ip + 1 ) ) / 2;
                iys = iyr - ixr + ixs;
                l = 1;
                __do_end_8 = ltot;
                __do_step_8 = 1;
                if (__do_step_8 > 0 && l <= __do_end_8) || (__do_step_8 < 0 && l >= __do_end_8) {
                    __label = 1000008;
                } else {
                    __label = 2000008;
                }
            }
            1000008 => {
                if asym && iys == 0 {
                    __label = 200;
                    continue 'dispatch;
                }
                j = i32::abs(iys) + 1;
                if ! ( i >= (nd1[etch_f77_rt::f_idx(j)]) && i <= ndn[etch_f77_rt::f_idx(j)] ) {
                    __label = 200;
                    continue 'dispatch;
                }
                s = 1.0_f32;
                if asym && iys < 0 {
                    s = -s;
                }
                ijphi = iphi + 1 + i32::abs(iyr - iys);
                sumphi = sumphi + s * capphi[etch_f77_rt::f_idx(ijphi)] * dss[etch_f77_rt::f_idx2(i, j, n)];
                __label = 200;
            }
            200 => {
                iys = iys + 1;
                l = l + __do_step_8;
                if (__do_step_8 > 0 && l <= __do_end_8) || (__do_step_8 < 0 && l >= __do_end_8) {
                    __label = 1000008;
                    continue 'dispatch;
                }
                __label = 2000008;
            }
            2000008 => {
                i = i + __do_step_2;
                if (__do_step_2 > 0 && i <= __do_end_2) || (__do_step_2 < 0 && i >= __do_end_2) {
                    __label = 1000002;
                    continue 'dispatch;
                }
                __label = 2000002;
            }
            2000002 => {
                return sumphi;
            }
            _ => break,
        }
    }
    sumphi
}

#[cfg(test)]
#[allow(unused_mut)]
mod rusty_parity_tests {
    use super::*;

    #[test]
    fn sumphi_matches_gfortran_oracle_bit_exact() {
        let mut out = String::new();
        // ---- CASE 1 ----
        {
            let mut a_ixr: i32 = 1i32;
            let mut a_iyr: i32 = 1i32;
            let mut a_nd1: Vec<i32> = vec![0i32; 2048];
            a_nd1[0] = 1i32;
            a_nd1[1] = 2i32;
            a_nd1[2] = 3i32;
            a_nd1[3] = 4i32;
            a_nd1[4] = 1i32;
            a_nd1[5] = 2i32;
            a_nd1[6] = 3i32;
            a_nd1[7] = 4i32;
            a_nd1[8] = 1i32;
            a_nd1[9] = 2i32;
            a_nd1[10] = 3i32;
            a_nd1[11] = 4i32;
            a_nd1[12] = 1i32;
            a_nd1[13] = 2i32;
            a_nd1[14] = 3i32;
            a_nd1[15] = 4i32;
            a_nd1[16] = 1i32;
            a_nd1[17] = 2i32;
            a_nd1[18] = 3i32;
            a_nd1[19] = 4i32;
            a_nd1[20] = 1i32;
            a_nd1[21] = 2i32;
            a_nd1[22] = 3i32;
            a_nd1[23] = 4i32;
            a_nd1[24] = 1i32;
            a_nd1[25] = 2i32;
            a_nd1[26] = 3i32;
            a_nd1[27] = 4i32;
            a_nd1[28] = 1i32;
            a_nd1[29] = 2i32;
            a_nd1[30] = 3i32;
            a_nd1[31] = 4i32;
            let mut a_ndn: Vec<i32> = vec![0i32; 2048];
            a_ndn[0] = 1i32;
            a_ndn[1] = 2i32;
            a_ndn[2] = 3i32;
            a_ndn[3] = 4i32;
            a_ndn[4] = 1i32;
            a_ndn[5] = 2i32;
            a_ndn[6] = 3i32;
            a_ndn[7] = 4i32;
            a_ndn[8] = 1i32;
            a_ndn[9] = 2i32;
            a_ndn[10] = 3i32;
            a_ndn[11] = 4i32;
            a_ndn[12] = 1i32;
            a_ndn[13] = 2i32;
            a_ndn[14] = 3i32;
            a_ndn[15] = 4i32;
            a_ndn[16] = 1i32;
            a_ndn[17] = 2i32;
            a_ndn[18] = 3i32;
            a_ndn[19] = 4i32;
            a_ndn[20] = 1i32;
            a_ndn[21] = 2i32;
            a_ndn[22] = 3i32;
            a_ndn[23] = 4i32;
            a_ndn[24] = 1i32;
            a_ndn[25] = 2i32;
            a_ndn[26] = 3i32;
            a_ndn[27] = 4i32;
            a_ndn[28] = 1i32;
            a_ndn[29] = 2i32;
            a_ndn[30] = 3i32;
            a_ndn[31] = 4i32;
            let mut a_capphi: Vec<etch_f77_rt::Complex32> = vec![etch_f77_rt::Complex32::new(0.0f32, 0.0f32); 2048];
            a_capphi[0] = etch_f77_rt::Complex32::new(-1.000000_f32, -3.000000_f32);
            a_capphi[1] = etch_f77_rt::Complex32::new(-3.750000_f32, 1.500000_f32);
            a_capphi[2] = etch_f77_rt::Complex32::new(-0.750000_f32, 3.500000_f32);
            a_capphi[3] = etch_f77_rt::Complex32::new(3.500000_f32, -2.000000_f32);
            a_capphi[4] = etch_f77_rt::Complex32::new(1.750000_f32, 0.250000_f32);
            a_capphi[5] = etch_f77_rt::Complex32::new(-1.500000_f32, -1.500000_f32);
            a_capphi[6] = etch_f77_rt::Complex32::new(3.500000_f32, -0.750000_f32);
            a_capphi[7] = etch_f77_rt::Complex32::new(-3.750000_f32, -1.750000_f32);
            a_capphi[8] = etch_f77_rt::Complex32::new(1.250000_f32, 1.750000_f32);
            a_capphi[9] = etch_f77_rt::Complex32::new(-2.750000_f32, 1.250000_f32);
            a_capphi[10] = etch_f77_rt::Complex32::new(0.750000_f32, -1.250000_f32);
            a_capphi[11] = etch_f77_rt::Complex32::new(-1.000000_f32, 0.750000_f32);
            a_capphi[12] = etch_f77_rt::Complex32::new(0.750000_f32, -0.500000_f32);
            a_capphi[13] = etch_f77_rt::Complex32::new(1.750000_f32, -0.500000_f32);
            a_capphi[14] = etch_f77_rt::Complex32::new(-1.750000_f32, -3.750000_f32);
            a_capphi[15] = etch_f77_rt::Complex32::new(-1.250000_f32, -1.250000_f32);
            a_capphi[16] = etch_f77_rt::Complex32::new(-0.500000_f32, 0.500000_f32);
            a_capphi[17] = etch_f77_rt::Complex32::new(3.750000_f32, -1.750000_f32);
            a_capphi[18] = etch_f77_rt::Complex32::new(0.750000_f32, -3.750000_f32);
            a_capphi[19] = etch_f77_rt::Complex32::new(2.500000_f32, -1.000000_f32);
            a_capphi[20] = etch_f77_rt::Complex32::new(0.250000_f32, 3.500000_f32);
            a_capphi[21] = etch_f77_rt::Complex32::new(3.750000_f32, 2.500000_f32);
            a_capphi[22] = etch_f77_rt::Complex32::new(3.000000_f32, 1.500000_f32);
            a_capphi[23] = etch_f77_rt::Complex32::new(-2.500000_f32, -2.000000_f32);
            a_capphi[24] = etch_f77_rt::Complex32::new(-3.750000_f32, 0.500000_f32);
            a_capphi[25] = etch_f77_rt::Complex32::new(-2.250000_f32, 0.750000_f32);
            a_capphi[26] = etch_f77_rt::Complex32::new(2.750000_f32, 3.000000_f32);
            a_capphi[27] = etch_f77_rt::Complex32::new(2.500000_f32, -1.250000_f32);
            a_capphi[28] = etch_f77_rt::Complex32::new(3.000000_f32, 0.250000_f32);
            a_capphi[29] = etch_f77_rt::Complex32::new(2.750000_f32, 0.750000_f32);
            a_capphi[30] = etch_f77_rt::Complex32::new(3.000000_f32, -1.000000_f32);
            a_capphi[31] = etch_f77_rt::Complex32::new(-0.750000_f32, 2.750000_f32);
            let mut a_dss: Vec<etch_f77_rt::Complex32> = vec![etch_f77_rt::Complex32::new(0.0f32, 0.0f32); 2048];
            a_dss[0] = etch_f77_rt::Complex32::new(-3.250000_f32, 1.250000_f32);
            a_dss[1] = etch_f77_rt::Complex32::new(-3.750000_f32, 2.250000_f32);
            a_dss[2] = etch_f77_rt::Complex32::new(-3.500000_f32, 2.000000_f32);
            a_dss[3] = etch_f77_rt::Complex32::new(3.500000_f32, 0.500000_f32);
            a_dss[4] = etch_f77_rt::Complex32::new(-1.250000_f32, 1.500000_f32);
            a_dss[5] = etch_f77_rt::Complex32::new(0.750000_f32, 0.750000_f32);
            a_dss[6] = etch_f77_rt::Complex32::new(1.750000_f32, 3.750000_f32);
            a_dss[7] = etch_f77_rt::Complex32::new(1.750000_f32, 3.000000_f32);
            a_dss[8] = etch_f77_rt::Complex32::new(0.750000_f32, -0.500000_f32);
            a_dss[9] = etch_f77_rt::Complex32::new(-1.250000_f32, 3.750000_f32);
            a_dss[10] = etch_f77_rt::Complex32::new(-1.000000_f32, 1.750000_f32);
            a_dss[11] = etch_f77_rt::Complex32::new(-3.250000_f32, 2.750000_f32);
            a_dss[12] = etch_f77_rt::Complex32::new(-3.000000_f32, -1.000000_f32);
            a_dss[13] = etch_f77_rt::Complex32::new(-1.750000_f32, 1.500000_f32);
            a_dss[14] = etch_f77_rt::Complex32::new(-2.250000_f32, -1.500000_f32);
            a_dss[15] = etch_f77_rt::Complex32::new(3.500000_f32, -3.750000_f32);
            a_dss[16] = etch_f77_rt::Complex32::new(-1.750000_f32, 2.500000_f32);
            a_dss[17] = etch_f77_rt::Complex32::new(-2.750000_f32, 3.000000_f32);
            a_dss[18] = etch_f77_rt::Complex32::new(-1.000000_f32, 3.750000_f32);
            a_dss[19] = etch_f77_rt::Complex32::new(-1.000000_f32, -2.750000_f32);
            a_dss[20] = etch_f77_rt::Complex32::new(1.000000_f32, 2.500000_f32);
            a_dss[21] = etch_f77_rt::Complex32::new(-2.500000_f32, -3.750000_f32);
            a_dss[22] = etch_f77_rt::Complex32::new(1.500000_f32, 3.750000_f32);
            a_dss[23] = etch_f77_rt::Complex32::new(-3.750000_f32, 3.500000_f32);
            a_dss[24] = etch_f77_rt::Complex32::new(-1.250000_f32, 1.500000_f32);
            a_dss[25] = etch_f77_rt::Complex32::new(0.250000_f32, -2.250000_f32);
            a_dss[26] = etch_f77_rt::Complex32::new(-0.750000_f32, -0.250000_f32);
            a_dss[27] = etch_f77_rt::Complex32::new(-1.000000_f32, 2.250000_f32);
            a_dss[28] = etch_f77_rt::Complex32::new(0.750000_f32, 0.750000_f32);
            a_dss[29] = etch_f77_rt::Complex32::new(-0.250000_f32, -0.500000_f32);
            a_dss[30] = etch_f77_rt::Complex32::new(3.000000_f32, 3.750000_f32);
            a_dss[31] = etch_f77_rt::Complex32::new(2.500000_f32, 0.750000_f32);
            let mut a_n: i32 = 4i32;
            let mut a_m: i32 = 2i32;
            let mut a_asym: bool = true;
            let res_val = sumphi(a_ixr, a_iyr, &a_nd1, &a_ndn, &a_capphi, &a_dss, a_n, a_m, a_asym);
            out.push_str(&format!("CASE {:2}\n", 1));
            out.push_str(&format!("     RET({:4})={:08X},{:08X}\n", 1, res_val.re.to_bits(), res_val.im.to_bits()));
        }
        // ---- CASE 2 ----
        {
            let mut a_ixr: i32 = 1i32;
            let mut a_iyr: i32 = 1i32;
            let mut a_nd1: Vec<i32> = vec![0i32; 2048];
            a_nd1[0] = 4i32;
            a_nd1[1] = 1i32;
            a_nd1[2] = 2i32;
            a_nd1[3] = 3i32;
            a_nd1[4] = 4i32;
            a_nd1[5] = 1i32;
            a_nd1[6] = 2i32;
            a_nd1[7] = 3i32;
            a_nd1[8] = 4i32;
            a_nd1[9] = 1i32;
            a_nd1[10] = 2i32;
            a_nd1[11] = 3i32;
            a_nd1[12] = 4i32;
            a_nd1[13] = 1i32;
            a_nd1[14] = 2i32;
            a_nd1[15] = 3i32;
            a_nd1[16] = 4i32;
            a_nd1[17] = 1i32;
            a_nd1[18] = 2i32;
            a_nd1[19] = 3i32;
            a_nd1[20] = 4i32;
            a_nd1[21] = 1i32;
            a_nd1[22] = 2i32;
            a_nd1[23] = 3i32;
            a_nd1[24] = 4i32;
            a_nd1[25] = 1i32;
            a_nd1[26] = 2i32;
            a_nd1[27] = 3i32;
            a_nd1[28] = 4i32;
            a_nd1[29] = 1i32;
            a_nd1[30] = 2i32;
            a_nd1[31] = 3i32;
            let mut a_ndn: Vec<i32> = vec![0i32; 2048];
            a_ndn[0] = 4i32;
            a_ndn[1] = 1i32;
            a_ndn[2] = 2i32;
            a_ndn[3] = 3i32;
            a_ndn[4] = 4i32;
            a_ndn[5] = 1i32;
            a_ndn[6] = 2i32;
            a_ndn[7] = 3i32;
            a_ndn[8] = 4i32;
            a_ndn[9] = 1i32;
            a_ndn[10] = 2i32;
            a_ndn[11] = 3i32;
            a_ndn[12] = 4i32;
            a_ndn[13] = 1i32;
            a_ndn[14] = 2i32;
            a_ndn[15] = 3i32;
            a_ndn[16] = 4i32;
            a_ndn[17] = 1i32;
            a_ndn[18] = 2i32;
            a_ndn[19] = 3i32;
            a_ndn[20] = 4i32;
            a_ndn[21] = 1i32;
            a_ndn[22] = 2i32;
            a_ndn[23] = 3i32;
            a_ndn[24] = 4i32;
            a_ndn[25] = 1i32;
            a_ndn[26] = 2i32;
            a_ndn[27] = 3i32;
            a_ndn[28] = 4i32;
            a_ndn[29] = 1i32;
            a_ndn[30] = 2i32;
            a_ndn[31] = 3i32;
            let mut a_capphi: Vec<etch_f77_rt::Complex32> = vec![etch_f77_rt::Complex32::new(0.0f32, 0.0f32); 2048];
            a_capphi[0] = etch_f77_rt::Complex32::new(3.000000_f32, 2.500000_f32);
            a_capphi[1] = etch_f77_rt::Complex32::new(1.000000_f32, -3.500000_f32);
            a_capphi[2] = etch_f77_rt::Complex32::new(3.000000_f32, -2.000000_f32);
            a_capphi[3] = etch_f77_rt::Complex32::new(0.500000_f32, 2.250000_f32);
            a_capphi[4] = etch_f77_rt::Complex32::new(3.250000_f32, 1.000000_f32);
            a_capphi[5] = etch_f77_rt::Complex32::new(-1.750000_f32, 0.500000_f32);
            a_capphi[6] = etch_f77_rt::Complex32::new(2.750000_f32, -1.500000_f32);
            a_capphi[7] = etch_f77_rt::Complex32::new(1.500000_f32, -1.000000_f32);
            a_capphi[8] = etch_f77_rt::Complex32::new(3.500000_f32, 2.750000_f32);
            a_capphi[9] = etch_f77_rt::Complex32::new(-0.750000_f32, -3.500000_f32);
            a_capphi[10] = etch_f77_rt::Complex32::new(-3.500000_f32, 0.250000_f32);
            a_capphi[11] = etch_f77_rt::Complex32::new(-1.500000_f32, 3.250000_f32);
            a_capphi[12] = etch_f77_rt::Complex32::new(0.250000_f32, 0.500000_f32);
            a_capphi[13] = etch_f77_rt::Complex32::new(3.750000_f32, -0.750000_f32);
            a_capphi[14] = etch_f77_rt::Complex32::new(0.250000_f32, -3.750000_f32);
            a_capphi[15] = etch_f77_rt::Complex32::new(-1.750000_f32, 1.500000_f32);
            a_capphi[16] = etch_f77_rt::Complex32::new(3.000000_f32, 2.000000_f32);
            a_capphi[17] = etch_f77_rt::Complex32::new(-1.750000_f32, 2.500000_f32);
            a_capphi[18] = etch_f77_rt::Complex32::new(-0.500000_f32, -1.250000_f32);
            a_capphi[19] = etch_f77_rt::Complex32::new(0.750000_f32, 0.750000_f32);
            a_capphi[20] = etch_f77_rt::Complex32::new(-3.500000_f32, 1.500000_f32);
            a_capphi[21] = etch_f77_rt::Complex32::new(-2.000000_f32, -2.500000_f32);
            a_capphi[22] = etch_f77_rt::Complex32::new(2.500000_f32, -3.000000_f32);
            a_capphi[23] = etch_f77_rt::Complex32::new(-2.750000_f32, -2.500000_f32);
            a_capphi[24] = etch_f77_rt::Complex32::new(3.500000_f32, -0.250000_f32);
            a_capphi[25] = etch_f77_rt::Complex32::new(-2.500000_f32, -1.750000_f32);
            a_capphi[26] = etch_f77_rt::Complex32::new(3.250000_f32, 3.750000_f32);
            a_capphi[27] = etch_f77_rt::Complex32::new(-3.000000_f32, -3.750000_f32);
            a_capphi[28] = etch_f77_rt::Complex32::new(-3.000000_f32, -1.000000_f32);
            a_capphi[29] = etch_f77_rt::Complex32::new(-2.000000_f32, -3.000000_f32);
            a_capphi[30] = etch_f77_rt::Complex32::new(3.500000_f32, -2.000000_f32);
            a_capphi[31] = etch_f77_rt::Complex32::new(3.500000_f32, 1.500000_f32);
            let mut a_dss: Vec<etch_f77_rt::Complex32> = vec![etch_f77_rt::Complex32::new(0.0f32, 0.0f32); 2048];
            a_dss[0] = etch_f77_rt::Complex32::new(-0.750000_f32, 3.250000_f32);
            a_dss[1] = etch_f77_rt::Complex32::new(0.750000_f32, -2.250000_f32);
            a_dss[2] = etch_f77_rt::Complex32::new(-1.500000_f32, 3.750000_f32);
            a_dss[3] = etch_f77_rt::Complex32::new(1.500000_f32, 1.750000_f32);
            a_dss[4] = etch_f77_rt::Complex32::new(0.750000_f32, -1.250000_f32);
            a_dss[5] = etch_f77_rt::Complex32::new(2.750000_f32, -0.250000_f32);
            a_dss[6] = etch_f77_rt::Complex32::new(3.250000_f32, 3.750000_f32);
            a_dss[7] = etch_f77_rt::Complex32::new(-3.250000_f32, 2.500000_f32);
            a_dss[8] = etch_f77_rt::Complex32::new(0.750000_f32, 0.750000_f32);
            a_dss[9] = etch_f77_rt::Complex32::new(3.250000_f32, 0.500000_f32);
            a_dss[10] = etch_f77_rt::Complex32::new(-1.000000_f32, -0.500000_f32);
            a_dss[11] = etch_f77_rt::Complex32::new(1.000000_f32, 3.500000_f32);
            a_dss[12] = etch_f77_rt::Complex32::new(-0.250000_f32, -0.750000_f32);
            a_dss[13] = etch_f77_rt::Complex32::new(-1.500000_f32, -0.500000_f32);
            a_dss[14] = etch_f77_rt::Complex32::new(-3.750000_f32, 0.250000_f32);
            a_dss[15] = etch_f77_rt::Complex32::new(1.250000_f32, -0.250000_f32);
            a_dss[16] = etch_f77_rt::Complex32::new(2.750000_f32, 0.250000_f32);
            a_dss[17] = etch_f77_rt::Complex32::new(1.500000_f32, -3.500000_f32);
            a_dss[18] = etch_f77_rt::Complex32::new(0.750000_f32, -3.000000_f32);
            a_dss[19] = etch_f77_rt::Complex32::new(3.250000_f32, -0.250000_f32);
            a_dss[20] = etch_f77_rt::Complex32::new(1.750000_f32, 0.250000_f32);
            a_dss[21] = etch_f77_rt::Complex32::new(-1.750000_f32, 2.500000_f32);
            a_dss[22] = etch_f77_rt::Complex32::new(2.750000_f32, 1.500000_f32);
            a_dss[23] = etch_f77_rt::Complex32::new(1.000000_f32, 2.250000_f32);
            a_dss[24] = etch_f77_rt::Complex32::new(-1.500000_f32, -0.500000_f32);
            a_dss[25] = etch_f77_rt::Complex32::new(-1.500000_f32, -1.750000_f32);
            a_dss[26] = etch_f77_rt::Complex32::new(-3.250000_f32, 0.750000_f32);
            a_dss[27] = etch_f77_rt::Complex32::new(2.000000_f32, 1.250000_f32);
            a_dss[28] = etch_f77_rt::Complex32::new(0.500000_f32, -0.250000_f32);
            a_dss[29] = etch_f77_rt::Complex32::new(-2.500000_f32, -2.000000_f32);
            a_dss[30] = etch_f77_rt::Complex32::new(1.750000_f32, -3.500000_f32);
            a_dss[31] = etch_f77_rt::Complex32::new(-2.250000_f32, -3.750000_f32);
            let mut a_n: i32 = 3i32;
            let mut a_m: i32 = 1i32;
            let mut a_asym: bool = false;
            let res_val = sumphi(a_ixr, a_iyr, &a_nd1, &a_ndn, &a_capphi, &a_dss, a_n, a_m, a_asym);
            out.push_str(&format!("CASE {:2}\n", 2));
            out.push_str(&format!("     RET({:4})={:08X},{:08X}\n", 1, res_val.re.to_bits(), res_val.im.to_bits()));
        }
        // ---- CASE 3 ----
        {
            let mut a_ixr: i32 = 4i32;
            let mut a_iyr: i32 = 3i32;
            let mut a_nd1: Vec<i32> = vec![0i32; 2048];
            a_nd1[0] = 3i32;
            a_nd1[1] = 4i32;
            a_nd1[2] = 1i32;
            a_nd1[3] = 2i32;
            a_nd1[4] = 3i32;
            a_nd1[5] = 4i32;
            a_nd1[6] = 1i32;
            a_nd1[7] = 2i32;
            a_nd1[8] = 3i32;
            a_nd1[9] = 4i32;
            a_nd1[10] = 1i32;
            a_nd1[11] = 2i32;
            a_nd1[12] = 3i32;
            a_nd1[13] = 4i32;
            a_nd1[14] = 1i32;
            a_nd1[15] = 2i32;
            a_nd1[16] = 3i32;
            a_nd1[17] = 4i32;
            a_nd1[18] = 1i32;
            a_nd1[19] = 2i32;
            a_nd1[20] = 3i32;
            a_nd1[21] = 4i32;
            a_nd1[22] = 1i32;
            a_nd1[23] = 2i32;
            a_nd1[24] = 3i32;
            a_nd1[25] = 4i32;
            a_nd1[26] = 1i32;
            a_nd1[27] = 2i32;
            a_nd1[28] = 3i32;
            a_nd1[29] = 4i32;
            a_nd1[30] = 1i32;
            a_nd1[31] = 2i32;
            let mut a_ndn: Vec<i32> = vec![0i32; 2048];
            a_ndn[0] = 3i32;
            a_ndn[1] = 4i32;
            a_ndn[2] = 1i32;
            a_ndn[3] = 2i32;
            a_ndn[4] = 3i32;
            a_ndn[5] = 4i32;
            a_ndn[6] = 1i32;
            a_ndn[7] = 2i32;
            a_ndn[8] = 3i32;
            a_ndn[9] = 4i32;
            a_ndn[10] = 1i32;
            a_ndn[11] = 2i32;
            a_ndn[12] = 3i32;
            a_ndn[13] = 4i32;
            a_ndn[14] = 1i32;
            a_ndn[15] = 2i32;
            a_ndn[16] = 3i32;
            a_ndn[17] = 4i32;
            a_ndn[18] = 1i32;
            a_ndn[19] = 2i32;
            a_ndn[20] = 3i32;
            a_ndn[21] = 4i32;
            a_ndn[22] = 1i32;
            a_ndn[23] = 2i32;
            a_ndn[24] = 3i32;
            a_ndn[25] = 4i32;
            a_ndn[26] = 1i32;
            a_ndn[27] = 2i32;
            a_ndn[28] = 3i32;
            a_ndn[29] = 4i32;
            a_ndn[30] = 1i32;
            a_ndn[31] = 2i32;
            let mut a_capphi: Vec<etch_f77_rt::Complex32> = vec![etch_f77_rt::Complex32::new(0.0f32, 0.0f32); 2048];
            a_capphi[0] = etch_f77_rt::Complex32::new(-3.250000_f32, -2.750000_f32);
            a_capphi[1] = etch_f77_rt::Complex32::new(0.750000_f32, -2.750000_f32);
            a_capphi[2] = etch_f77_rt::Complex32::new(-3.250000_f32, 0.750000_f32);
            a_capphi[3] = etch_f77_rt::Complex32::new(3.500000_f32, -3.250000_f32);
            a_capphi[4] = etch_f77_rt::Complex32::new(3.000000_f32, 3.250000_f32);
            a_capphi[5] = etch_f77_rt::Complex32::new(-2.250000_f32, -0.750000_f32);
            a_capphi[6] = etch_f77_rt::Complex32::new(-3.000000_f32, 0.750000_f32);
            a_capphi[7] = etch_f77_rt::Complex32::new(-2.250000_f32, 3.000000_f32);
            a_capphi[8] = etch_f77_rt::Complex32::new(1.000000_f32, -1.250000_f32);
            a_capphi[9] = etch_f77_rt::Complex32::new(2.000000_f32, 3.500000_f32);
            a_capphi[10] = etch_f77_rt::Complex32::new(-1.250000_f32, -3.750000_f32);
            a_capphi[11] = etch_f77_rt::Complex32::new(0.750000_f32, -1.750000_f32);
            a_capphi[12] = etch_f77_rt::Complex32::new(3.000000_f32, 2.000000_f32);
            a_capphi[13] = etch_f77_rt::Complex32::new(1.000000_f32, 2.000000_f32);
            a_capphi[14] = etch_f77_rt::Complex32::new(-3.250000_f32, 0.500000_f32);
            a_capphi[15] = etch_f77_rt::Complex32::new(0.750000_f32, -1.500000_f32);
            a_capphi[16] = etch_f77_rt::Complex32::new(-2.750000_f32, -2.750000_f32);
            a_capphi[17] = etch_f77_rt::Complex32::new(-0.750000_f32, -1.000000_f32);
            a_capphi[18] = etch_f77_rt::Complex32::new(2.000000_f32, 2.500000_f32);
            a_capphi[19] = etch_f77_rt::Complex32::new(0.750000_f32, -2.000000_f32);
            a_capphi[20] = etch_f77_rt::Complex32::new(-1.750000_f32, 1.000000_f32);
            a_capphi[21] = etch_f77_rt::Complex32::new(-0.750000_f32, 2.000000_f32);
            a_capphi[22] = etch_f77_rt::Complex32::new(1.250000_f32, 2.000000_f32);
            a_capphi[23] = etch_f77_rt::Complex32::new(-1.000000_f32, 3.250000_f32);
            a_capphi[24] = etch_f77_rt::Complex32::new(-3.500000_f32, -1.000000_f32);
            a_capphi[25] = etch_f77_rt::Complex32::new(0.750000_f32, 2.750000_f32);
            a_capphi[26] = etch_f77_rt::Complex32::new(-3.250000_f32, -2.500000_f32);
            a_capphi[27] = etch_f77_rt::Complex32::new(-1.750000_f32, -1.000000_f32);
            a_capphi[28] = etch_f77_rt::Complex32::new(-0.500000_f32, 2.250000_f32);
            a_capphi[29] = etch_f77_rt::Complex32::new(3.750000_f32, 3.750000_f32);
            a_capphi[30] = etch_f77_rt::Complex32::new(2.250000_f32, 1.500000_f32);
            a_capphi[31] = etch_f77_rt::Complex32::new(1.750000_f32, 0.750000_f32);
            let mut a_dss: Vec<etch_f77_rt::Complex32> = vec![etch_f77_rt::Complex32::new(0.0f32, 0.0f32); 2048];
            a_dss[0] = etch_f77_rt::Complex32::new(-3.500000_f32, 3.000000_f32);
            a_dss[1] = etch_f77_rt::Complex32::new(3.250000_f32, -3.000000_f32);
            a_dss[2] = etch_f77_rt::Complex32::new(-1.500000_f32, -2.500000_f32);
            a_dss[3] = etch_f77_rt::Complex32::new(3.750000_f32, -2.500000_f32);
            a_dss[4] = etch_f77_rt::Complex32::new(3.250000_f32, -3.750000_f32);
            a_dss[5] = etch_f77_rt::Complex32::new(3.250000_f32, 3.750000_f32);
            a_dss[6] = etch_f77_rt::Complex32::new(-1.750000_f32, 2.750000_f32);
            a_dss[7] = etch_f77_rt::Complex32::new(3.500000_f32, 1.000000_f32);
            a_dss[8] = etch_f77_rt::Complex32::new(1.500000_f32, 3.750000_f32);
            a_dss[9] = etch_f77_rt::Complex32::new(2.750000_f32, 1.500000_f32);
            a_dss[10] = etch_f77_rt::Complex32::new(-2.500000_f32, -3.500000_f32);
            a_dss[11] = etch_f77_rt::Complex32::new(-1.250000_f32, 1.750000_f32);
            a_dss[12] = etch_f77_rt::Complex32::new(1.750000_f32, -2.000000_f32);
            a_dss[13] = etch_f77_rt::Complex32::new(3.500000_f32, -2.750000_f32);
            a_dss[14] = etch_f77_rt::Complex32::new(1.500000_f32, 3.250000_f32);
            a_dss[15] = etch_f77_rt::Complex32::new(3.250000_f32, 3.250000_f32);
            a_dss[16] = etch_f77_rt::Complex32::new(-3.000000_f32, 0.500000_f32);
            a_dss[17] = etch_f77_rt::Complex32::new(3.250000_f32, 3.250000_f32);
            a_dss[18] = etch_f77_rt::Complex32::new(-1.000000_f32, 2.750000_f32);
            a_dss[19] = etch_f77_rt::Complex32::new(0.750000_f32, 3.250000_f32);
            a_dss[20] = etch_f77_rt::Complex32::new(-3.750000_f32, 0.250000_f32);
            a_dss[21] = etch_f77_rt::Complex32::new(1.750000_f32, 0.750000_f32);
            a_dss[22] = etch_f77_rt::Complex32::new(0.250000_f32, -0.750000_f32);
            a_dss[23] = etch_f77_rt::Complex32::new(1.750000_f32, -2.500000_f32);
            a_dss[24] = etch_f77_rt::Complex32::new(-0.750000_f32, 0.750000_f32);
            a_dss[25] = etch_f77_rt::Complex32::new(-2.000000_f32, -2.250000_f32);
            a_dss[26] = etch_f77_rt::Complex32::new(-1.500000_f32, -1.750000_f32);
            a_dss[27] = etch_f77_rt::Complex32::new(-0.250000_f32, 3.500000_f32);
            a_dss[28] = etch_f77_rt::Complex32::new(-1.500000_f32, -3.000000_f32);
            a_dss[29] = etch_f77_rt::Complex32::new(-3.750000_f32, 2.500000_f32);
            a_dss[30] = etch_f77_rt::Complex32::new(-2.750000_f32, -2.000000_f32);
            a_dss[31] = etch_f77_rt::Complex32::new(2.500000_f32, 2.750000_f32);
            let mut a_n: i32 = 6i32;
            let mut a_m: i32 = 1i32;
            let mut a_asym: bool = true;
            let res_val = sumphi(a_ixr, a_iyr, &a_nd1, &a_ndn, &a_capphi, &a_dss, a_n, a_m, a_asym);
            out.push_str(&format!("CASE {:2}\n", 3));
            out.push_str(&format!("     RET({:4})={:08X},{:08X}\n", 1, res_val.re.to_bits(), res_val.im.to_bits()));
        }
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/sumphi.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
