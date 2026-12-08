//! Port of `vendor/nastran95/mis/insert.f` (`SUBROUTINE INSERT`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

#[allow(unused_mut, unused_variables, unused_assignments, clippy::all)]
/// Port of Fortran `SUBROUTINE INSERT`.
pub fn insert(ncol: i32, nrow: i32, ndof: i32, ngrid: i32, jcore: i32, z: &mut [f32], dz: &mut [f64], temp: &[f32; 9], dtemp: &[f64; 9], ipr: i32) {
    let mut i1: i32 = 0i32;
    let mut i2: i32 = 0i32;
    let mut is1: i32 = 0i32;
    let mut iz1: i32 = 0i32;
    let mut iz2: i32 = 0i32;
    let mut __label: i32 = 0;
    'dispatch: loop {
        match __label {
            0 => {
                is1 = ngrid*etch_f77_rt::pow_i32(ndof, 2);
                // COMPUTE STARTING POINTS INTO OPEN CORE FOR THIS PARTITION AND ITS TRAN
                iz1 = is1*(nrow-1)+ndof*(ncol-1)+jcore-1;
                iz2 = is1*(ncol-1)+ndof*(nrow-1)+jcore-1;
                // IZ1 GETS TEMP,  IZ2 GETS THE TRANSPOSE
                i1 = iz1;
                i2 = iz2;
                if ipr == 2 {
                    __label = 20;
                    continue 'dispatch;
                }
                if ndof == 1 {
                    __label = 10;
                    continue 'dispatch;
                }
                // 3 X 3 PARTITION
                // I1 GETS TEMP. I2 GETS THE TRANSPOSE
                // IF I1=I2, THEN HALF OF THE ENTRIES WILL BE DUPLICATED
                // THAT-S OK SINCE THERE ARE NO ADDITIONS
                z[etch_f77_rt::f_idx(i1+1)] = temp[etch_f77_rt::f_idx(1)];
                z[etch_f77_rt::f_idx(i2+1)] = temp[etch_f77_rt::f_idx(1)];
                z[etch_f77_rt::f_idx(i1+2)] = temp[etch_f77_rt::f_idx(2)];
                z[etch_f77_rt::f_idx(i2+25)] = temp[etch_f77_rt::f_idx(2)];
                z[etch_f77_rt::f_idx(i1+3)] = temp[etch_f77_rt::f_idx(3)];
                z[etch_f77_rt::f_idx(i2+49)] = temp[etch_f77_rt::f_idx(3)];
                z[etch_f77_rt::f_idx(i1+25)] = temp[etch_f77_rt::f_idx(4)];
                z[etch_f77_rt::f_idx(i2+2)] = temp[etch_f77_rt::f_idx(4)];
                z[etch_f77_rt::f_idx(i1+26)] = temp[etch_f77_rt::f_idx(5)];
                z[etch_f77_rt::f_idx(i2+26)] = temp[etch_f77_rt::f_idx(5)];
                z[etch_f77_rt::f_idx(i1+27)] = temp[etch_f77_rt::f_idx(6)];
                z[etch_f77_rt::f_idx(i2+50)] = temp[etch_f77_rt::f_idx(6)];
                z[etch_f77_rt::f_idx(i1+49)] = temp[etch_f77_rt::f_idx(7)];
                z[etch_f77_rt::f_idx(i2+3)] = temp[etch_f77_rt::f_idx(7)];
                z[etch_f77_rt::f_idx(i1+50)] = temp[etch_f77_rt::f_idx(8)];
                z[etch_f77_rt::f_idx(i2+27)] = temp[etch_f77_rt::f_idx(8)];
                z[etch_f77_rt::f_idx(i1+51)] = temp[etch_f77_rt::f_idx(9)];
                z[etch_f77_rt::f_idx(i2+51)] = temp[etch_f77_rt::f_idx(9)];
                __label = 100;
                continue 'dispatch;
            }
            10 => {
                // 1 X 1 PARTITION
                z[etch_f77_rt::f_idx(i1+1)] = temp[etch_f77_rt::f_idx(1)];
                z[etch_f77_rt::f_idx(i2+1)] = temp[etch_f77_rt::f_idx(1)];
                __label = 100;
                continue 'dispatch;
            }
            20 => {
                // DO THE SAME IN DOUBLE PRECISION
                if ndof == 1 {
                    __label = 30;
                    continue 'dispatch;
                }
                dz[etch_f77_rt::f_idx(i1+ 1)] = dtemp[etch_f77_rt::f_idx(1)];
                dz[etch_f77_rt::f_idx(i2+ 1)] = dtemp[etch_f77_rt::f_idx(1)];
                dz[etch_f77_rt::f_idx(i1+ 2)] = dtemp[etch_f77_rt::f_idx(2)];
                dz[etch_f77_rt::f_idx(i2+25)] = dtemp[etch_f77_rt::f_idx(2)];
                dz[etch_f77_rt::f_idx(i1+ 3)] = dtemp[etch_f77_rt::f_idx(3)];
                dz[etch_f77_rt::f_idx(i2+49)] = dtemp[etch_f77_rt::f_idx(3)];
                dz[etch_f77_rt::f_idx(i1+25)] = dtemp[etch_f77_rt::f_idx(4)];
                dz[etch_f77_rt::f_idx(i2+ 2)] = dtemp[etch_f77_rt::f_idx(4)];
                dz[etch_f77_rt::f_idx(i1+26)] = dtemp[etch_f77_rt::f_idx(5)];
                dz[etch_f77_rt::f_idx(i2+26)] = dtemp[etch_f77_rt::f_idx(5)];
                dz[etch_f77_rt::f_idx(i1+27)] = dtemp[etch_f77_rt::f_idx(6)];
                dz[etch_f77_rt::f_idx(i2+50)] = dtemp[etch_f77_rt::f_idx(6)];
                dz[etch_f77_rt::f_idx(i1+49)] = dtemp[etch_f77_rt::f_idx(7)];
                dz[etch_f77_rt::f_idx(i2+ 3)] = dtemp[etch_f77_rt::f_idx(7)];
                dz[etch_f77_rt::f_idx(i1+50)] = dtemp[etch_f77_rt::f_idx(8)];
                dz[etch_f77_rt::f_idx(i2+27)] = dtemp[etch_f77_rt::f_idx(8)];
                dz[etch_f77_rt::f_idx(i1+51)] = dtemp[etch_f77_rt::f_idx(9)];
                dz[etch_f77_rt::f_idx(i2+51)] = dtemp[etch_f77_rt::f_idx(9)];
                __label = 100;
                continue 'dispatch;
            }
            30 => {
                dz[etch_f77_rt::f_idx(i1+1)] = dtemp[etch_f77_rt::f_idx(1)];
                dz[etch_f77_rt::f_idx(i2+1)] = dtemp[etch_f77_rt::f_idx(1)];
                __label = 100;
            }
            100 => {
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
    fn insert_matches_gfortran_oracle_bit_exact() {
        let mut out = String::new();
        // ---- CASE 1 ----
        {
            let mut a_ncol: i32 = 1i32;
            let mut a_nrow: i32 = 1i32;
            let mut a_ndof: i32 = 1i32;
            let mut a_ngrid: i32 = 1i32;
            let mut a_jcore: i32 = 1i32;
            let mut a_z: Vec<f32> = vec![0.0f32; 2048];
            a_z[0] = -2.250000_f32;
            a_z[1] = 0.750000_f32;
            a_z[2] = -2.250000_f32;
            a_z[3] = -2.000000_f32;
            a_z[4] = -3.500000_f32;
            a_z[5] = 1.250000_f32;
            a_z[6] = -0.250000_f32;
            a_z[7] = 3.250000_f32;
            a_z[8] = 0.750000_f32;
            a_z[9] = -0.500000_f32;
            a_z[10] = 3.000000_f32;
            a_z[11] = 2.500000_f32;
            a_z[12] = 3.500000_f32;
            a_z[13] = 0.500000_f32;
            a_z[14] = 0.500000_f32;
            a_z[15] = 0.750000_f32;
            a_z[16] = -3.750000_f32;
            a_z[17] = 2.750000_f32;
            a_z[18] = -0.250000_f32;
            a_z[19] = -1.250000_f32;
            a_z[20] = -1.250000_f32;
            a_z[21] = 1.250000_f32;
            a_z[22] = 3.500000_f32;
            a_z[23] = 2.750000_f32;
            a_z[24] = 2.500000_f32;
            a_z[25] = -1.250000_f32;
            a_z[26] = -0.500000_f32;
            a_z[27] = -2.750000_f32;
            a_z[28] = 0.500000_f32;
            a_z[29] = 1.500000_f32;
            a_z[30] = 3.500000_f32;
            a_z[31] = -0.500000_f32;
            let mut a_dz: Vec<f64> = vec![0.0f64; 2048];
            a_dz[0] = -2.500000_f64;
            a_dz[1] = -3.000000_f64;
            a_dz[2] = 3.500000_f64;
            a_dz[3] = 1.500000_f64;
            a_dz[4] = 3.250000_f64;
            a_dz[5] = 2.000000_f64;
            a_dz[6] = -2.250000_f64;
            a_dz[7] = 3.000000_f64;
            a_dz[8] = 0.750000_f64;
            a_dz[9] = -2.250000_f64;
            a_dz[10] = 0.250000_f64;
            a_dz[11] = -1.750000_f64;
            a_dz[12] = -1.750000_f64;
            a_dz[13] = 3.750000_f64;
            a_dz[14] = -0.500000_f64;
            a_dz[15] = 1.000000_f64;
            a_dz[16] = 1.750000_f64;
            a_dz[17] = -0.750000_f64;
            a_dz[18] = 3.000000_f64;
            a_dz[19] = -2.750000_f64;
            a_dz[20] = -3.250000_f64;
            a_dz[21] = 3.750000_f64;
            a_dz[22] = -2.250000_f64;
            a_dz[23] = -3.500000_f64;
            a_dz[24] = -2.750000_f64;
            a_dz[25] = -3.500000_f64;
            a_dz[26] = -1.500000_f64;
            a_dz[27] = -0.500000_f64;
            a_dz[28] = -2.750000_f64;
            a_dz[29] = 0.250000_f64;
            a_dz[30] = 3.500000_f64;
            a_dz[31] = 1.500000_f64;
            let mut a_temp: [f32; 9] = [0.0f32; 9];
            a_temp[0] = 2.250000_f32;
            a_temp[1] = -0.750000_f32;
            a_temp[2] = 3.750000_f32;
            a_temp[3] = 0.250000_f32;
            a_temp[4] = -3.750000_f32;
            a_temp[5] = 0.250000_f32;
            a_temp[6] = -3.750000_f32;
            a_temp[7] = 1.500000_f32;
            a_temp[8] = 1.000000_f32;
            let mut a_dtemp: [f64; 9] = [0.0f64; 9];
            a_dtemp[0] = 1.000000_f64;
            a_dtemp[1] = -2.250000_f64;
            a_dtemp[2] = 2.750000_f64;
            a_dtemp[3] = -1.250000_f64;
            a_dtemp[4] = -3.000000_f64;
            a_dtemp[5] = 1.500000_f64;
            a_dtemp[6] = 1.250000_f64;
            a_dtemp[7] = -2.500000_f64;
            a_dtemp[8] = 2.250000_f64;
            let mut a_ipr: i32 = 1i32;
            insert(a_ncol, a_nrow, a_ndof, a_ngrid, a_jcore, &mut a_z, &mut a_dz, &a_temp, &a_dtemp, a_ipr);
            out.push_str(&format!("CASE {:2}\n", 1));
            for (idx0, &val) in a_z.iter().enumerate() {
                if val == 0.0_f32 { continue; }
                out.push_str(&format!("       Z({:4})={:08X}\n", idx0 + 1, val.to_bits()));
            }
            for (idx0, &val) in a_dz.iter().enumerate() {
                if val == 0.0_f64 { continue; }
                out.push_str(&format!("      DZ({:4})={:016X}\n", idx0 + 1, val.to_bits()));
            }
        }
        // ---- CASE 2 ----
        {
            let mut a_ncol: i32 = 2i32;
            let mut a_nrow: i32 = 2i32;
            let mut a_ndof: i32 = 3i32;
            let mut a_ngrid: i32 = 4i32;
            let mut a_jcore: i32 = 10i32;
            let mut a_z: Vec<f32> = vec![0.0f32; 2048];
            a_z[0] = 0.000000_f32;
            a_z[1] = 0.000000_f32;
            a_z[2] = 0.000000_f32;
            a_z[3] = 2.500000_f32;
            a_z[4] = 1.000000_f32;
            a_z[5] = 0.500000_f32;
            a_z[6] = 2.000000_f32;
            a_z[7] = 1.500000_f32;
            a_z[8] = 3.750000_f32;
            a_z[9] = 2.500000_f32;
            a_z[10] = 0.750000_f32;
            a_z[11] = -3.750000_f32;
            a_z[12] = -2.000000_f32;
            a_z[13] = 2.250000_f32;
            a_z[14] = -0.250000_f32;
            a_z[15] = 1.000000_f32;
            a_z[16] = -1.000000_f32;
            a_z[17] = 2.500000_f32;
            a_z[18] = -3.500000_f32;
            a_z[19] = -0.500000_f32;
            a_z[20] = -0.750000_f32;
            a_z[21] = 1.250000_f32;
            a_z[22] = -1.500000_f32;
            a_z[23] = 3.500000_f32;
            a_z[24] = 0.500000_f32;
            a_z[25] = 0.500000_f32;
            a_z[26] = 3.750000_f32;
            a_z[27] = -0.500000_f32;
            a_z[28] = -2.250000_f32;
            a_z[29] = -1.750000_f32;
            a_z[30] = -3.000000_f32;
            a_z[31] = 0.750000_f32;
            let mut a_dz: Vec<f64> = vec![0.0f64; 2048];
            a_dz[0] = 0.000000_f64;
            a_dz[1] = 0.000000_f64;
            a_dz[2] = 0.000000_f64;
            a_dz[3] = 2.750000_f64;
            a_dz[4] = 2.500000_f64;
            a_dz[5] = 2.500000_f64;
            a_dz[6] = 2.500000_f64;
            a_dz[7] = 3.250000_f64;
            a_dz[8] = 0.750000_f64;
            a_dz[9] = 0.750000_f64;
            a_dz[10] = 0.000000_f64;
            a_dz[11] = 2.750000_f64;
            a_dz[12] = -0.250000_f64;
            a_dz[13] = 0.750000_f64;
            a_dz[14] = -2.250000_f64;
            a_dz[15] = 3.250000_f64;
            a_dz[16] = -3.500000_f64;
            a_dz[17] = -2.500000_f64;
            a_dz[18] = -3.500000_f64;
            a_dz[19] = 3.250000_f64;
            a_dz[20] = -0.500000_f64;
            a_dz[21] = 0.250000_f64;
            a_dz[22] = -3.250000_f64;
            a_dz[23] = -2.500000_f64;
            a_dz[24] = 3.250000_f64;
            a_dz[25] = -2.000000_f64;
            a_dz[26] = -2.500000_f64;
            a_dz[27] = -0.750000_f64;
            a_dz[28] = -1.750000_f64;
            a_dz[29] = 0.000000_f64;
            a_dz[30] = -2.000000_f64;
            a_dz[31] = -0.250000_f64;
            let mut a_temp: [f32; 9] = [0.0f32; 9];
            a_temp[0] = 0.000000_f32;
            a_temp[1] = 0.000000_f32;
            a_temp[2] = 0.000000_f32;
            a_temp[3] = -3.500000_f32;
            a_temp[4] = -2.000000_f32;
            a_temp[5] = -1.750000_f32;
            a_temp[6] = 3.750000_f32;
            a_temp[7] = 1.750000_f32;
            a_temp[8] = 3.000000_f32;
            let mut a_dtemp: [f64; 9] = [0.0f64; 9];
            a_dtemp[0] = 0.000000_f64;
            a_dtemp[1] = 0.000000_f64;
            a_dtemp[2] = 0.000000_f64;
            a_dtemp[3] = -1.500000_f64;
            a_dtemp[4] = 2.500000_f64;
            a_dtemp[5] = 2.250000_f64;
            a_dtemp[6] = 1.500000_f64;
            a_dtemp[7] = 1.250000_f64;
            a_dtemp[8] = 3.250000_f64;
            let mut a_ipr: i32 = 2i32;
            insert(a_ncol, a_nrow, a_ndof, a_ngrid, a_jcore, &mut a_z, &mut a_dz, &a_temp, &a_dtemp, a_ipr);
            out.push_str(&format!("CASE {:2}\n", 2));
            for (idx0, &val) in a_z.iter().enumerate() {
                if val == 0.0_f32 { continue; }
                out.push_str(&format!("       Z({:4})={:08X}\n", idx0 + 1, val.to_bits()));
            }
            for (idx0, &val) in a_dz.iter().enumerate() {
                if val == 0.0_f64 { continue; }
                out.push_str(&format!("      DZ({:4})={:016X}\n", idx0 + 1, val.to_bits()));
            }
        }
        // ---- CASE 3 ----
        {
            let mut a_ncol: i32 = 2i32;
            let mut a_nrow: i32 = 2i32;
            let mut a_ndof: i32 = 3i32;
            let mut a_ngrid: i32 = 6i32;
            let mut a_jcore: i32 = 5i32;
            let mut a_z: Vec<f32> = vec![0.0f32; 2048];
            a_z[0] = 0.750000_f32;
            a_z[1] = 3.000000_f32;
            a_z[2] = -2.250000_f32;
            a_z[3] = 1.500000_f32;
            a_z[4] = -3.750000_f32;
            a_z[5] = 1.000000_f32;
            a_z[6] = 0.250000_f32;
            a_z[7] = 0.750000_f32;
            a_z[8] = 0.750000_f32;
            a_z[9] = 2.250000_f32;
            a_z[10] = -2.750000_f32;
            a_z[11] = -2.000000_f32;
            a_z[12] = 1.000000_f32;
            a_z[13] = 1.250000_f32;
            a_z[14] = 2.250000_f32;
            a_z[15] = 2.000000_f32;
            a_z[16] = -0.750000_f32;
            a_z[17] = 1.000000_f32;
            a_z[18] = 3.750000_f32;
            a_z[19] = 2.500000_f32;
            a_z[20] = -3.500000_f32;
            a_z[21] = -3.750000_f32;
            a_z[22] = -3.500000_f32;
            a_z[23] = 3.250000_f32;
            a_z[24] = -2.500000_f32;
            a_z[25] = 1.750000_f32;
            a_z[26] = 2.000000_f32;
            a_z[27] = 3.250000_f32;
            a_z[28] = 0.750000_f32;
            a_z[29] = -3.250000_f32;
            a_z[30] = 3.500000_f32;
            a_z[31] = 2.750000_f32;
            let mut a_dz: Vec<f64> = vec![0.0f64; 2048];
            a_dz[0] = 2.250000_f64;
            a_dz[1] = -1.750000_f64;
            a_dz[2] = -3.000000_f64;
            a_dz[3] = -0.500000_f64;
            a_dz[4] = -0.500000_f64;
            a_dz[5] = -3.750000_f64;
            a_dz[6] = -1.500000_f64;
            a_dz[7] = 2.250000_f64;
            a_dz[8] = 2.250000_f64;
            a_dz[9] = -3.000000_f64;
            a_dz[10] = 2.500000_f64;
            a_dz[11] = 2.500000_f64;
            a_dz[12] = -2.000000_f64;
            a_dz[13] = 1.250000_f64;
            a_dz[14] = 0.250000_f64;
            a_dz[15] = -1.500000_f64;
            a_dz[16] = 3.750000_f64;
            a_dz[17] = -3.750000_f64;
            a_dz[18] = 2.250000_f64;
            a_dz[19] = -3.250000_f64;
            a_dz[20] = -2.250000_f64;
            a_dz[21] = -0.250000_f64;
            a_dz[22] = -1.250000_f64;
            a_dz[23] = -0.250000_f64;
            a_dz[24] = -2.000000_f64;
            a_dz[25] = -2.500000_f64;
            a_dz[26] = 0.750000_f64;
            a_dz[27] = -1.500000_f64;
            a_dz[28] = -3.250000_f64;
            a_dz[29] = 0.250000_f64;
            a_dz[30] = -2.750000_f64;
            a_dz[31] = -0.500000_f64;
            let mut a_temp: [f32; 9] = [0.0f32; 9];
            a_temp[0] = -1.500000_f32;
            a_temp[1] = 1.000000_f32;
            a_temp[2] = 3.750000_f32;
            a_temp[3] = 2.500000_f32;
            a_temp[4] = 0.750000_f32;
            a_temp[5] = 3.250000_f32;
            a_temp[6] = 1.500000_f32;
            a_temp[7] = 1.250000_f32;
            a_temp[8] = 0.750000_f32;
            let mut a_dtemp: [f64; 9] = [0.0f64; 9];
            a_dtemp[0] = -1.750000_f64;
            a_dtemp[1] = 2.750000_f64;
            a_dtemp[2] = -3.000000_f64;
            a_dtemp[3] = -0.250000_f64;
            a_dtemp[4] = -1.500000_f64;
            a_dtemp[5] = 3.000000_f64;
            a_dtemp[6] = 0.750000_f64;
            a_dtemp[7] = -3.250000_f64;
            a_dtemp[8] = -3.500000_f64;
            let mut a_ipr: i32 = 1i32;
            insert(a_ncol, a_nrow, a_ndof, a_ngrid, a_jcore, &mut a_z, &mut a_dz, &a_temp, &a_dtemp, a_ipr);
            out.push_str(&format!("CASE {:2}\n", 3));
            for (idx0, &val) in a_z.iter().enumerate() {
                if val == 0.0_f32 { continue; }
                out.push_str(&format!("       Z({:4})={:08X}\n", idx0 + 1, val.to_bits()));
            }
            for (idx0, &val) in a_dz.iter().enumerate() {
                if val == 0.0_f64 { continue; }
                out.push_str(&format!("      DZ({:4})={:016X}\n", idx0 + 1, val.to_bits()));
            }
        }
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/insert.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
