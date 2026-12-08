//! Port of `vendor/nastran95/mis/dipole.f` (`SUBROUTINE DIPOLE`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

/// `DATA FPI / 12.566371 /`.
pub const FPI: f32 = 12.566371_f32;

#[allow(unused_mut, unused_variables, unused_assignments, clippy::all)]
/// Port of Fortran `SUBROUTINE DIPOLE`.
pub fn dipole(buf: &[f32; 50], ibuf: &[i32; 50], xx: f32, yy: f32, zz: f32, hc1: &mut f32, hc2: &mut f32, hc3: &mut f32) {
    let mut cx: f32 = 0.0f32;
    let mut cy: f32 = 0.0f32;
    let mut cz: f32 = 0.0f32;
    let mut icid: i32 = 0i32;
    let mut max: f32 = 0.0f32;
    let mut min: f32 = 0.0f32;
    let mut mx: f32 = 0.0f32;
    let mut mxa: f32 = 0.0f32;
    let mut my: f32 = 0.0f32;
    let mut myb: f32 = 0.0f32;
    let mut mz: f32 = 0.0f32;
    let mut mzc: f32 = 0.0f32;
    let mut r3: f32 = 0.0f32;
    let mut r5: f32 = 0.0f32;
    let mut rmr1: f32 = 0.0f32;
    let mut xnum: f32 = 0.0f32;
    let mut __label: i32 = 0;
    'dispatch: loop {
        match __label {
            0 => {
                *hc1 = 0.0_f32;
                *hc2 = 0.0_f32;
                *hc3 = 0.0_f32;
                // ICID IS 0 FOR NOW AND WILL NOT BE USED. COORDS. AND MOMENT
                // ARE ASSUMED TO BE IN BASIC COORDS
                icid = ibuf[etch_f77_rt::f_idx(1)];
                // COORDS OF POINT DIPOLE
                cx = buf[etch_f77_rt::f_idx(2)];
                cy = buf[etch_f77_rt::f_idx(3)];
                cz = buf[etch_f77_rt::f_idx(4)];
                mx = buf[etch_f77_rt::f_idx(5)];
                my = buf[etch_f77_rt::f_idx(6)];
                mz = buf[etch_f77_rt::f_idx(7)];
                min = buf[etch_f77_rt::f_idx(8)];
                max = buf[etch_f77_rt::f_idx(9)];
                // H WILL BE COMPUTED ONLY IF DISTANCE FROM (CX,CY,CZ) TO (XX,YY,ZZ) IS
                // BETWEEN MIN AND MAX- IF MAX IS 0, COMPUTE FOR ALL POINTS GREATER THAN
                // MIN
                rmr1 = f32::sqrt(((xx-cx)).powi(2)+((yy-cy)).powi(2)+((zz-cz)).powi(2));
                if min <= 1.0e-6_f32 {
                    __label = 5;
                    continue 'dispatch;
                }
                if rmr1 < min {
                    __label = 20;
                    continue 'dispatch;
                }
                __label = 5;
            }
            5 => {
                if max <= 1.0e-6_f32 {
                    __label = 10;
                    continue 'dispatch;
                }
                if rmr1 > max {
                    __label = 20;
                    continue 'dispatch;
                }
                __label = 10;
            }
            10 => {
                mxa = 3.0_f32*mx*(xx-cx);
                myb = 3.0_f32*my*(yy-cy);
                mzc = 3.0_f32*mz*(zz-cz);
                r3 = (rmr1).powi(3);
                r5 = r3*(rmr1).powi(2);
                xnum = (mxa+myb+mzc)/r5;
                *hc1 = -mx/r3+xnum*(xx-cx);
                *hc1 = *hc1/FPI;
                *hc2 = -my/r3+xnum*(yy-cy);
                *hc2 = *hc2/FPI;
                *hc3 = -mz/r3+xnum*(zz-cz);
                *hc3 = *hc3/FPI;
                __label = 20;
            }
            20 => {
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
    fn dipole_matches_gfortran_oracle_bit_exact() {
        let mut out = String::new();
        // ---- CASE 1 ----
        {
            let mut a_buf: [f32; 50] = [0.0f32; 50];
            a_buf[0] = -1.000000_f32;
            a_buf[1] = 3.500000_f32;
            a_buf[2] = -1.000000_f32;
            a_buf[3] = 0.750000_f32;
            a_buf[4] = -3.000000_f32;
            a_buf[5] = 1.750000_f32;
            a_buf[6] = 1.500000_f32;
            a_buf[7] = -1.500000_f32;
            a_buf[8] = 0.500000_f32;
            a_buf[9] = -1.250000_f32;
            a_buf[10] = 2.750000_f32;
            a_buf[11] = 0.750000_f32;
            a_buf[12] = 0.500000_f32;
            a_buf[13] = 2.250000_f32;
            a_buf[14] = 2.500000_f32;
            a_buf[15] = -1.250000_f32;
            a_buf[16] = 2.750000_f32;
            a_buf[17] = 1.500000_f32;
            a_buf[18] = -1.250000_f32;
            a_buf[19] = -3.000000_f32;
            a_buf[20] = 1.250000_f32;
            a_buf[21] = 3.000000_f32;
            a_buf[22] = 3.750000_f32;
            a_buf[23] = 2.250000_f32;
            a_buf[24] = 2.000000_f32;
            a_buf[25] = 0.500000_f32;
            a_buf[26] = 3.000000_f32;
            a_buf[27] = 1.250000_f32;
            a_buf[28] = -3.750000_f32;
            a_buf[29] = 3.750000_f32;
            a_buf[30] = 0.750000_f32;
            a_buf[31] = 1.750000_f32;
            let mut a_ibuf: [i32; 50] = [0i32; 50];
            a_ibuf[0] = 7i32;
            a_ibuf[1] = -1i32;
            a_ibuf[2] = -3i32;
            a_ibuf[3] = -10i32;
            a_ibuf[4] = 7i32;
            a_ibuf[5] = -6i32;
            a_ibuf[6] = 7i32;
            a_ibuf[7] = 10i32;
            a_ibuf[8] = -8i32;
            a_ibuf[9] = 14i32;
            a_ibuf[10] = -6i32;
            a_ibuf[11] = -7i32;
            a_ibuf[12] = 19i32;
            a_ibuf[13] = -1i32;
            a_ibuf[14] = -4i32;
            a_ibuf[15] = -4i32;
            a_ibuf[16] = 17i32;
            a_ibuf[17] = 15i32;
            a_ibuf[18] = 7i32;
            a_ibuf[19] = 20i32;
            a_ibuf[20] = -7i32;
            a_ibuf[21] = -2i32;
            a_ibuf[22] = 6i32;
            a_ibuf[23] = 5i32;
            a_ibuf[24] = 17i32;
            a_ibuf[25] = 12i32;
            a_ibuf[26] = 4i32;
            a_ibuf[27] = 16i32;
            a_ibuf[28] = -5i32;
            a_ibuf[29] = 0i32;
            a_ibuf[30] = 12i32;
            a_ibuf[31] = 11i32;
            let mut a_xx: f32 = -2.750000_f32;
            let mut a_yy: f32 = 3.500000_f32;
            let mut a_zz: f32 = -3.500000_f32;
            let mut a_hc1: f32 = -2.750000_f32;
            let mut a_hc2: f32 = -3.750000_f32;
            let mut a_hc3: f32 = 2.750000_f32;
            dipole(&a_buf, &a_ibuf, a_xx, a_yy, a_zz, &mut a_hc1, &mut a_hc2, &mut a_hc3);
            out.push_str(&format!("CASE {:2}\n", 1));
            out.push_str(&format!("     HC1({:4})={:08X}\n", 1, a_hc1.to_bits()));
            out.push_str(&format!("     HC2({:4})={:08X}\n", 1, a_hc2.to_bits()));
            out.push_str(&format!("     HC3({:4})={:08X}\n", 1, a_hc3.to_bits()));
        }
        // ---- CASE 2 ----
        {
            let mut a_buf: [f32; 50] = [0.0f32; 50];
            a_buf[0] = 0.000000_f32;
            a_buf[1] = 0.000000_f32;
            a_buf[2] = 0.000000_f32;
            a_buf[3] = -1.000000_f32;
            a_buf[4] = 2.000000_f32;
            a_buf[5] = -1.000000_f32;
            a_buf[6] = 0.000000_f32;
            a_buf[7] = 0.500000_f32;
            a_buf[8] = 0.750000_f32;
            a_buf[9] = 3.250000_f32;
            a_buf[10] = -3.750000_f32;
            a_buf[11] = -1.250000_f32;
            a_buf[12] = -0.500000_f32;
            a_buf[13] = -1.250000_f32;
            a_buf[14] = 2.500000_f32;
            a_buf[15] = -1.250000_f32;
            a_buf[16] = -2.250000_f32;
            a_buf[17] = 2.750000_f32;
            a_buf[18] = 2.500000_f32;
            a_buf[19] = -1.750000_f32;
            a_buf[20] = 2.000000_f32;
            a_buf[21] = -2.750000_f32;
            a_buf[22] = -3.250000_f32;
            a_buf[23] = -1.000000_f32;
            a_buf[24] = 1.250000_f32;
            a_buf[25] = -0.750000_f32;
            a_buf[26] = 2.500000_f32;
            a_buf[27] = 2.500000_f32;
            a_buf[28] = 1.500000_f32;
            a_buf[29] = 0.500000_f32;
            a_buf[30] = 1.250000_f32;
            a_buf[31] = -3.250000_f32;
            let mut a_ibuf: [i32; 50] = [0i32; 50];
            a_ibuf[0] = -5i32;
            a_ibuf[1] = -3i32;
            a_ibuf[2] = 20i32;
            a_ibuf[3] = 17i32;
            a_ibuf[4] = 4i32;
            a_ibuf[5] = 17i32;
            a_ibuf[6] = 4i32;
            a_ibuf[7] = 15i32;
            a_ibuf[8] = 1i32;
            a_ibuf[9] = 8i32;
            a_ibuf[10] = 14i32;
            a_ibuf[11] = 10i32;
            a_ibuf[12] = 7i32;
            a_ibuf[13] = 14i32;
            a_ibuf[14] = -5i32;
            a_ibuf[15] = -6i32;
            a_ibuf[16] = 11i32;
            a_ibuf[17] = 5i32;
            a_ibuf[18] = 1i32;
            a_ibuf[19] = -8i32;
            a_ibuf[20] = -2i32;
            a_ibuf[21] = 19i32;
            a_ibuf[22] = 7i32;
            a_ibuf[23] = -8i32;
            a_ibuf[24] = 4i32;
            a_ibuf[25] = 1i32;
            a_ibuf[26] = -6i32;
            a_ibuf[27] = -2i32;
            a_ibuf[28] = -10i32;
            a_ibuf[29] = 5i32;
            a_ibuf[30] = 0i32;
            a_ibuf[31] = 12i32;
            let mut a_xx: f32 = 0.000000_f32;
            let mut a_yy: f32 = 0.000000_f32;
            let mut a_zz: f32 = 0.000000_f32;
            let mut a_hc1: f32 = 0.000000_f32;
            let mut a_hc2: f32 = 0.000000_f32;
            let mut a_hc3: f32 = 0.000000_f32;
            dipole(&a_buf, &a_ibuf, a_xx, a_yy, a_zz, &mut a_hc1, &mut a_hc2, &mut a_hc3);
            out.push_str(&format!("CASE {:2}\n", 2));
            out.push_str(&format!("     HC1({:4})={:08X}\n", 1, a_hc1.to_bits()));
            out.push_str(&format!("     HC2({:4})={:08X}\n", 1, a_hc2.to_bits()));
            out.push_str(&format!("     HC3({:4})={:08X}\n", 1, a_hc3.to_bits()));
        }
        // ---- CASE 3 ----
        {
            let mut a_buf: [f32; 50] = [0.0f32; 50];
            a_buf[0] = -2.000000_f32;
            a_buf[1] = 1.250000_f32;
            a_buf[2] = 2.500000_f32;
            a_buf[3] = 0.750000_f32;
            a_buf[4] = 1.750000_f32;
            a_buf[5] = 3.250000_f32;
            a_buf[6] = -0.500000_f32;
            a_buf[7] = -0.250000_f32;
            a_buf[8] = 2.000000_f32;
            a_buf[9] = 1.250000_f32;
            a_buf[10] = 3.250000_f32;
            a_buf[11] = 2.250000_f32;
            a_buf[12] = 0.500000_f32;
            a_buf[13] = -2.750000_f32;
            a_buf[14] = -1.000000_f32;
            a_buf[15] = 1.000000_f32;
            a_buf[16] = 2.000000_f32;
            a_buf[17] = -2.250000_f32;
            a_buf[18] = 0.750000_f32;
            a_buf[19] = -3.250000_f32;
            a_buf[20] = -2.250000_f32;
            a_buf[21] = 3.250000_f32;
            a_buf[22] = 2.500000_f32;
            a_buf[23] = -1.250000_f32;
            a_buf[24] = -2.250000_f32;
            a_buf[25] = 3.000000_f32;
            a_buf[26] = -0.250000_f32;
            a_buf[27] = 2.500000_f32;
            a_buf[28] = -1.500000_f32;
            a_buf[29] = 3.500000_f32;
            a_buf[30] = -0.250000_f32;
            a_buf[31] = 1.750000_f32;
            let mut a_ibuf: [i32; 50] = [0i32; 50];
            a_ibuf[0] = 9i32;
            a_ibuf[1] = 12i32;
            a_ibuf[2] = 5i32;
            a_ibuf[3] = -7i32;
            a_ibuf[4] = -10i32;
            a_ibuf[5] = 0i32;
            a_ibuf[6] = 14i32;
            a_ibuf[7] = 18i32;
            a_ibuf[8] = 11i32;
            a_ibuf[9] = -4i32;
            a_ibuf[10] = 0i32;
            a_ibuf[11] = 11i32;
            a_ibuf[12] = -1i32;
            a_ibuf[13] = 1i32;
            a_ibuf[14] = 15i32;
            a_ibuf[15] = 3i32;
            a_ibuf[16] = 2i32;
            a_ibuf[17] = -4i32;
            a_ibuf[18] = 17i32;
            a_ibuf[19] = -9i32;
            a_ibuf[20] = 15i32;
            a_ibuf[21] = 15i32;
            a_ibuf[22] = -9i32;
            a_ibuf[23] = 4i32;
            a_ibuf[24] = -2i32;
            a_ibuf[25] = 2i32;
            a_ibuf[26] = 0i32;
            a_ibuf[27] = -3i32;
            a_ibuf[28] = 1i32;
            a_ibuf[29] = 10i32;
            a_ibuf[30] = 11i32;
            a_ibuf[31] = -4i32;
            let mut a_xx: f32 = 3.250000_f32;
            let mut a_yy: f32 = -1.250000_f32;
            let mut a_zz: f32 = 2.250000_f32;
            let mut a_hc1: f32 = -2.500000_f32;
            let mut a_hc2: f32 = -3.250000_f32;
            let mut a_hc3: f32 = -1.750000_f32;
            dipole(&a_buf, &a_ibuf, a_xx, a_yy, a_zz, &mut a_hc1, &mut a_hc2, &mut a_hc3);
            out.push_str(&format!("CASE {:2}\n", 3));
            out.push_str(&format!("     HC1({:4})={:08X}\n", 1, a_hc1.to_bits()));
            out.push_str(&format!("     HC2({:4})={:08X}\n", 1, a_hc2.to_bits()));
            out.push_str(&format!("     HC3({:4})={:08X}\n", 1, a_hc3.to_bits()));
        }
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/dipole.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
