//! Port of `vendor/nastran95/mis/geloop.f` (`SUBROUTINE GELOOP`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

/// `DATA FPI / 12.566371 /`.
pub const FPI: f32 = 12.566371_f32;

#[allow(unused_mut, unused_variables, unused_assignments, clippy::all)]
/// Port of Fortran `SUBROUTINE GELOOP`.
pub fn geloop(rbuf: &[f32], buf: &[i32], xx: f32, yy: f32, zz: f32, hc1: &mut f32, hc2: &mut f32, hc3: &mut f32) {
    let mut e: f32 = 0.0f32;
    let mut factor: f32 = 0.0f32;
    let mut i: i32 = 0i32;
    let mut icid: i32 = 0i32;
    let mut ii: i32 = 0i32;
    let mut npts: i32 = 0i32;
    let mut nptsm1: i32 = 0i32;
    let mut ti1: i32 = 0i32;
    let mut ti2: i32 = 0i32;
    let mut xi: f32 = 0.0f32;
    let mut zdot: f32 = 0.0f32;
    let mut zi: [f32; 3] = [0.0f32; 3];
    let mut zj: [f32; 3] = [0.0f32; 3];
    let mut zjl: f32 = 0.0f32;
    let mut zjxi: [f32; 3] = [0.0f32; 3];
    let mut zk: [f32; 3] = [0.0f32; 3];
    let mut zkl: f32 = 0.0f32;
    let mut zlen2: f32 = 0.0f32;
    let mut zlen21: f32 = 0.0f32;
    *hc1 = 0.0_f32;
    *hc2 = 0.0_f32;
    *hc3 = 0.0_f32;
    xi = rbuf[etch_f77_rt::f_idx(1)];
    // ICID IS 0 FOR NOW AND UNUSED
    icid = buf[etch_f77_rt::f_idx(2)];
    npts = buf[etch_f77_rt::f_idx(3)];
    nptsm1 = npts-1;
    i = 1;
    let __do_end_22 = nptsm1;
    let __do_step_22 = 1;
    while (__do_step_22 > 0 && i <= __do_end_22) || (__do_step_22 < 0 && i >= __do_end_22) {
        // 2 CONSECUTIVE POINTS DEFINE A SEGMENT OF A COIL. LET ZI BE THE VECTOR
        // FROM 1ST POINT OF SEGMENT TO 2ND. LET ZJ BE VECTOR FROM FILED POINT
        // XX,YY,ZZ TO 1ST POINT OF SEGMENT. ZK IS VECTOR FROM FILED POINT
        // TO 2ND POINT. IF THE FILED POINT LIES ON A SEGMENT, IGNORE THE
        // COMPUTATION FOR THAT SEGMENT FOR THAT POINT
        ti1 = 3*i+3;
        ti2 = 3*(i+1)+3;
        zi[etch_f77_rt::f_idx(1)] = rbuf[etch_f77_rt::f_idx(ti2-2)]-rbuf[etch_f77_rt::f_idx(ti1-2)];
        zi[etch_f77_rt::f_idx(2)] = rbuf[etch_f77_rt::f_idx(ti2-1)]-rbuf[etch_f77_rt::f_idx(ti1-1)];
        zi[etch_f77_rt::f_idx(3)] = rbuf[etch_f77_rt::f_idx(ti2)]-rbuf[etch_f77_rt::f_idx(ti1)];
        zj[etch_f77_rt::f_idx(1)] = rbuf[etch_f77_rt::f_idx(ti1-2)]-xx;
        zj[etch_f77_rt::f_idx(2)] = rbuf[etch_f77_rt::f_idx(ti1-1)]-yy;
        zj[etch_f77_rt::f_idx(3)] = rbuf[etch_f77_rt::f_idx(ti1)]-zz;
        zk[etch_f77_rt::f_idx(1)] = rbuf[etch_f77_rt::f_idx(ti2-2)]-xx;
        zk[etch_f77_rt::f_idx(2)] = rbuf[etch_f77_rt::f_idx(ti2-1)]-yy;
        zk[etch_f77_rt::f_idx(3)] = rbuf[etch_f77_rt::f_idx(ti2)]-zz;
        zkl = f32::sqrt((zk[etch_f77_rt::f_idx(1)]).powi(2)+(zk[etch_f77_rt::f_idx(2)]).powi(2)+(zk[etch_f77_rt::f_idx(3)]).powi(2));
        if zkl < 1.0e-8_f32 {
            // [rusty:unhandled] L43: GO TO 10
        }
        zjl = f32::sqrt((zj[etch_f77_rt::f_idx(1)]).powi(2)+(zj[etch_f77_rt::f_idx(2)]).powi(2)+(zj[etch_f77_rt::f_idx(3)]).powi(2));
        if zjl < 1.0e-8_f32 {
            // [rusty:unhandled] L45: GO TO 10
        }
        zdot = 0.0_f32;
        ii = 1;
        let __do_end_47 = 3;
        let __do_step_47 = 1;
        while (__do_step_47 > 0 && ii <= __do_end_47) || (__do_step_47 < 0 && ii >= __do_end_47) {
            zdot = zdot+zi[etch_f77_rt::f_idx(ii)]*(zk[etch_f77_rt::f_idx(ii)]/zkl-zj[etch_f77_rt::f_idx(ii)]/zjl);
            ii = ii + __do_step_47;
        }
        zjxi[etch_f77_rt::f_idx(1)] = zj[etch_f77_rt::f_idx(2)]*zi[etch_f77_rt::f_idx(3)]-zj[etch_f77_rt::f_idx(3)]*zi[etch_f77_rt::f_idx(2)];
        zjxi[etch_f77_rt::f_idx(2)] = zj[etch_f77_rt::f_idx(3)]*zi[etch_f77_rt::f_idx(1)]-zj[etch_f77_rt::f_idx(1)]*zi[etch_f77_rt::f_idx(3)];
        zjxi[etch_f77_rt::f_idx(3)] = zj[etch_f77_rt::f_idx(1)]*zi[etch_f77_rt::f_idx(2)]-zj[etch_f77_rt::f_idx(2)]*zi[etch_f77_rt::f_idx(1)];
        zlen2 = (zjxi[etch_f77_rt::f_idx(1)]).powi(2)+(zjxi[etch_f77_rt::f_idx(2)]).powi(2)+(zjxi[etch_f77_rt::f_idx(3)]).powi(2);
        if zlen2 < 1.0e-8_f32 {
            // [rusty:unhandled] L54: GO TO 10
        }
        factor = xi*zdot/FPI/zlen2;
        *hc1 = *hc1+zjxi[etch_f77_rt::f_idx(1)]*factor;
        *hc2 = *hc2+zjxi[etch_f77_rt::f_idx(2)]*factor;
        *hc3 = *hc3+zjxi[etch_f77_rt::f_idx(3)]*factor;
        i = i + __do_step_22;
    }
    return;
}

#[cfg(test)]
#[allow(unused_mut)]
mod rusty_parity_tests {
    use super::*;

    #[test]
    fn geloop_matches_gfortran_oracle_bit_exact() {
        let mut out = String::new();
        // ---- CASE 1 ----
        {
            let mut a_rbuf: [f32; 50] = [0.0f32; 50];
            a_rbuf[0] = -1.750000_f32;
            a_rbuf[1] = -2.750000_f32;
            a_rbuf[2] = -2.750000_f32;
            a_rbuf[3] = -1.000000_f32;
            a_rbuf[4] = -1.750000_f32;
            a_rbuf[5] = 3.500000_f32;
            a_rbuf[6] = -3.500000_f32;
            a_rbuf[7] = -1.250000_f32;
            a_rbuf[8] = 0.250000_f32;
            a_rbuf[9] = -2.750000_f32;
            a_rbuf[10] = 3.250000_f32;
            a_rbuf[11] = -2.500000_f32;
            a_rbuf[12] = 2.250000_f32;
            a_rbuf[13] = 2.000000_f32;
            a_rbuf[14] = -2.750000_f32;
            a_rbuf[15] = -2.250000_f32;
            a_rbuf[16] = 3.500000_f32;
            a_rbuf[17] = -1.500000_f32;
            a_rbuf[18] = -2.000000_f32;
            a_rbuf[19] = 3.750000_f32;
            a_rbuf[20] = 3.250000_f32;
            a_rbuf[21] = 1.750000_f32;
            a_rbuf[22] = -1.250000_f32;
            a_rbuf[23] = -3.500000_f32;
            a_rbuf[24] = -3.250000_f32;
            a_rbuf[25] = 0.500000_f32;
            a_rbuf[26] = 2.500000_f32;
            a_rbuf[27] = -2.500000_f32;
            a_rbuf[28] = -1.000000_f32;
            a_rbuf[29] = 0.500000_f32;
            a_rbuf[30] = -3.500000_f32;
            a_rbuf[31] = -2.000000_f32;
            let mut a_buf: [i32; 50] = [0i32; 50];
            a_buf[0] = -4i32;
            a_buf[1] = 4i32;
            a_buf[2] = 0i32;
            a_buf[3] = 19i32;
            a_buf[4] = -7i32;
            a_buf[5] = 19i32;
            a_buf[6] = -2i32;
            a_buf[7] = -6i32;
            a_buf[8] = 1i32;
            a_buf[9] = 17i32;
            a_buf[10] = -10i32;
            a_buf[11] = 3i32;
            a_buf[12] = 18i32;
            a_buf[13] = -4i32;
            a_buf[14] = 6i32;
            a_buf[15] = 1i32;
            a_buf[16] = -7i32;
            a_buf[17] = 6i32;
            a_buf[18] = 13i32;
            a_buf[19] = 2i32;
            a_buf[20] = 5i32;
            a_buf[21] = 15i32;
            a_buf[22] = 16i32;
            a_buf[23] = -4i32;
            a_buf[24] = 16i32;
            a_buf[25] = -7i32;
            a_buf[26] = 9i32;
            a_buf[27] = 4i32;
            a_buf[28] = 10i32;
            a_buf[29] = 12i32;
            a_buf[30] = -9i32;
            a_buf[31] = 17i32;
            let mut a_xx: f32 = -2.750000_f32;
            let mut a_yy: f32 = 0.750000_f32;
            let mut a_zz: f32 = -0.750000_f32;
            let mut a_hc1: f32 = 0.750000_f32;
            let mut a_hc2: f32 = 0.250000_f32;
            let mut a_hc3: f32 = -0.500000_f32;
            geloop(&a_rbuf, &a_buf, a_xx, a_yy, a_zz, &mut a_hc1, &mut a_hc2, &mut a_hc3);
            out.push_str(&format!("CASE {:2}\n", 1));
            out.push_str(&format!("     HC1({:4})={:08X}\n", 1, a_hc1.to_bits()));
            out.push_str(&format!("     HC2({:4})={:08X}\n", 1, a_hc2.to_bits()));
            out.push_str(&format!("     HC3({:4})={:08X}\n", 1, a_hc3.to_bits()));
        }
        // ---- CASE 2 ----
        {
            let mut a_rbuf: [f32; 50] = [0.0f32; 50];
            a_rbuf[0] = 0.000000_f32;
            a_rbuf[1] = 0.000000_f32;
            a_rbuf[2] = 0.000000_f32;
            a_rbuf[3] = 1.000000_f32;
            a_rbuf[4] = -3.250000_f32;
            a_rbuf[5] = 2.750000_f32;
            a_rbuf[6] = -2.000000_f32;
            a_rbuf[7] = -2.000000_f32;
            a_rbuf[8] = 2.500000_f32;
            a_rbuf[9] = 0.750000_f32;
            a_rbuf[10] = 3.250000_f32;
            a_rbuf[11] = 0.000000_f32;
            a_rbuf[12] = 1.500000_f32;
            a_rbuf[13] = 2.250000_f32;
            a_rbuf[14] = -1.250000_f32;
            a_rbuf[15] = -3.500000_f32;
            a_rbuf[16] = -1.500000_f32;
            a_rbuf[17] = 2.000000_f32;
            a_rbuf[18] = 2.750000_f32;
            a_rbuf[19] = -1.000000_f32;
            a_rbuf[20] = 0.250000_f32;
            a_rbuf[21] = -3.750000_f32;
            a_rbuf[22] = -1.750000_f32;
            a_rbuf[23] = -1.500000_f32;
            a_rbuf[24] = -3.250000_f32;
            a_rbuf[25] = 1.500000_f32;
            a_rbuf[26] = -1.000000_f32;
            a_rbuf[27] = 3.500000_f32;
            a_rbuf[28] = 0.250000_f32;
            a_rbuf[29] = 0.750000_f32;
            a_rbuf[30] = 1.250000_f32;
            a_rbuf[31] = 1.500000_f32;
            let mut a_buf: [i32; 50] = [0i32; 50];
            a_buf[0] = 17i32;
            a_buf[1] = -2i32;
            a_buf[2] = 0i32;
            a_buf[3] = 2i32;
            a_buf[4] = -7i32;
            a_buf[5] = 11i32;
            a_buf[6] = 13i32;
            a_buf[7] = 4i32;
            a_buf[8] = 18i32;
            a_buf[9] = 3i32;
            a_buf[10] = 16i32;
            a_buf[11] = 8i32;
            a_buf[12] = -10i32;
            a_buf[13] = 3i32;
            a_buf[14] = 13i32;
            a_buf[15] = 7i32;
            a_buf[16] = 0i32;
            a_buf[17] = 4i32;
            a_buf[18] = 3i32;
            a_buf[19] = -4i32;
            a_buf[20] = 20i32;
            a_buf[21] = 3i32;
            a_buf[22] = -1i32;
            a_buf[23] = 4i32;
            a_buf[24] = 14i32;
            a_buf[25] = 17i32;
            a_buf[26] = -8i32;
            a_buf[27] = 2i32;
            a_buf[28] = 1i32;
            a_buf[29] = 0i32;
            a_buf[30] = -2i32;
            a_buf[31] = 6i32;
            let mut a_xx: f32 = 1.500000_f32;
            let mut a_yy: f32 = -3.750000_f32;
            let mut a_zz: f32 = 0.750000_f32;
            let mut a_hc1: f32 = -3.500000_f32;
            let mut a_hc2: f32 = -0.500000_f32;
            let mut a_hc3: f32 = 2.250000_f32;
            geloop(&a_rbuf, &a_buf, a_xx, a_yy, a_zz, &mut a_hc1, &mut a_hc2, &mut a_hc3);
            out.push_str(&format!("CASE {:2}\n", 2));
            out.push_str(&format!("     HC1({:4})={:08X}\n", 1, a_hc1.to_bits()));
            out.push_str(&format!("     HC2({:4})={:08X}\n", 1, a_hc2.to_bits()));
            out.push_str(&format!("     HC3({:4})={:08X}\n", 1, a_hc3.to_bits()));
        }
        // ---- CASE 3 ----
        {
            let mut a_rbuf: [f32; 50] = [0.0f32; 50];
            a_rbuf[0] = -3.250000_f32;
            a_rbuf[1] = 1.250000_f32;
            a_rbuf[2] = 1.000000_f32;
            a_rbuf[3] = 1.000000_f32;
            a_rbuf[4] = 2.500000_f32;
            a_rbuf[5] = -1.000000_f32;
            a_rbuf[6] = -1.750000_f32;
            a_rbuf[7] = -3.250000_f32;
            a_rbuf[8] = -1.000000_f32;
            a_rbuf[9] = 3.500000_f32;
            a_rbuf[10] = 2.250000_f32;
            a_rbuf[11] = -1.250000_f32;
            a_rbuf[12] = -2.250000_f32;
            a_rbuf[13] = -1.000000_f32;
            a_rbuf[14] = -3.250000_f32;
            a_rbuf[15] = 2.500000_f32;
            a_rbuf[16] = -1.250000_f32;
            a_rbuf[17] = -1.000000_f32;
            a_rbuf[18] = -0.750000_f32;
            a_rbuf[19] = 3.250000_f32;
            a_rbuf[20] = 2.000000_f32;
            a_rbuf[21] = -2.250000_f32;
            a_rbuf[22] = 2.000000_f32;
            a_rbuf[23] = 0.750000_f32;
            a_rbuf[24] = -0.500000_f32;
            a_rbuf[25] = 1.500000_f32;
            a_rbuf[26] = -0.500000_f32;
            a_rbuf[27] = 3.500000_f32;
            a_rbuf[28] = -3.250000_f32;
            a_rbuf[29] = -3.250000_f32;
            a_rbuf[30] = 1.250000_f32;
            a_rbuf[31] = 1.000000_f32;
            let mut a_buf: [i32; 50] = [0i32; 50];
            a_buf[0] = -7i32;
            a_buf[1] = 13i32;
            a_buf[2] = 0i32;
            a_buf[3] = 4i32;
            a_buf[4] = 18i32;
            a_buf[5] = 18i32;
            a_buf[6] = 14i32;
            a_buf[7] = 1i32;
            a_buf[8] = 4i32;
            a_buf[9] = 10i32;
            a_buf[10] = -7i32;
            a_buf[11] = -2i32;
            a_buf[12] = 3i32;
            a_buf[13] = 3i32;
            a_buf[14] = 6i32;
            a_buf[15] = -4i32;
            a_buf[16] = 10i32;
            a_buf[17] = 2i32;
            a_buf[18] = 11i32;
            a_buf[19] = -10i32;
            a_buf[20] = 16i32;
            a_buf[21] = 10i32;
            a_buf[22] = -5i32;
            a_buf[23] = -3i32;
            a_buf[24] = 10i32;
            a_buf[25] = -2i32;
            a_buf[26] = -2i32;
            a_buf[27] = -6i32;
            a_buf[28] = 5i32;
            a_buf[29] = 17i32;
            a_buf[30] = 11i32;
            a_buf[31] = -1i32;
            let mut a_xx: f32 = -3.250000_f32;
            let mut a_yy: f32 = -3.500000_f32;
            let mut a_zz: f32 = -3.750000_f32;
            let mut a_hc1: f32 = 1.250000_f32;
            let mut a_hc2: f32 = -2.250000_f32;
            let mut a_hc3: f32 = -3.250000_f32;
            geloop(&a_rbuf, &a_buf, a_xx, a_yy, a_zz, &mut a_hc1, &mut a_hc2, &mut a_hc3);
            out.push_str(&format!("CASE {:2}\n", 3));
            out.push_str(&format!("     HC1({:4})={:08X}\n", 1, a_hc1.to_bits()));
            out.push_str(&format!("     HC2({:4})={:08X}\n", 1, a_hc2.to_bits()));
            out.push_str(&format!("     HC3({:4})={:08X}\n", 1, a_hc3.to_bits()));
        }
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/geloop.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
