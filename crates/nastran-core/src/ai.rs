//! Port of `vendor/nastran95/mis/ai.f` (`FUNCTION AI`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

#[allow(unused_mut, unused_variables, unused_assignments, clippy::all)]
/// Port of Fortran `FUNCTION AI`.
pub fn ai(i: i32, j: i32, k: i32, l: i32, m: i32, n: i32, ip: i32, iq: i32, r: &[f32], z: &[f32]) -> f32 {
    let mut ai: f32 = 0.0f32;
    let mut abs1: f32 = 0.0f32;
    let mut akkl: f32 = 0.0f32;
    let mut akmn: f32 = 0.0f32;
    let mut amkl: f32 = 0.0f32;
    let mut amm: f32 = 0.0f32;
    let mut ammn: f32 = 0.0f32;
    let mut arr: f32 = 0.0f32;
    let mut irr: i32 = 0i32;
    let mut iss: i32 = 0i32;
    let mut mm: i32 = 0i32;
    let mut nn: i32 = 0i32;
    let mut rd: f32 = 0.0f32;
    let mut xx: f32 = 0.0f32;
    let mut __label: i32 = 0;
    'dispatch: loop {
        match __label {
            0 => {
                if r[etch_f77_rt::f_idx(i)] == r[etch_f77_rt::f_idx(j)] {
                    __label = 20;
                    continue 'dispatch;
                }
                rd = r[etch_f77_rt::f_idx(j)];
                if r[etch_f77_rt::f_idx(j)] == 0.0 {
                    rd = r[etch_f77_rt::f_idx(i)];
                }
                abs1 = f32::abs((r[etch_f77_rt::f_idx(i)]-r[etch_f77_rt::f_idx(j)])/rd);
                if abs1 <= 0.0001 {
                    __label = 20;
                    continue 'dispatch;
                }
                amkl = (r[etch_f77_rt::f_idx(l)]*z[etch_f77_rt::f_idx(k)]-r[etch_f77_rt::f_idx(k)]*z[etch_f77_rt::f_idx(l)])/(r[etch_f77_rt::f_idx(l)]-r[etch_f77_rt::f_idx(k)]);
                akkl = (z[etch_f77_rt::f_idx(l)]-z[etch_f77_rt::f_idx(k)])/(r[etch_f77_rt::f_idx(l)]-r[etch_f77_rt::f_idx(k)]);
                ammn = (r[etch_f77_rt::f_idx(n)]*z[etch_f77_rt::f_idx(m)]-r[etch_f77_rt::f_idx(m)]*z[etch_f77_rt::f_idx(n)])/(r[etch_f77_rt::f_idx(n)]-r[etch_f77_rt::f_idx(m)]);
                akmn = (z[etch_f77_rt::f_idx(n)]-z[etch_f77_rt::f_idx(m)])/(r[etch_f77_rt::f_idx(n)]-r[etch_f77_rt::f_idx(m)]);
                if akmn != akkl || ammn != amkl {
                    __label = 30;
                    continue 'dispatch;
                }
                __label = 20;
            }
            20 => {
                ai = 0.0_f32;
                __label = 510;
                continue 'dispatch;
            }
            30 => {
                iss = i32::abs(ip);
                irr = i32::abs(iq);
                match etch_f77_rt::arith_cmp(iq + 1) {
                    -1 => { __label = 100; }
                    0 => { __label = 300; }
                    _ => { __label = 50; }
                }
                continue 'dispatch;
            }
            50 => {
                mm = ip;
                nn = iq + 1;
                ai = crate::bint::bint(i, j, ammn, akmn, mm, nn, &r, &z) - crate::bint::bint(i, j, amkl, akkl, mm, nn, &r, &z);
                __label = 510;
                continue 'dispatch;
            }
            100 => {
                if ip < 0 {
                    __label = 200;
                    continue 'dispatch;
                }
                mm = ip;
                nn = irr - 1;
                ai = crate::f89::f89(i, amkl, akkl, mm, nn, &r) - crate::f89::f89(i, ammn, akmn, mm, nn, &r) - crate::f89::f89(j, amkl, akkl, mm, nn, &r) + crate::f89::f89(j, ammn, akmn, mm, nn, &r);
                arr = (irr) as f32;
                ai = (1.0_f32/(1.0_f32 - arr))*ai;
                __label = 510;
                continue 'dispatch;
            }
            200 => {
                mm = iss;
                nn = irr - 1;
                ai = crate::ff100::ff100(i, amkl, akkl, mm, nn, &r) -crate::ff100::ff100(i, ammn, akmn, mm, nn, &r) - crate::ff100::ff100(j, amkl, akkl, mm, nn, &r) +crate::ff100::ff100(j, ammn, akmn, mm, nn, &r);
                arr = (irr) as f32;
                ai = (1.0_f32/(1.0_f32-arr))*ai;
                __label = 510;
                continue 'dispatch;
            }
            300 => {
                match etch_f77_rt::arith_cmp(ip + 1) {
                    -1 => { __label = 400; }
                    0 => { __label = 500; }
                    _ => { __label = 301; }
                }
                continue 'dispatch;
            }
            301 => {
                mm = ip + 1;
                amm = (mm) as f32;
                xx = (r[etch_f77_rt::f_idx(i)]).powi(mm)/amm;
                ai = ( xx*f32::ln(f32::abs(amkl+akkl*r[etch_f77_rt::f_idx(i)]))-akkl/amm*crate::f89::f89(i, amkl, akkl, mm, 1, &r) -xx*f32::ln(f32::abs(ammn+akmn*r[etch_f77_rt::f_idx(i)]))+akmn/amm*crate::f89::f89(i, ammn, akmn, mm, 1, &r) );
                xx = (r[etch_f77_rt::f_idx(j)]).powi(mm)/amm;
                ai = ( -xx*f32::ln(f32::abs(amkl+akkl*r[etch_f77_rt::f_idx(j)]))+akkl/amm*crate::f89::f89(j, amkl, akkl, mm, 1, &r) +xx*f32::ln(f32::abs(ammn+akmn*r[etch_f77_rt::f_idx(j)]))-akmn/amm*crate::f89::f89(j, ammn, akmn, mm, 1, &r) ) + ai;
                __label = 510;
                continue 'dispatch;
            }
            400 => {
                mm = iss - 1;
                amm = (mm) as f32;
                xx = amm*(r[etch_f77_rt::f_idx(i)]).powi(mm);
                ai = ( -f32::ln(f32::abs(amkl+akkl*r[etch_f77_rt::f_idx(i)]))/xx+akkl/amm*crate::ff100::ff100(i, amkl, akkl, mm, 1, &r) +f32::ln(f32::abs(ammn+akmn*r[etch_f77_rt::f_idx(i)]))/xx-akmn/amm*crate::ff100::ff100(i, ammn, akmn, mm, 1, &r) );
                xx = amm*(r[etch_f77_rt::f_idx(j)]).powi(m);
                ai = ( f32::ln(f32::abs(amkl+akkl*r[etch_f77_rt::f_idx(j)]))/xx-akkl/amm*crate::ff100::ff100(j, amkl, akkl, mm, 1, &r) -f32::ln(f32::abs(ammn+akmn*r[etch_f77_rt::f_idx(j)]))/xx+akmn/amm*crate::ff100::ff100(j, ammn, akmn, mm, 1, &r) ) + ai;
                __label = 510;
                continue 'dispatch;
            }
            500 => {
                ai = crate::f6211::f6211(i, amkl, akkl, &r) - crate::f6211::f6211(i, ammn, akmn, &r) - crate::f6211::f6211(j, amkl, akkl, &r) + crate::f6211::f6211(j, ammn, akmn, &r);
                __label = 510;
            }
            510 => {
                return ai;
            }
            _ => break,
        }
    }
    ai
}

#[cfg(test)]
#[allow(unused_mut)]
mod rusty_parity_tests {
    use super::*;

    #[test]
    fn ai_matches_gfortran_oracle_bit_exact() {
        let mut out = String::new();
        // ---- CASE 1 ----
        {
            let mut a_i: i32 = 2i32;
            let mut a_j: i32 = 5i32;
            let mut a_k: i32 = 5i32;
            let mut a_l: i32 = 1i32;
            let mut a_m: i32 = 1i32;
            let mut a_n: i32 = 4i32;
            let mut a_ip: i32 = 3i32;
            let mut a_iq: i32 = 4i32;
            let mut a_r: Vec<f32> = vec![0.0f32; 2048];
            a_r[0] = -3.250000_f32;
            a_r[1] = -1.000000_f32;
            a_r[2] = 2.750000_f32;
            a_r[3] = 2.500000_f32;
            a_r[4] = -1.500000_f32;
            a_r[5] = -0.250000_f32;
            a_r[6] = -2.250000_f32;
            a_r[7] = -2.000000_f32;
            a_r[8] = -1.250000_f32;
            a_r[9] = -1.750000_f32;
            a_r[10] = -0.500000_f32;
            a_r[11] = -3.750000_f32;
            a_r[12] = 1.750000_f32;
            a_r[13] = -3.750000_f32;
            a_r[14] = -3.500000_f32;
            a_r[15] = 3.000000_f32;
            a_r[16] = -2.250000_f32;
            a_r[17] = -1.000000_f32;
            a_r[18] = 2.250000_f32;
            a_r[19] = 3.250000_f32;
            a_r[20] = -2.500000_f32;
            a_r[21] = -1.000000_f32;
            a_r[22] = -0.750000_f32;
            a_r[23] = 3.500000_f32;
            a_r[24] = -0.500000_f32;
            a_r[25] = 2.750000_f32;
            a_r[26] = -2.500000_f32;
            a_r[27] = -0.500000_f32;
            a_r[28] = 1.750000_f32;
            a_r[29] = -1.250000_f32;
            a_r[30] = 0.250000_f32;
            a_r[31] = 1.500000_f32;
            let mut a_z: Vec<f32> = vec![0.0f32; 2048];
            a_z[0] = 2.250000_f32;
            a_z[1] = -3.250000_f32;
            a_z[2] = 3.000000_f32;
            a_z[3] = -2.750000_f32;
            a_z[4] = -2.250000_f32;
            a_z[5] = 0.750000_f32;
            a_z[6] = 1.500000_f32;
            a_z[7] = 1.250000_f32;
            a_z[8] = 3.750000_f32;
            a_z[9] = -0.750000_f32;
            a_z[10] = -2.500000_f32;
            a_z[11] = -1.000000_f32;
            a_z[12] = 0.750000_f32;
            a_z[13] = 0.750000_f32;
            a_z[14] = 2.250000_f32;
            a_z[15] = -3.250000_f32;
            a_z[16] = -1.750000_f32;
            a_z[17] = 2.500000_f32;
            a_z[18] = 1.500000_f32;
            a_z[19] = 1.500000_f32;
            a_z[20] = -3.500000_f32;
            a_z[21] = 3.500000_f32;
            a_z[22] = 2.000000_f32;
            a_z[23] = 3.500000_f32;
            a_z[24] = -3.500000_f32;
            a_z[25] = 0.750000_f32;
            a_z[26] = -1.500000_f32;
            a_z[27] = 3.500000_f32;
            a_z[28] = -0.500000_f32;
            a_z[29] = 1.000000_f32;
            a_z[30] = -0.500000_f32;
            a_z[31] = 1.500000_f32;
            let res_val = ai(a_i, a_j, a_k, a_l, a_m, a_n, a_ip, a_iq, &a_r, &a_z);
            out.push_str(&format!("CASE {:2}\n", 1));
            out.push_str(&format!("     RET({:4})={:08X}\n", 1, res_val.to_bits()));
        }
        // ---- CASE 2 ----
        {
            let mut a_i: i32 = 1i32;
            let mut a_j: i32 = 1i32;
            let mut a_k: i32 = 1i32;
            let mut a_l: i32 = 1i32;
            let mut a_m: i32 = 1i32;
            let mut a_n: i32 = 3i32;
            let mut a_ip: i32 = 1i32;
            let mut a_iq: i32 = 1i32;
            let mut a_r: Vec<f32> = vec![0.0f32; 2048];
            a_r[0] = 0.000000_f32;
            a_r[1] = 0.000000_f32;
            a_r[2] = 0.000000_f32;
            a_r[3] = 0.000000_f32;
            a_r[4] = -1.750000_f32;
            a_r[5] = -0.250000_f32;
            a_r[6] = 1.500000_f32;
            a_r[7] = -0.750000_f32;
            a_r[8] = -1.500000_f32;
            a_r[9] = -0.250000_f32;
            a_r[10] = -0.250000_f32;
            a_r[11] = 3.000000_f32;
            a_r[12] = 1.500000_f32;
            a_r[13] = 3.750000_f32;
            a_r[14] = -3.250000_f32;
            a_r[15] = -1.500000_f32;
            a_r[16] = -0.500000_f32;
            a_r[17] = -1.250000_f32;
            a_r[18] = -3.750000_f32;
            a_r[19] = 0.750000_f32;
            a_r[20] = -3.500000_f32;
            a_r[21] = -1.250000_f32;
            a_r[22] = -2.000000_f32;
            a_r[23] = 3.250000_f32;
            a_r[24] = -0.500000_f32;
            a_r[25] = 0.250000_f32;
            a_r[26] = -1.000000_f32;
            a_r[27] = -0.750000_f32;
            a_r[28] = -2.000000_f32;
            a_r[29] = 3.000000_f32;
            a_r[30] = 0.000000_f32;
            a_r[31] = -3.000000_f32;
            let mut a_z: Vec<f32> = vec![0.0f32; 2048];
            a_z[0] = 0.000000_f32;
            a_z[1] = 0.000000_f32;
            a_z[2] = 0.000000_f32;
            a_z[3] = 3.250000_f32;
            a_z[4] = 2.250000_f32;
            a_z[5] = -1.000000_f32;
            a_z[6] = 0.250000_f32;
            a_z[7] = -3.750000_f32;
            a_z[8] = -2.500000_f32;
            a_z[9] = 1.000000_f32;
            a_z[10] = 0.000000_f32;
            a_z[11] = 1.250000_f32;
            a_z[12] = -2.750000_f32;
            a_z[13] = 0.250000_f32;
            a_z[14] = 0.500000_f32;
            a_z[15] = 2.750000_f32;
            a_z[16] = -3.750000_f32;
            a_z[17] = -1.500000_f32;
            a_z[18] = -0.750000_f32;
            a_z[19] = -3.500000_f32;
            a_z[20] = -3.000000_f32;
            a_z[21] = -2.750000_f32;
            a_z[22] = -3.000000_f32;
            a_z[23] = 2.250000_f32;
            a_z[24] = -3.750000_f32;
            a_z[25] = 1.250000_f32;
            a_z[26] = 3.000000_f32;
            a_z[27] = 1.000000_f32;
            a_z[28] = 2.250000_f32;
            a_z[29] = -3.500000_f32;
            a_z[30] = -1.500000_f32;
            a_z[31] = -2.750000_f32;
            let res_val = ai(a_i, a_j, a_k, a_l, a_m, a_n, a_ip, a_iq, &a_r, &a_z);
            out.push_str(&format!("CASE {:2}\n", 2));
            out.push_str(&format!("     RET({:4})={:08X}\n", 1, res_val.to_bits()));
        }
        // ---- CASE 3 ----
        {
            let mut a_i: i32 = 3i32;
            let mut a_j: i32 = 2i32;
            let mut a_k: i32 = 1i32;
            let mut a_l: i32 = 2i32;
            let mut a_m: i32 = 3i32;
            let mut a_n: i32 = 6i32;
            let mut a_ip: i32 = 2i32;
            let mut a_iq: i32 = 4i32;
            let mut a_r: Vec<f32> = vec![0.0f32; 2048];
            a_r[0] = -1.750000_f32;
            a_r[1] = -3.000000_f32;
            a_r[2] = 0.500000_f32;
            a_r[3] = -1.750000_f32;
            a_r[4] = 0.750000_f32;
            a_r[5] = 0.750000_f32;
            a_r[6] = -1.000000_f32;
            a_r[7] = 2.000000_f32;
            a_r[8] = -3.250000_f32;
            a_r[9] = -3.250000_f32;
            a_r[10] = -0.750000_f32;
            a_r[11] = -3.750000_f32;
            a_r[12] = 2.750000_f32;
            a_r[13] = -3.750000_f32;
            a_r[14] = 3.250000_f32;
            a_r[15] = 0.500000_f32;
            a_r[16] = 0.750000_f32;
            a_r[17] = 1.500000_f32;
            a_r[18] = 3.500000_f32;
            a_r[19] = 3.500000_f32;
            a_r[20] = 3.000000_f32;
            a_r[21] = 1.500000_f32;
            a_r[22] = 0.750000_f32;
            a_r[23] = 3.000000_f32;
            a_r[24] = 0.500000_f32;
            a_r[25] = 1.250000_f32;
            a_r[26] = 3.750000_f32;
            a_r[27] = 0.500000_f32;
            a_r[28] = 1.750000_f32;
            a_r[29] = -2.500000_f32;
            a_r[30] = 3.250000_f32;
            a_r[31] = 3.000000_f32;
            let mut a_z: Vec<f32> = vec![0.0f32; 2048];
            a_z[0] = -1.500000_f32;
            a_z[1] = -0.500000_f32;
            a_z[2] = -2.750000_f32;
            a_z[3] = -0.750000_f32;
            a_z[4] = -0.750000_f32;
            a_z[5] = 2.750000_f32;
            a_z[6] = -3.750000_f32;
            a_z[7] = -0.250000_f32;
            a_z[8] = -1.250000_f32;
            a_z[9] = 1.750000_f32;
            a_z[10] = -3.500000_f32;
            a_z[11] = 2.500000_f32;
            a_z[12] = -0.750000_f32;
            a_z[13] = 3.000000_f32;
            a_z[14] = 0.750000_f32;
            a_z[15] = 3.750000_f32;
            a_z[16] = 1.250000_f32;
            a_z[17] = 1.750000_f32;
            a_z[18] = 2.500000_f32;
            a_z[19] = -0.250000_f32;
            a_z[20] = -1.250000_f32;
            a_z[21] = -2.250000_f32;
            a_z[22] = -3.500000_f32;
            a_z[23] = -2.250000_f32;
            a_z[24] = 1.500000_f32;
            a_z[25] = 0.750000_f32;
            a_z[26] = 3.000000_f32;
            a_z[27] = 1.750000_f32;
            a_z[28] = -0.750000_f32;
            a_z[29] = 3.250000_f32;
            a_z[30] = -3.000000_f32;
            a_z[31] = -1.250000_f32;
            let res_val = ai(a_i, a_j, a_k, a_l, a_m, a_n, a_ip, a_iq, &a_r, &a_z);
            out.push_str(&format!("CASE {:2}\n", 3));
            out.push_str(&format!("     RET({:4})={:08X}\n", 1, res_val.to_bits()));
        }
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/ai.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
