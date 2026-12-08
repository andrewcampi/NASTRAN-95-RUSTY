//! Port of `vendor/nastran95/mis/alg01.f` (`SUBROUTINE ALG01`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

#[allow(unused_mut, unused_variables, unused_assignments, clippy::all)]
/// Port of Fortran `SUBROUTINE ALG01`.
pub fn alg01(xdata: &[f32], ydata: &[f32], ndata: i32, xin: &[f32], yout: &mut [f32], slope: &mut [f32], nxy: i32, ntype: i32, nwot: i32) {
    let mut a: [f32; 21] = [0.0f32; 21];
    let mut b: [f32; 21] = [0.0f32; 21];
    let mut d: [f32; 21] = [0.0f32; 21];
    let mut dx: f32 = 0.0f32;
    let mut i: i32 = 0i32;
    let mut ii: i32 = 0i32;
    let mut islope: i32 = 0i32;
    let mut iy: i32 = 0i32;
    let mut j: i32 = 0i32;
    let mut jp: i32 = 0i32;
    let mut kp: i32 = 0i32;
    let mut m: [f32; 21] = [0.0f32; 21];
    let mut n: i32 = 0i32;
    let mut yprime: f32 = 0.0f32;
    let mut __do_end_21: i32 = 0;
    let mut __do_step_21: i32 = 1;
    let mut __do_end_49: i32 = 0;
    let mut __do_step_49: i32 = 1;
    let mut __label: i32 = 0;
    'dispatch: loop {
        match __label {
            0 => {
                if ntype == 1 || ndata < 3 {
                    __label = 210;
                    continue 'dispatch;
                }
                a[etch_f77_rt::f_idx(1)] = 1.0_f32;
                b[etch_f77_rt::f_idx(1)] = 0.0_f32;
                d[etch_f77_rt::f_idx(1)] = 0.0_f32;
                n = ndata-1;
                i = 2;
                let __do_end_13 = n;
                let __do_step_13 = 1;
                while (__do_step_13 > 0 && i <= __do_end_13) || (__do_step_13 < 0 && i >= __do_end_13) {
                    a[etch_f77_rt::f_idx(i)] = (xdata[etch_f77_rt::f_idx(i+1)]-xdata[etch_f77_rt::f_idx(i-1)])/3.0_f32-(xdata[etch_f77_rt::f_idx(i)]-xdata[etch_f77_rt::f_idx(i-1)])*b[etch_f77_rt::f_idx(i-1)]/(6.0_f32*a[etch_f77_rt::f_idx(i-1)]);
                    b[etch_f77_rt::f_idx(i)] = (xdata[etch_f77_rt::f_idx(i+1)]-xdata[etch_f77_rt::f_idx(i)])/6.0_f32;
                    d[etch_f77_rt::f_idx(i)] = (ydata[etch_f77_rt::f_idx(i+1)]-ydata[etch_f77_rt::f_idx(i)])/(xdata[etch_f77_rt::f_idx(i+1)]-xdata[etch_f77_rt::f_idx(i)])-(ydata[etch_f77_rt::f_idx(i)]-ydata[etch_f77_rt::f_idx(i-1)])/(xdata[etch_f77_rt::f_idx(i)]-xdata[etch_f77_rt::f_idx(i-1)])-(xdata[etch_f77_rt::f_idx(i)]-xdata[etch_f77_rt::f_idx(i-1)])*d[etch_f77_rt::f_idx(i-1)]/(6.0_f32*a[etch_f77_rt::f_idx(i-1)]);
                    i += __do_step_13;
                }
                a[etch_f77_rt::f_idx(ndata)] = 0.0_f32;
                b[etch_f77_rt::f_idx(ndata)] = 1.0_f32;
                d[etch_f77_rt::f_idx(ndata)] = 0.0_f32;
                m[etch_f77_rt::f_idx(ndata)] = a[etch_f77_rt::f_idx(ndata)]*d[etch_f77_rt::f_idx(n)]/(a[etch_f77_rt::f_idx(ndata)]*b[etch_f77_rt::f_idx(n)]-a[etch_f77_rt::f_idx(n)]*b[etch_f77_rt::f_idx(ndata)]);
                ii = 2;
                let __do_end_24 = ndata;
                let __do_step_24 = 1;
                while (__do_step_24 > 0 && ii <= __do_end_24) || (__do_step_24 < 0 && ii >= __do_end_24) {
                    i = ndata+1-ii;
                    m[etch_f77_rt::f_idx(i)] = (d[etch_f77_rt::f_idx(i)]-b[etch_f77_rt::f_idx(i)]*m[etch_f77_rt::f_idx(i+1)])/a[etch_f77_rt::f_idx(i)];
                    ii += __do_step_24;
                }
                iy = 150;
                if nwot == 1 {
                    iy = 160;
                }
                islope = 160;
                if nwot == 0 {
                    islope = 200;
                }
                j = 2;
                i = 1;
                __do_end_21 = nxy;
                __do_step_21 = 1;
                if (__do_step_21 > 0 && i <= __do_end_21) || (__do_step_21 < 0 && i >= __do_end_21) {
                    __label = 1000021;
                } else {
                    __label = 2000021;
                }
            }
            1000021 => {
                if xin[etch_f77_rt::f_idx(i)] < xdata[etch_f77_rt::f_idx(1)] {
                    __label = 170;
                    continue 'dispatch;
                }
                if xin[etch_f77_rt::f_idx(i)] > xdata[etch_f77_rt::f_idx(ndata)] {
                    __label = 180;
                    continue 'dispatch;
                }
                __label = 130;
            }
            130 => {
                if xin[etch_f77_rt::f_idx(i)] <= xdata[etch_f77_rt::f_idx(j)] {
                    __label = 140;
                    continue 'dispatch;
                }
                j = j+1;
                __label = 130;
                continue 'dispatch;
            }
            140 => {
                dx = xdata[etch_f77_rt::f_idx(j)]-xdata[etch_f77_rt::f_idx(j-1)];
                __label = iy;
                continue 'dispatch;
            }
            150 => {
                yout[etch_f77_rt::f_idx(i)] = m[etch_f77_rt::f_idx(j-1)]/(6.0_f32*dx)*((xdata[etch_f77_rt::f_idx(j)]-xin[etch_f77_rt::f_idx(i)])).powi(3)+m[etch_f77_rt::f_idx(j)]/(6.0_f32*dx)*((xin[etch_f77_rt::f_idx(i)]-xdata[etch_f77_rt::f_idx(j-1)])).powi(3)+(xdata[etch_f77_rt::f_idx(j)]-xin[etch_f77_rt::f_idx(i)])*(ydata[etch_f77_rt::f_idx(j-1)]/dx-m[etch_f77_rt::f_idx(j-1)]/6.0_f32*dx)+(xin[etch_f77_rt::f_idx(i)]-xdata[etch_f77_rt::f_idx(j-1)])*(ydata[etch_f77_rt::f_idx(j)]/dx-m[etch_f77_rt::f_idx(j)]/6.0_f32*dx);
                __label = islope;
                continue 'dispatch;
            }
            160 => {
                slope[etch_f77_rt::f_idx(i)] = (-m[etch_f77_rt::f_idx(j-1)]*((xdata[etch_f77_rt::f_idx(j)]-xin[etch_f77_rt::f_idx(i)])).powi(2)/2.0_f32+m[etch_f77_rt::f_idx(j)]*((xin[etch_f77_rt::f_idx(i)]-xdata[etch_f77_rt::f_idx(j-1)])).powi(2)/2.0_f32+ydata[etch_f77_rt::f_idx(j)]-ydata[etch_f77_rt::f_idx(j-1)])/dx-(m[etch_f77_rt::f_idx(j)]-m[etch_f77_rt::f_idx(j-1)])/6.0_f32*dx;
                __label = 200;
                continue 'dispatch;
            }
            170 => {
                jp = 1;
                kp = 2;
                __label = 190;
                continue 'dispatch;
            }
            180 => {
                jp = ndata;
                kp = n;
                __label = 190;
            }
            190 => {
                yprime = (ydata[etch_f77_rt::f_idx(kp)]-ydata[etch_f77_rt::f_idx(jp)])/(xdata[etch_f77_rt::f_idx(kp)]-xdata[etch_f77_rt::f_idx(jp)])-m[etch_f77_rt::f_idx(kp)]/6.0_f32*(xdata[etch_f77_rt::f_idx(kp)]-xdata[etch_f77_rt::f_idx(jp)]);
                if nwot != 1 {
                    yout[etch_f77_rt::f_idx(i)] = ydata[etch_f77_rt::f_idx(jp)]+(xin[etch_f77_rt::f_idx(i)]-xdata[etch_f77_rt::f_idx(jp)])*yprime;
                }
                if nwot != 0 {
                    slope[etch_f77_rt::f_idx(i)] = yprime;
                }
                __label = 200;
            }
            200 => {
                i += __do_step_21;
                if (__do_step_21 > 0 && i <= __do_end_21) || (__do_step_21 < 0 && i >= __do_end_21) {
                    __label = 1000021;
                    continue 'dispatch;
                }
                __label = 2000021;
            }
            2000021 => {
                return;
            }
            210 => {
                if ndata != 1 {
                    __label = 230;
                    continue 'dispatch;
                }
                i = 1;
                let __do_end_59 = nxy;
                let __do_step_59 = 1;
                while (__do_step_59 > 0 && i <= __do_end_59) || (__do_step_59 < 0 && i >= __do_end_59) {
                    yout[etch_f77_rt::f_idx(i)] = ydata[etch_f77_rt::f_idx(1)];
                    i += __do_step_59;
                }
                return;
            }
            230 => {
                if nwot == 1 {
                    __label = 254;
                    continue 'dispatch;
                }
                j = 2;
                i = 1;
                __do_end_49 = nxy;
                __do_step_49 = 1;
                if (__do_step_49 > 0 && i <= __do_end_49) || (__do_step_49 < 0 && i >= __do_end_49) {
                    __label = 1000049;
                } else {
                    __label = 2000049;
                }
            }
            240 => {
                if xin[etch_f77_rt::f_idx(i)] <= xdata[etch_f77_rt::f_idx(j)] || j == ndata {
                    __label = 250;
                    continue 'dispatch;
                }
                j = j+1;
                __label = 240;
                continue 'dispatch;
            }
            250 => {
                yout[etch_f77_rt::f_idx(i)] = ydata[etch_f77_rt::f_idx(j-1)]+(ydata[etch_f77_rt::f_idx(j)]-ydata[etch_f77_rt::f_idx(j-1)])/(xdata[etch_f77_rt::f_idx(j)]-xdata[etch_f77_rt::f_idx(j-1)])*(xin[etch_f77_rt::f_idx(i)]-xdata[etch_f77_rt::f_idx(j-1)]);
                i += __do_step_49;
                if (__do_step_49 > 0 && i <= __do_end_49) || (__do_step_49 < 0 && i >= __do_end_49) {
                    __label = 1000049;
                    continue 'dispatch;
                }
                __label = 2000049;
            }
            2000049 => {
                if nwot != 2 {
                    return;
                }
                __label = 254;
            }
            254 => {
                yprime = (ydata[etch_f77_rt::f_idx(2)]-ydata[etch_f77_rt::f_idx(1)])/(xdata[etch_f77_rt::f_idx(2)]-xdata[etch_f77_rt::f_idx(1)]);
                i = 1;
                let __do_end_72 = nxy;
                let __do_step_72 = 1;
                while (__do_step_72 > 0 && i <= __do_end_72) || (__do_step_72 < 0 && i >= __do_end_72) {
                    slope[etch_f77_rt::f_idx(i)] = yprime;
                    i += __do_step_72;
                }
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
    fn alg01_matches_gfortran_oracle_bit_exact() {
        let mut out = String::new();
        // ---- CASE 1 ----
        {
            let mut a_xdata: Vec<f32> = vec![0.0f32; 2048];
            a_xdata[0] = 1.250000_f32;
            a_xdata[1] = -3.500000_f32;
            a_xdata[2] = 3.500000_f32;
            a_xdata[3] = 2.000000_f32;
            a_xdata[4] = -1.500000_f32;
            a_xdata[5] = 0.750000_f32;
            a_xdata[6] = 3.500000_f32;
            a_xdata[7] = 0.750000_f32;
            a_xdata[8] = -1.500000_f32;
            a_xdata[9] = 2.750000_f32;
            a_xdata[10] = 0.750000_f32;
            a_xdata[11] = 1.250000_f32;
            a_xdata[12] = 1.500000_f32;
            a_xdata[13] = -3.750000_f32;
            a_xdata[14] = 2.500000_f32;
            a_xdata[15] = 2.250000_f32;
            a_xdata[16] = -1.000000_f32;
            a_xdata[17] = -2.250000_f32;
            a_xdata[18] = -3.000000_f32;
            a_xdata[19] = 0.750000_f32;
            a_xdata[20] = 3.000000_f32;
            a_xdata[21] = -1.500000_f32;
            a_xdata[22] = 1.250000_f32;
            a_xdata[23] = 3.250000_f32;
            a_xdata[24] = -0.750000_f32;
            a_xdata[25] = 0.750000_f32;
            a_xdata[26] = 0.250000_f32;
            a_xdata[27] = 2.750000_f32;
            a_xdata[28] = 1.250000_f32;
            a_xdata[29] = 1.000000_f32;
            a_xdata[30] = 0.750000_f32;
            a_xdata[31] = -2.500000_f32;
            let mut a_ydata: Vec<f32> = vec![0.0f32; 2048];
            a_ydata[0] = 1.500000_f32;
            a_ydata[1] = -2.250000_f32;
            a_ydata[2] = -3.000000_f32;
            a_ydata[3] = 3.250000_f32;
            a_ydata[4] = 2.500000_f32;
            a_ydata[5] = 2.500000_f32;
            a_ydata[6] = -2.750000_f32;
            a_ydata[7] = 1.000000_f32;
            a_ydata[8] = 0.500000_f32;
            a_ydata[9] = -1.000000_f32;
            a_ydata[10] = -0.500000_f32;
            a_ydata[11] = 2.750000_f32;
            a_ydata[12] = 2.500000_f32;
            a_ydata[13] = 0.750000_f32;
            a_ydata[14] = 0.500000_f32;
            a_ydata[15] = 2.750000_f32;
            a_ydata[16] = -3.500000_f32;
            a_ydata[17] = -2.750000_f32;
            a_ydata[18] = -1.250000_f32;
            a_ydata[19] = -1.250000_f32;
            a_ydata[20] = 1.000000_f32;
            a_ydata[21] = 0.250000_f32;
            a_ydata[22] = -2.250000_f32;
            a_ydata[23] = 1.750000_f32;
            a_ydata[24] = -3.000000_f32;
            a_ydata[25] = -0.500000_f32;
            a_ydata[26] = 3.250000_f32;
            a_ydata[27] = -3.000000_f32;
            a_ydata[28] = -1.750000_f32;
            a_ydata[29] = -3.750000_f32;
            a_ydata[30] = -2.750000_f32;
            a_ydata[31] = -3.250000_f32;
            let mut a_ndata: i32 = 4i32;
            let mut a_xin: Vec<f32> = vec![0.0f32; 2048];
            a_xin[0] = -0.750000_f32;
            a_xin[1] = -0.500000_f32;
            a_xin[2] = -1.500000_f32;
            a_xin[3] = 3.000000_f32;
            a_xin[4] = -2.250000_f32;
            a_xin[5] = -3.000000_f32;
            a_xin[6] = 0.500000_f32;
            a_xin[7] = 1.250000_f32;
            a_xin[8] = 1.000000_f32;
            a_xin[9] = 1.750000_f32;
            a_xin[10] = 2.750000_f32;
            a_xin[11] = -2.750000_f32;
            a_xin[12] = 3.000000_f32;
            a_xin[13] = 0.250000_f32;
            a_xin[14] = 3.250000_f32;
            a_xin[15] = -1.750000_f32;
            a_xin[16] = 0.500000_f32;
            a_xin[17] = -3.500000_f32;
            a_xin[18] = -1.000000_f32;
            a_xin[19] = 0.750000_f32;
            a_xin[20] = -3.500000_f32;
            a_xin[21] = 0.500000_f32;
            a_xin[22] = -1.750000_f32;
            a_xin[23] = 0.750000_f32;
            a_xin[24] = -3.750000_f32;
            a_xin[25] = 0.250000_f32;
            a_xin[26] = 0.250000_f32;
            a_xin[27] = -2.500000_f32;
            a_xin[28] = 3.500000_f32;
            a_xin[29] = 0.500000_f32;
            a_xin[30] = 2.500000_f32;
            a_xin[31] = -2.500000_f32;
            let mut a_yout: Vec<f32> = vec![0.0f32; 2048];
            a_yout[0] = -0.750000_f32;
            a_yout[1] = -1.000000_f32;
            a_yout[2] = 2.750000_f32;
            a_yout[3] = 3.250000_f32;
            a_yout[4] = -2.750000_f32;
            a_yout[5] = 2.750000_f32;
            a_yout[6] = -1.750000_f32;
            a_yout[7] = -2.250000_f32;
            a_yout[8] = 3.750000_f32;
            a_yout[9] = 1.000000_f32;
            a_yout[10] = -0.750000_f32;
            a_yout[11] = -0.750000_f32;
            a_yout[12] = -0.750000_f32;
            a_yout[13] = -2.750000_f32;
            a_yout[14] = -3.750000_f32;
            a_yout[15] = 3.000000_f32;
            a_yout[16] = -2.000000_f32;
            a_yout[17] = 3.000000_f32;
            a_yout[18] = -0.500000_f32;
            a_yout[19] = 3.000000_f32;
            a_yout[20] = 0.750000_f32;
            a_yout[21] = 1.750000_f32;
            a_yout[22] = -2.500000_f32;
            a_yout[23] = 0.750000_f32;
            a_yout[24] = -3.000000_f32;
            a_yout[25] = -1.750000_f32;
            a_yout[26] = -1.750000_f32;
            a_yout[27] = 2.500000_f32;
            a_yout[28] = -0.250000_f32;
            a_yout[29] = 3.250000_f32;
            a_yout[30] = -3.000000_f32;
            a_yout[31] = 1.750000_f32;
            let mut a_slope: Vec<f32> = vec![0.0f32; 2048];
            a_slope[0] = 0.250000_f32;
            a_slope[1] = 1.000000_f32;
            a_slope[2] = -1.250000_f32;
            a_slope[3] = -2.500000_f32;
            a_slope[4] = -3.000000_f32;
            a_slope[5] = 2.250000_f32;
            a_slope[6] = 2.250000_f32;
            a_slope[7] = -2.750000_f32;
            a_slope[8] = 1.750000_f32;
            a_slope[9] = 3.000000_f32;
            a_slope[10] = 3.500000_f32;
            a_slope[11] = 1.250000_f32;
            a_slope[12] = -3.000000_f32;
            a_slope[13] = -0.750000_f32;
            a_slope[14] = -3.000000_f32;
            a_slope[15] = -3.000000_f32;
            a_slope[16] = -0.250000_f32;
            a_slope[17] = -2.000000_f32;
            a_slope[18] = -2.250000_f32;
            a_slope[19] = 3.500000_f32;
            a_slope[20] = 1.500000_f32;
            a_slope[21] = -2.250000_f32;
            a_slope[22] = 1.000000_f32;
            a_slope[23] = 0.750000_f32;
            a_slope[24] = 0.500000_f32;
            a_slope[25] = -0.250000_f32;
            a_slope[26] = -0.250000_f32;
            a_slope[27] = -3.000000_f32;
            a_slope[28] = 3.250000_f32;
            a_slope[29] = -3.000000_f32;
            a_slope[30] = 2.750000_f32;
            a_slope[31] = 0.250000_f32;
            let mut a_nxy: i32 = 4i32;
            let mut a_ntype: i32 = 2i32;
            let mut a_nwot: i32 = 1i32;
            alg01(&a_xdata, &a_ydata, a_ndata, &a_xin, &mut a_yout, &mut a_slope, a_nxy, a_ntype, a_nwot);
            out.push_str(&format!("CASE {:2}\n", 1));
            for (idx0, &val) in a_yout.iter().enumerate() {
                if val == 0.0_f32 { continue; }
                out.push_str(&format!("    YOUT({:4})={:08X}\n", idx0 + 1, val.to_bits()));
            }
            for (idx0, &val) in a_slope.iter().enumerate() {
                if val == 0.0_f32 { continue; }
                out.push_str(&format!("   SLOPE({:4})={:08X}\n", idx0 + 1, val.to_bits()));
            }
        }
        // ---- CASE 2 ----
        {
            let mut a_xdata: Vec<f32> = vec![0.0f32; 2048];
            a_xdata[0] = 0.000000_f32;
            a_xdata[1] = 0.000000_f32;
            a_xdata[2] = 0.000000_f32;
            a_xdata[3] = -1.000000_f32;
            a_xdata[4] = 1.000000_f32;
            a_xdata[5] = -3.250000_f32;
            a_xdata[6] = -3.500000_f32;
            a_xdata[7] = -3.250000_f32;
            a_xdata[8] = 3.250000_f32;
            a_xdata[9] = 0.250000_f32;
            a_xdata[10] = -1.750000_f32;
            a_xdata[11] = -2.250000_f32;
            a_xdata[12] = -0.750000_f32;
            a_xdata[13] = -3.250000_f32;
            a_xdata[14] = -2.000000_f32;
            a_xdata[15] = 2.750000_f32;
            a_xdata[16] = -1.000000_f32;
            a_xdata[17] = -1.500000_f32;
            a_xdata[18] = 0.750000_f32;
            a_xdata[19] = -3.500000_f32;
            a_xdata[20] = -0.500000_f32;
            a_xdata[21] = 2.500000_f32;
            a_xdata[22] = -0.500000_f32;
            a_xdata[23] = -2.250000_f32;
            a_xdata[24] = -3.000000_f32;
            a_xdata[25] = 0.000000_f32;
            a_xdata[26] = 3.000000_f32;
            a_xdata[27] = -1.250000_f32;
            a_xdata[28] = -3.250000_f32;
            a_xdata[29] = 0.250000_f32;
            a_xdata[30] = 3.500000_f32;
            a_xdata[31] = -2.250000_f32;
            let mut a_ydata: Vec<f32> = vec![0.0f32; 2048];
            a_ydata[0] = 0.000000_f32;
            a_ydata[1] = 0.000000_f32;
            a_ydata[2] = 0.000000_f32;
            a_ydata[3] = -1.500000_f32;
            a_ydata[4] = 0.000000_f32;
            a_ydata[5] = 1.750000_f32;
            a_ydata[6] = -2.250000_f32;
            a_ydata[7] = -1.000000_f32;
            a_ydata[8] = 3.750000_f32;
            a_ydata[9] = -2.000000_f32;
            a_ydata[10] = -3.250000_f32;
            a_ydata[11] = 3.250000_f32;
            a_ydata[12] = -0.750000_f32;
            a_ydata[13] = 2.250000_f32;
            a_ydata[14] = -1.500000_f32;
            a_ydata[15] = -3.000000_f32;
            a_ydata[16] = 0.500000_f32;
            a_ydata[17] = 0.500000_f32;
            a_ydata[18] = -1.750000_f32;
            a_ydata[19] = 0.500000_f32;
            a_ydata[20] = 2.500000_f32;
            a_ydata[21] = -2.250000_f32;
            a_ydata[22] = -2.000000_f32;
            a_ydata[23] = 0.750000_f32;
            a_ydata[24] = 2.750000_f32;
            a_ydata[25] = -0.250000_f32;
            a_ydata[26] = -1.250000_f32;
            a_ydata[27] = 2.000000_f32;
            a_ydata[28] = 1.500000_f32;
            a_ydata[29] = -2.750000_f32;
            a_ydata[30] = -1.250000_f32;
            a_ydata[31] = 2.750000_f32;
            let mut a_ndata: i32 = 3i32;
            let mut a_xin: Vec<f32> = vec![0.0f32; 2048];
            a_xin[0] = 0.000000_f32;
            a_xin[1] = 0.000000_f32;
            a_xin[2] = 0.000000_f32;
            a_xin[3] = 0.750000_f32;
            a_xin[4] = -0.750000_f32;
            a_xin[5] = 2.750000_f32;
            a_xin[6] = -2.000000_f32;
            a_xin[7] = 0.250000_f32;
            a_xin[8] = 3.000000_f32;
            a_xin[9] = 2.000000_f32;
            a_xin[10] = 2.250000_f32;
            a_xin[11] = -0.250000_f32;
            a_xin[12] = 2.500000_f32;
            a_xin[13] = 1.500000_f32;
            a_xin[14] = 1.500000_f32;
            a_xin[15] = -2.750000_f32;
            a_xin[16] = 0.250000_f32;
            a_xin[17] = -3.500000_f32;
            a_xin[18] = 0.500000_f32;
            a_xin[19] = -2.000000_f32;
            a_xin[20] = 0.250000_f32;
            a_xin[21] = -1.750000_f32;
            a_xin[22] = 2.250000_f32;
            a_xin[23] = -2.750000_f32;
            a_xin[24] = -2.000000_f32;
            a_xin[25] = 1.750000_f32;
            a_xin[26] = -1.750000_f32;
            a_xin[27] = -2.000000_f32;
            a_xin[28] = 0.500000_f32;
            a_xin[29] = -2.500000_f32;
            a_xin[30] = 3.500000_f32;
            a_xin[31] = -0.500000_f32;
            let mut a_yout: Vec<f32> = vec![0.0f32; 2048];
            a_yout[0] = 0.000000_f32;
            a_yout[1] = 0.000000_f32;
            a_yout[2] = 0.000000_f32;
            a_yout[3] = 1.250000_f32;
            a_yout[4] = -0.750000_f32;
            a_yout[5] = -2.000000_f32;
            a_yout[6] = 0.000000_f32;
            a_yout[7] = -3.750000_f32;
            a_yout[8] = 2.500000_f32;
            a_yout[9] = 3.500000_f32;
            a_yout[10] = -3.750000_f32;
            a_yout[11] = -2.250000_f32;
            a_yout[12] = -2.000000_f32;
            a_yout[13] = 1.000000_f32;
            a_yout[14] = 1.500000_f32;
            a_yout[15] = -2.000000_f32;
            a_yout[16] = -2.000000_f32;
            a_yout[17] = 3.750000_f32;
            a_yout[18] = 3.500000_f32;
            a_yout[19] = -1.250000_f32;
            a_yout[20] = -2.750000_f32;
            a_yout[21] = 1.250000_f32;
            a_yout[22] = 3.250000_f32;
            a_yout[23] = 2.500000_f32;
            a_yout[24] = -3.250000_f32;
            a_yout[25] = -3.250000_f32;
            a_yout[26] = -0.750000_f32;
            a_yout[27] = -1.000000_f32;
            a_yout[28] = -2.000000_f32;
            a_yout[29] = 1.000000_f32;
            a_yout[30] = -1.000000_f32;
            a_yout[31] = 0.000000_f32;
            let mut a_slope: Vec<f32> = vec![0.0f32; 2048];
            a_slope[0] = 0.000000_f32;
            a_slope[1] = 0.000000_f32;
            a_slope[2] = 0.000000_f32;
            a_slope[3] = 3.250000_f32;
            a_slope[4] = 2.000000_f32;
            a_slope[5] = -1.500000_f32;
            a_slope[6] = 1.500000_f32;
            a_slope[7] = -3.000000_f32;
            a_slope[8] = -2.500000_f32;
            a_slope[9] = 0.250000_f32;
            a_slope[10] = -1.000000_f32;
            a_slope[11] = 3.250000_f32;
            a_slope[12] = 2.250000_f32;
            a_slope[13] = 3.250000_f32;
            a_slope[14] = 2.500000_f32;
            a_slope[15] = -0.250000_f32;
            a_slope[16] = -1.750000_f32;
            a_slope[17] = -1.250000_f32;
            a_slope[18] = -2.750000_f32;
            a_slope[19] = 1.500000_f32;
            a_slope[20] = 2.750000_f32;
            a_slope[21] = 3.750000_f32;
            a_slope[22] = -1.000000_f32;
            a_slope[23] = 2.750000_f32;
            a_slope[24] = 3.250000_f32;
            a_slope[25] = -0.500000_f32;
            a_slope[26] = 3.750000_f32;
            a_slope[27] = -2.000000_f32;
            a_slope[28] = -2.500000_f32;
            a_slope[29] = 1.250000_f32;
            a_slope[30] = -2.250000_f32;
            a_slope[31] = -3.500000_f32;
            let mut a_nxy: i32 = 3i32;
            let mut a_ntype: i32 = 1i32;
            let mut a_nwot: i32 = 1i32;
            alg01(&a_xdata, &a_ydata, a_ndata, &a_xin, &mut a_yout, &mut a_slope, a_nxy, a_ntype, a_nwot);
            out.push_str(&format!("CASE {:2}\n", 2));
            for (idx0, &val) in a_yout.iter().enumerate() {
                if val == 0.0_f32 { continue; }
                out.push_str(&format!("    YOUT({:4})={:08X}\n", idx0 + 1, val.to_bits()));
            }
            for (idx0, &val) in a_slope.iter().enumerate() {
                if val == 0.0_f32 { continue; }
                out.push_str(&format!("   SLOPE({:4})={:08X}\n", idx0 + 1, val.to_bits()));
            }
        }
        // ---- CASE 3 ----
        {
            let mut a_xdata: Vec<f32> = vec![0.0f32; 2048];
            a_xdata[0] = 3.750000_f32;
            a_xdata[1] = 0.250000_f32;
            a_xdata[2] = 1.750000_f32;
            a_xdata[3] = 2.250000_f32;
            a_xdata[4] = -0.250000_f32;
            a_xdata[5] = -1.750000_f32;
            a_xdata[6] = -0.750000_f32;
            a_xdata[7] = -2.250000_f32;
            a_xdata[8] = 1.250000_f32;
            a_xdata[9] = -3.750000_f32;
            a_xdata[10] = -3.500000_f32;
            a_xdata[11] = 0.500000_f32;
            a_xdata[12] = 2.250000_f32;
            a_xdata[13] = -3.000000_f32;
            a_xdata[14] = -0.750000_f32;
            a_xdata[15] = 3.750000_f32;
            a_xdata[16] = -0.250000_f32;
            a_xdata[17] = 3.500000_f32;
            a_xdata[18] = 1.250000_f32;
            a_xdata[19] = -0.250000_f32;
            a_xdata[20] = 3.750000_f32;
            a_xdata[21] = 2.000000_f32;
            a_xdata[22] = 1.750000_f32;
            a_xdata[23] = 1.250000_f32;
            a_xdata[24] = -1.500000_f32;
            a_xdata[25] = 1.500000_f32;
            a_xdata[26] = 0.500000_f32;
            a_xdata[27] = -2.000000_f32;
            a_xdata[28] = -2.250000_f32;
            a_xdata[29] = 0.250000_f32;
            a_xdata[30] = 1.750000_f32;
            a_xdata[31] = -1.250000_f32;
            let mut a_ydata: Vec<f32> = vec![0.0f32; 2048];
            a_ydata[0] = -1.250000_f32;
            a_ydata[1] = -3.500000_f32;
            a_ydata[2] = 0.250000_f32;
            a_ydata[3] = 2.750000_f32;
            a_ydata[4] = 0.750000_f32;
            a_ydata[5] = -2.000000_f32;
            a_ydata[6] = 2.000000_f32;
            a_ydata[7] = -3.250000_f32;
            a_ydata[8] = -3.500000_f32;
            a_ydata[9] = 0.250000_f32;
            a_ydata[10] = 0.250000_f32;
            a_ydata[11] = 0.250000_f32;
            a_ydata[12] = 0.750000_f32;
            a_ydata[13] = -3.500000_f32;
            a_ydata[14] = 2.250000_f32;
            a_ydata[15] = -1.250000_f32;
            a_ydata[16] = 2.500000_f32;
            a_ydata[17] = 0.750000_f32;
            a_ydata[18] = -1.000000_f32;
            a_ydata[19] = 2.250000_f32;
            a_ydata[20] = -3.500000_f32;
            a_ydata[21] = 2.750000_f32;
            a_ydata[22] = 1.000000_f32;
            a_ydata[23] = -1.250000_f32;
            a_ydata[24] = 0.500000_f32;
            a_ydata[25] = -1.750000_f32;
            a_ydata[26] = -2.750000_f32;
            a_ydata[27] = 3.250000_f32;
            a_ydata[28] = 2.000000_f32;
            a_ydata[29] = -2.500000_f32;
            a_ydata[30] = 3.250000_f32;
            a_ydata[31] = 2.500000_f32;
            let mut a_ndata: i32 = 6i32;
            let mut a_xin: Vec<f32> = vec![0.0f32; 2048];
            a_xin[0] = -0.750000_f32;
            a_xin[1] = -3.500000_f32;
            a_xin[2] = 3.750000_f32;
            a_xin[3] = -0.750000_f32;
            a_xin[4] = -3.750000_f32;
            a_xin[5] = -3.500000_f32;
            a_xin[6] = 2.000000_f32;
            a_xin[7] = 1.250000_f32;
            a_xin[8] = 1.750000_f32;
            a_xin[9] = -0.250000_f32;
            a_xin[10] = -3.000000_f32;
            a_xin[11] = 2.750000_f32;
            a_xin[12] = 3.000000_f32;
            a_xin[13] = 2.250000_f32;
            a_xin[14] = -2.750000_f32;
            a_xin[15] = 2.000000_f32;
            a_xin[16] = 1.500000_f32;
            a_xin[17] = -3.250000_f32;
            a_xin[18] = -1.250000_f32;
            a_xin[19] = 2.000000_f32;
            a_xin[20] = 1.000000_f32;
            a_xin[21] = -2.500000_f32;
            a_xin[22] = 1.000000_f32;
            a_xin[23] = -3.500000_f32;
            a_xin[24] = 0.750000_f32;
            a_xin[25] = -3.750000_f32;
            a_xin[26] = 3.000000_f32;
            a_xin[27] = 1.500000_f32;
            a_xin[28] = -3.750000_f32;
            a_xin[29] = -3.250000_f32;
            a_xin[30] = 1.250000_f32;
            a_xin[31] = -2.750000_f32;
            let mut a_yout: Vec<f32> = vec![0.0f32; 2048];
            a_yout[0] = -1.000000_f32;
            a_yout[1] = 3.750000_f32;
            a_yout[2] = 2.250000_f32;
            a_yout[3] = -1.250000_f32;
            a_yout[4] = -0.250000_f32;
            a_yout[5] = 2.500000_f32;
            a_yout[6] = 3.750000_f32;
            a_yout[7] = 0.750000_f32;
            a_yout[8] = 2.750000_f32;
            a_yout[9] = -2.500000_f32;
            a_yout[10] = -0.500000_f32;
            a_yout[11] = 3.750000_f32;
            a_yout[12] = 0.750000_f32;
            a_yout[13] = 2.000000_f32;
            a_yout[14] = -1.250000_f32;
            a_yout[15] = -2.500000_f32;
            a_yout[16] = -2.500000_f32;
            a_yout[17] = 2.250000_f32;
            a_yout[18] = 1.250000_f32;
            a_yout[19] = -0.250000_f32;
            a_yout[20] = 1.750000_f32;
            a_yout[21] = 2.750000_f32;
            a_yout[22] = 1.750000_f32;
            a_yout[23] = 3.000000_f32;
            a_yout[24] = -0.500000_f32;
            a_yout[25] = 2.500000_f32;
            a_yout[26] = 0.750000_f32;
            a_yout[27] = -1.500000_f32;
            a_yout[28] = -1.000000_f32;
            a_yout[29] = -1.750000_f32;
            a_yout[30] = 3.500000_f32;
            a_yout[31] = -1.000000_f32;
            let mut a_slope: Vec<f32> = vec![0.0f32; 2048];
            a_slope[0] = -0.250000_f32;
            a_slope[1] = -2.250000_f32;
            a_slope[2] = 2.250000_f32;
            a_slope[3] = 0.750000_f32;
            a_slope[4] = 2.250000_f32;
            a_slope[5] = -1.250000_f32;
            a_slope[6] = -2.750000_f32;
            a_slope[7] = -1.000000_f32;
            a_slope[8] = -1.250000_f32;
            a_slope[9] = 0.500000_f32;
            a_slope[10] = 2.750000_f32;
            a_slope[11] = -0.500000_f32;
            a_slope[12] = 1.250000_f32;
            a_slope[13] = 2.750000_f32;
            a_slope[14] = 2.250000_f32;
            a_slope[15] = 1.000000_f32;
            a_slope[16] = -2.250000_f32;
            a_slope[17] = 2.750000_f32;
            a_slope[18] = 3.250000_f32;
            a_slope[19] = 3.250000_f32;
            a_slope[20] = -0.750000_f32;
            a_slope[21] = -2.000000_f32;
            a_slope[22] = -3.250000_f32;
            a_slope[23] = 0.500000_f32;
            a_slope[24] = -1.750000_f32;
            a_slope[25] = 1.750000_f32;
            a_slope[26] = 0.500000_f32;
            a_slope[27] = 1.000000_f32;
            a_slope[28] = -3.750000_f32;
            a_slope[29] = -2.750000_f32;
            a_slope[30] = 3.750000_f32;
            a_slope[31] = 2.750000_f32;
            let mut a_nxy: i32 = 6i32;
            let mut a_ntype: i32 = 4i32;
            let mut a_nwot: i32 = 1i32;
            alg01(&a_xdata, &a_ydata, a_ndata, &a_xin, &mut a_yout, &mut a_slope, a_nxy, a_ntype, a_nwot);
            out.push_str(&format!("CASE {:2}\n", 3));
            for (idx0, &val) in a_yout.iter().enumerate() {
                if val == 0.0_f32 { continue; }
                out.push_str(&format!("    YOUT({:4})={:08X}\n", idx0 + 1, val.to_bits()));
            }
            for (idx0, &val) in a_slope.iter().enumerate() {
                if val == 0.0_f32 { continue; }
                out.push_str(&format!("   SLOPE({:4})={:08X}\n", idx0 + 1, val.to_bits()));
            }
        }
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/alg01.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
