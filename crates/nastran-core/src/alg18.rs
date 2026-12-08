//! Port of `vendor/nastran95/mis/alg18.f` (`SUBROUTINE ALG18`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

#[allow(unused_mut, unused_variables, unused_assignments, clippy::all)]
/// Port of Fortran `SUBROUTINE ALG18`.
pub fn alg18(beta1: f32, beta2: f32, i1: i32, i2: i32, fact: f32, x0: f32, y0: f32, s0: f32, xr: f32, y1: &mut f32, x1: &mut f32, y2: &mut f32, rdius: &mut f32, s: &mut [f32], c1: f32) {
    let mut am: f32 = 0.0f32;
    let mut delx: f32 = 0.0f32;
    let mut i3: i32 = 0i32;
    let mut j: i32 = 0i32;
    let mut phi1: f32 = 0.0f32;
    let mut phi2: f32 = 0.0f32;
    let mut xx: f32 = 0.0f32;
    let mut __label: i32 = 0;
    'dispatch: loop {
        match __label {
            0 => {
                delx = xr/((i2-i1) as f32);
                xx = x0;
                i3 = i1+1;
                if beta1 == beta2 {
                    __label = 20;
                    continue 'dispatch;
                }
                *y1 = -f32::cos(beta1/c1)/(f32::sin(beta1/c1)-f32::sin(beta2/c1));
                *x1 = f32::sin(beta1/c1)/(f32::sin(beta1/c1)-f32::sin(beta2/c1));
                *y2 = f32::tan((beta1+beta2)/(2.0_f32*c1));
                *rdius = f32::abs(1.0_f32/(f32::sin(beta1/c1)-f32::sin(beta2/c1)));
                *y2 = *y2*fact+y0;
                *y1 = *y1*fact+y0;
                *x1 = *x1*fact+x0;
                *rdius = *rdius*fact;
                j = i3;
                let __do_end_18 = i2;
                let __do_step_18 = 1;
                while (__do_step_18 > 0 && j <= __do_end_18) || (__do_step_18 < 0 && j >= __do_end_18) {
                    xx = xx+delx;
                    phi1 = f32::atan(-1.0_f32/f32::sqrt((*rdius).powi(2)-((xx-*x1)).powi(2))*(xx-*x1));
                    if (beta1-beta2) < 0.0 {
                        phi1 = -phi1;
                    }
                    phi2 = f32::abs(beta1/c1-phi1);
                    s[etch_f77_rt::f_idx(j)] = *rdius*phi2+s0;
                    j += __do_step_18;
                }
                return;
            }
            20 => {
                am = f32::tan(beta1/c1);
                j = i3;
                let __do_end_26 = i2;
                let __do_step_26 = 1;
                while (__do_step_26 > 0 && j <= __do_end_26) || (__do_step_26 < 0 && j >= __do_end_26) {
                    xx = xx+delx;
                    s[etch_f77_rt::f_idx(j)] = (xx-x0)*f32::sqrt(am*am+1.0_f32)+s0;
                    j += __do_step_26;
                }
                *y2 = am*(xx-x0)+y0;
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
    fn alg18_matches_gfortran_oracle_bit_exact() {
        let mut out = String::new();
        // ---- CASE 1 ----
        {
            let mut a_beta1: f32 = 1.500000_f32;
            let mut a_beta2: f32 = -3.750000_f32;
            let mut a_i1: i32 = 1i32;
            let mut a_i2: i32 = 4i32;
            let mut a_fact: f32 = 2.500000_f32;
            let mut a_x0: f32 = -3.500000_f32;
            let mut a_y0: f32 = 2.500000_f32;
            let mut a_s0: f32 = -2.250000_f32;
            let mut a_xr: f32 = 1.750000_f32;
            let mut a_y1: f32 = -2.500000_f32;
            let mut a_x1: f32 = -1.250000_f32;
            let mut a_y2: f32 = 0.500000_f32;
            let mut a_rdius: f32 = 2.000000_f32;
            let mut a_s: [f32; 80] = [0.0f32; 80];
            a_s[0] = -2.000000_f32;
            a_s[1] = 2.750000_f32;
            a_s[2] = 2.250000_f32;
            a_s[3] = -3.500000_f32;
            a_s[4] = -3.500000_f32;
            a_s[5] = 2.750000_f32;
            a_s[6] = 0.750000_f32;
            a_s[7] = -2.250000_f32;
            a_s[8] = -1.750000_f32;
            a_s[9] = 3.250000_f32;
            a_s[10] = 2.250000_f32;
            a_s[11] = -3.750000_f32;
            a_s[12] = -3.500000_f32;
            a_s[13] = -1.000000_f32;
            a_s[14] = -0.500000_f32;
            a_s[15] = 1.000000_f32;
            a_s[16] = -2.000000_f32;
            a_s[17] = 1.250000_f32;
            a_s[18] = -1.500000_f32;
            a_s[19] = 3.250000_f32;
            a_s[20] = -2.000000_f32;
            a_s[21] = 2.250000_f32;
            a_s[22] = 3.500000_f32;
            a_s[23] = 0.250000_f32;
            a_s[24] = -1.250000_f32;
            a_s[25] = 0.250000_f32;
            a_s[26] = -0.500000_f32;
            a_s[27] = -3.250000_f32;
            a_s[28] = -3.500000_f32;
            a_s[29] = 1.500000_f32;
            a_s[30] = 1.000000_f32;
            a_s[31] = -1.500000_f32;
            let mut a_c1: f32 = -0.750000_f32;
            alg18(a_beta1, a_beta2, a_i1, a_i2, a_fact, a_x0, a_y0, a_s0, a_xr, &mut a_y1, &mut a_x1, &mut a_y2, &mut a_rdius, &mut a_s, a_c1);
            out.push_str(&format!("CASE {:2}\n", 1));
            out.push_str(&format!("      Y1({:4})={:08X}\n", 1, a_y1.to_bits()));
            out.push_str(&format!("      X1({:4})={:08X}\n", 1, a_x1.to_bits()));
            out.push_str(&format!("      Y2({:4})={:08X}\n", 1, a_y2.to_bits()));
            out.push_str(&format!("   RDIUS({:4})={:08X}\n", 1, a_rdius.to_bits()));
            for (idx0, &val) in a_s.iter().enumerate() {
                if val == 0.0_f32 { continue; }
                out.push_str(&format!("       S({:4})={:08X}\n", idx0 + 1, val.to_bits()));
            }
        }
        // ---- CASE 2 ----
        {
            let mut a_beta1: f32 = 2.250000_f32;
            let mut a_beta2: f32 = 0.750000_f32;
            let mut a_i1: i32 = 2i32;
            let mut a_i2: i32 = 5i32;
            let mut a_fact: f32 = 3.250000_f32;
            let mut a_x0: f32 = 2.250000_f32;
            let mut a_y0: f32 = -2.500000_f32;
            let mut a_s0: f32 = 2.750000_f32;
            let mut a_xr: f32 = 3.500000_f32;
            let mut a_y1: f32 = 3.750000_f32;
            let mut a_x1: f32 = 0.750000_f32;
            let mut a_y2: f32 = -2.500000_f32;
            let mut a_rdius: f32 = 2.750000_f32;
            let mut a_s: [f32; 80] = [0.0f32; 80];
            a_s[0] = 0.000000_f32;
            a_s[1] = 0.000000_f32;
            a_s[2] = 0.000000_f32;
            a_s[3] = -2.000000_f32;
            a_s[4] = -2.000000_f32;
            a_s[5] = -3.250000_f32;
            a_s[6] = 3.250000_f32;
            a_s[7] = -2.750000_f32;
            a_s[8] = -0.250000_f32;
            a_s[9] = -2.000000_f32;
            a_s[10] = -2.750000_f32;
            a_s[11] = -1.000000_f32;
            a_s[12] = -0.750000_f32;
            a_s[13] = 2.500000_f32;
            a_s[14] = -0.500000_f32;
            a_s[15] = 2.500000_f32;
            a_s[16] = -3.750000_f32;
            a_s[17] = -0.250000_f32;
            a_s[18] = 2.250000_f32;
            a_s[19] = -1.500000_f32;
            a_s[20] = 0.500000_f32;
            a_s[21] = 2.500000_f32;
            a_s[22] = 1.500000_f32;
            a_s[23] = -3.750000_f32;
            a_s[24] = 2.000000_f32;
            a_s[25] = -1.250000_f32;
            a_s[26] = -3.250000_f32;
            a_s[27] = -1.750000_f32;
            a_s[28] = -2.000000_f32;
            a_s[29] = -1.000000_f32;
            a_s[30] = 2.250000_f32;
            a_s[31] = 0.250000_f32;
            let mut a_c1: f32 = -1.250000_f32;
            alg18(a_beta1, a_beta2, a_i1, a_i2, a_fact, a_x0, a_y0, a_s0, a_xr, &mut a_y1, &mut a_x1, &mut a_y2, &mut a_rdius, &mut a_s, a_c1);
            out.push_str(&format!("CASE {:2}\n", 2));
            out.push_str(&format!("      Y1({:4})={:08X}\n", 1, a_y1.to_bits()));
            out.push_str(&format!("      X1({:4})={:08X}\n", 1, a_x1.to_bits()));
            out.push_str(&format!("      Y2({:4})={:08X}\n", 1, a_y2.to_bits()));
            out.push_str(&format!("   RDIUS({:4})={:08X}\n", 1, a_rdius.to_bits()));
            for (idx0, &val) in a_s.iter().enumerate() {
                if val == 0.0_f32 { continue; }
                out.push_str(&format!("       S({:4})={:08X}\n", idx0 + 1, val.to_bits()));
            }
        }
        // ---- CASE 3 ----
        {
            let mut a_beta1: f32 = 1.000000_f32;
            let mut a_beta2: f32 = -1.000000_f32;
            let mut a_i1: i32 = 1i32;
            let mut a_i2: i32 = 6i32;
            let mut a_fact: f32 = -0.750000_f32;
            let mut a_x0: f32 = 2.250000_f32;
            let mut a_y0: f32 = 1.250000_f32;
            let mut a_s0: f32 = 3.750000_f32;
            let mut a_xr: f32 = 3.500000_f32;
            let mut a_y1: f32 = 2.500000_f32;
            let mut a_x1: f32 = -0.250000_f32;
            let mut a_y2: f32 = -2.250000_f32;
            let mut a_rdius: f32 = -2.250000_f32;
            let mut a_s: [f32; 80] = [0.0f32; 80];
            a_s[0] = -2.500000_f32;
            a_s[1] = 0.750000_f32;
            a_s[2] = -2.000000_f32;
            a_s[3] = 0.750000_f32;
            a_s[4] = 0.500000_f32;
            a_s[5] = 2.500000_f32;
            a_s[6] = 3.000000_f32;
            a_s[7] = -1.250000_f32;
            a_s[8] = -1.750000_f32;
            a_s[9] = -3.500000_f32;
            a_s[10] = 1.250000_f32;
            a_s[11] = 2.000000_f32;
            a_s[12] = 3.500000_f32;
            a_s[13] = -1.750000_f32;
            a_s[14] = 1.500000_f32;
            a_s[15] = -0.250000_f32;
            a_s[16] = 1.250000_f32;
            a_s[17] = -2.000000_f32;
            a_s[18] = 1.750000_f32;
            a_s[19] = -3.000000_f32;
            a_s[20] = -3.500000_f32;
            a_s[21] = 1.750000_f32;
            a_s[22] = 2.250000_f32;
            a_s[23] = 2.000000_f32;
            a_s[24] = 3.750000_f32;
            a_s[25] = -3.000000_f32;
            a_s[26] = 1.750000_f32;
            a_s[27] = 2.000000_f32;
            a_s[28] = 3.000000_f32;
            a_s[29] = -3.000000_f32;
            a_s[30] = -3.000000_f32;
            a_s[31] = 1.250000_f32;
            let mut a_c1: f32 = -2.250000_f32;
            alg18(a_beta1, a_beta2, a_i1, a_i2, a_fact, a_x0, a_y0, a_s0, a_xr, &mut a_y1, &mut a_x1, &mut a_y2, &mut a_rdius, &mut a_s, a_c1);
            out.push_str(&format!("CASE {:2}\n", 3));
            out.push_str(&format!("      Y1({:4})={:08X}\n", 1, a_y1.to_bits()));
            out.push_str(&format!("      X1({:4})={:08X}\n", 1, a_x1.to_bits()));
            out.push_str(&format!("      Y2({:4})={:08X}\n", 1, a_y2.to_bits()));
            out.push_str(&format!("   RDIUS({:4})={:08X}\n", 1, a_rdius.to_bits()));
            for (idx0, &val) in a_s.iter().enumerate() {
                if val == 0.0_f32 { continue; }
                out.push_str(&format!("       S({:4})={:08X}\n", idx0 + 1, val.to_bits()));
            }
        }
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/alg18.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
