//! Port of `vendor/nastran95/mis/alg14.f` (`SUBROUTINE ALG14`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

#[allow(unused_mut, unused_variables, unused_assignments, clippy::all)]
/// Port of Fortran `SUBROUTINE ALG14`.
pub fn alg14(xdata: &[f32], ydata: &[f32], ndata: i32, xin: &[f32], yout: &mut [f32], yprime: &mut [f32], nxy: i32, nwot: i32) {
    let mut a: [f32; 65] = [0.0f32; 65];
    let mut b: [f32; 65] = [0.0f32; 65];
    let mut d: [f32; 65] = [0.0f32; 65];
    let mut dx: f32 = 0.0f32;
    let mut e1: f32 = 0.0f32;
    let mut e2: f32 = 0.0f32;
    let mut i: i32 = 0i32;
    let mut ii: i32 = 0i32;
    let mut j: i32 = 0i32;
    let mut m: [f32; 65] = [0.0f32; 65];
    let mut n: i32 = 0i32;
    let mut ydash: f32 = 0.0f32;
    let mut __label: i32 = 0;
    'dispatch: loop {
        match __label {
            0 => {
                match etch_f77_rt::arith_cmp(ndata-2) {
                    -1 => { __label = 240; }
                    0 => { __label = 10; }
                    _ => { __label = 70; }
                }
                continue 'dispatch;
            }
            10 => {
                match etch_f77_rt::arith_cmp(nwot-1) {
                    -1 => { __label = 20; }
                    0 => { __label = 40; }
                    _ => { __label = 20; }
                }
                continue 'dispatch;
            }
            20 => {
                i = 1;
                let __do_end_14 = nxy;
                let __do_step_14 = 1;
                while (__do_step_14 > 0 && i <= __do_end_14) || (__do_step_14 < 0 && i >= __do_end_14) {
                    yout[etch_f77_rt::f_idx(i)] = ((ydata[etch_f77_rt::f_idx(2)]-ydata[etch_f77_rt::f_idx(1)])/(xdata[etch_f77_rt::f_idx(2)]-xdata[etch_f77_rt::f_idx(1)]))*(xin[etch_f77_rt::f_idx(i)]-xdata[etch_f77_rt::f_idx(1)])+ydata[etch_f77_rt::f_idx(1)];
                    i += __do_step_14;
                }
                __label = 40;
            }
            40 => {
                if etch_f77_rt::arith_cmp(nwot) <= 0 {
                    __label = 240;
                } else {
                    __label = 50;
                }
                continue 'dispatch;
            }
            50 => {
                i = 1;
                let __do_end_18 = nxy;
                let __do_step_18 = 1;
                while (__do_step_18 > 0 && i <= __do_end_18) || (__do_step_18 < 0 && i >= __do_end_18) {
                    yprime[etch_f77_rt::f_idx(i)] = (ydata[etch_f77_rt::f_idx(2)]-ydata[etch_f77_rt::f_idx(1)])/(xdata[etch_f77_rt::f_idx(2)]-xdata[etch_f77_rt::f_idx(1)]);
                    i += __do_step_18;
                }
                __label = 240;
                continue 'dispatch;
            }
            70 => {
                e1 = 1.0_f32;
                e2 = 1.0_f32;
                a[etch_f77_rt::f_idx(1)] = 1.0_f32;
                b[etch_f77_rt::f_idx(1)] = -e1;
                d[etch_f77_rt::f_idx(1)] = 0.0_f32;
                n = ndata-1;
                i = 2;
                let __do_end_28 = n;
                let __do_step_28 = 1;
                while (__do_step_28 > 0 && i <= __do_end_28) || (__do_step_28 < 0 && i >= __do_end_28) {
                    a[etch_f77_rt::f_idx(i)] = (xdata[etch_f77_rt::f_idx(i+1)]-xdata[etch_f77_rt::f_idx(i-1)])/3.0_f32-(xdata[etch_f77_rt::f_idx(i)]-xdata[etch_f77_rt::f_idx(i-1)])*b[etch_f77_rt::f_idx(i-1)]/(6.0_f32*a[etch_f77_rt::f_idx(i-1)]);
                    b[etch_f77_rt::f_idx(i)] = (xdata[etch_f77_rt::f_idx(i+1)]-xdata[etch_f77_rt::f_idx(i)])/6.0_f32;
                    d[etch_f77_rt::f_idx(i)] = (ydata[etch_f77_rt::f_idx(i+1)]-ydata[etch_f77_rt::f_idx(i)])/(xdata[etch_f77_rt::f_idx(i+1)]-xdata[etch_f77_rt::f_idx(i)])-(ydata[etch_f77_rt::f_idx(i)]-ydata[etch_f77_rt::f_idx(i-1)])/(xdata[etch_f77_rt::f_idx(i)]-xdata[etch_f77_rt::f_idx(i-1)])-(xdata[etch_f77_rt::f_idx(i)]-xdata[etch_f77_rt::f_idx(i-1)])*d[etch_f77_rt::f_idx(i-1)]/6.0_f32/a[etch_f77_rt::f_idx(i-1)];
                    i += __do_step_28;
                }
                a[etch_f77_rt::f_idx(ndata)] = -e2;
                b[etch_f77_rt::f_idx(ndata)] = 1.0_f32;
                d[etch_f77_rt::f_idx(ndata)] = 0.0_f32;
                m[etch_f77_rt::f_idx(ndata)] = a[etch_f77_rt::f_idx(ndata)]*d[etch_f77_rt::f_idx(n)]/(a[etch_f77_rt::f_idx(ndata)]*b[etch_f77_rt::f_idx(n)]-a[etch_f77_rt::f_idx(n)]*b[etch_f77_rt::f_idx(ndata)]);
                ii = 2;
                let __do_end_38 = ndata;
                let __do_step_38 = 1;
                while (__do_step_38 > 0 && ii <= __do_end_38) || (__do_step_38 < 0 && ii >= __do_end_38) {
                    i = ndata+1-ii;
                    m[etch_f77_rt::f_idx(i)] = (d[etch_f77_rt::f_idx(i)]-b[etch_f77_rt::f_idx(i)]*m[etch_f77_rt::f_idx(i+1)])/a[etch_f77_rt::f_idx(i)];
                    ii += __do_step_38;
                }
                j = 1;
                i = 1;
                __label = 100;
            }
            100 => {
                if etch_f77_rt::arith_cmp(xin[etch_f77_rt::f_idx(i)]-xdata[etch_f77_rt::f_idx(1)]) <= 0 {
                    __label = 190;
                } else {
                    __label = 110;
                }
                continue 'dispatch;
            }
            110 => {
                if etch_f77_rt::arith_cmp(xin[etch_f77_rt::f_idx(i)]-xdata[etch_f77_rt::f_idx(j+1)]) <= 0 {
                    __label = 140;
                } else {
                    __label = 120;
                }
                continue 'dispatch;
            }
            120 => {
                if etch_f77_rt::arith_cmp(j+1-ndata) < 0 {
                    __label = 130;
                } else {
                    __label = 140;
                }
                continue 'dispatch;
            }
            130 => {
                j = j+1;
                __label = 110;
                continue 'dispatch;
            }
            140 => {
                if etch_f77_rt::arith_cmp(xin[etch_f77_rt::f_idx(i)]-xdata[etch_f77_rt::f_idx(ndata)]) < 0 {
                    __label = 150;
                } else {
                    __label = 220;
                }
                continue 'dispatch;
            }
            150 => {
                dx = xdata[etch_f77_rt::f_idx(j+1)]-xdata[etch_f77_rt::f_idx(j)];
                match etch_f77_rt::arith_cmp(nwot-1) {
                    -1 => { __label = 160; }
                    0 => { __label = 170; }
                    _ => { __label = 160; }
                }
                continue 'dispatch;
            }
            160 => {
                yout[etch_f77_rt::f_idx(i)] = m[etch_f77_rt::f_idx(j)]/(6.0_f32*dx)*((xdata[etch_f77_rt::f_idx(j+1)]-xin[etch_f77_rt::f_idx(i)])).powi(3)+m[etch_f77_rt::f_idx(j+1)]/(6.0_f32*dx)*((xin[etch_f77_rt::f_idx(i)]-xdata[etch_f77_rt::f_idx(j)])).powi(3)+(xdata[etch_f77_rt::f_idx(j+1)]-xin[etch_f77_rt::f_idx(i)])*(ydata[etch_f77_rt::f_idx(j)]/dx-m[etch_f77_rt::f_idx(j)]/6.0_f32*dx)+(xin[etch_f77_rt::f_idx(i)]-xdata[etch_f77_rt::f_idx(j)])*(ydata[etch_f77_rt::f_idx(j+1)]/dx-m[etch_f77_rt::f_idx(j+1)]/6.0_f32*dx);
                match etch_f77_rt::arith_cmp(nwot) {
                    -1 => { __label = 170; }
                    0 => { __label = 180; }
                    _ => { __label = 170; }
                }
                continue 'dispatch;
            }
            170 => {
                yprime[etch_f77_rt::f_idx(i)] = (-m[etch_f77_rt::f_idx(j)]*((xdata[etch_f77_rt::f_idx(j+1)]-xin[etch_f77_rt::f_idx(i)])).powi(2)/2.0_f32+m[etch_f77_rt::f_idx(j+1)]*((xin[etch_f77_rt::f_idx(i)]-xdata[etch_f77_rt::f_idx(j)])).powi(2)/2.0_f32+ydata[etch_f77_rt::f_idx(j+1)]-ydata[etch_f77_rt::f_idx(j)])/dx-(m[etch_f77_rt::f_idx(j+1)]-m[etch_f77_rt::f_idx(j)])/6.0_f32*dx;
                __label = 180;
            }
            180 => {
                i = i+1;
                if etch_f77_rt::arith_cmp(i-nxy) <= 0 {
                    __label = 100;
                } else {
                    __label = 240;
                }
                continue 'dispatch;
            }
            190 => {
                ydash = (ydata[etch_f77_rt::f_idx(2)]-ydata[etch_f77_rt::f_idx(1)])/(xdata[etch_f77_rt::f_idx(2)]-xdata[etch_f77_rt::f_idx(1)])-(m[etch_f77_rt::f_idx(1)]/3.0_f32+m[etch_f77_rt::f_idx(2)]/6.0_f32)*(xdata[etch_f77_rt::f_idx(2)]-xdata[etch_f77_rt::f_idx(1)]);
                match etch_f77_rt::arith_cmp(nwot-1) {
                    -1 => { __label = 200; }
                    0 => { __label = 210; }
                    _ => { __label = 200; }
                }
                continue 'dispatch;
            }
            200 => {
                yout[etch_f77_rt::f_idx(i)] = ydata[etch_f77_rt::f_idx(1)]-ydash*(xdata[etch_f77_rt::f_idx(1)]-xin[etch_f77_rt::f_idx(i)]);
                match etch_f77_rt::arith_cmp(nwot) {
                    -1 => { __label = 210; }
                    0 => { __label = 180; }
                    _ => { __label = 210; }
                }
                continue 'dispatch;
            }
            210 => {
                yprime[etch_f77_rt::f_idx(i)] = ydash;
                __label = 180;
                continue 'dispatch;
            }
            220 => {
                ydash = (ydata[etch_f77_rt::f_idx(ndata)]-ydata[etch_f77_rt::f_idx(n)])/(xdata[etch_f77_rt::f_idx(ndata)]-xdata[etch_f77_rt::f_idx(n)])+(m[etch_f77_rt::f_idx(ndata)]/3.0_f32+m[etch_f77_rt::f_idx(n)]/6.0_f32)*(xdata[etch_f77_rt::f_idx(ndata)]-xdata[etch_f77_rt::f_idx(n)]);
                match etch_f77_rt::arith_cmp(nwot-1) {
                    -1 => { __label = 230; }
                    0 => { __label = 210; }
                    _ => { __label = 230; }
                }
                continue 'dispatch;
            }
            230 => {
                yout[etch_f77_rt::f_idx(i)] = ydata[etch_f77_rt::f_idx(ndata)]+ydash*(xin[etch_f77_rt::f_idx(i)]-xdata[etch_f77_rt::f_idx(ndata)]);
                match etch_f77_rt::arith_cmp(nwot) {
                    -1 => { __label = 210; }
                    0 => { __label = 180; }
                    _ => { __label = 210; }
                }
                continue 'dispatch;
            }
            240 => {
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
    fn alg14_matches_gfortran_oracle_bit_exact() {
        let mut out = String::new();
        // ---- CASE 1 ----
        {
            let mut a_xdata: Vec<f32> = vec![0.0f32; 2048];
            a_xdata[0] = 0.750000_f32;
            a_xdata[1] = -3.750000_f32;
            a_xdata[2] = 2.000000_f32;
            a_xdata[3] = -3.000000_f32;
            a_xdata[4] = 3.000000_f32;
            a_xdata[5] = -3.250000_f32;
            a_xdata[6] = 1.250000_f32;
            a_xdata[7] = 3.250000_f32;
            a_xdata[8] = 2.250000_f32;
            a_xdata[9] = -1.000000_f32;
            a_xdata[10] = 3.750000_f32;
            a_xdata[11] = -1.500000_f32;
            a_xdata[12] = 3.750000_f32;
            a_xdata[13] = -2.250000_f32;
            a_xdata[14] = -1.000000_f32;
            a_xdata[15] = 2.750000_f32;
            a_xdata[16] = -3.250000_f32;
            a_xdata[17] = 2.000000_f32;
            a_xdata[18] = -0.750000_f32;
            a_xdata[19] = -3.500000_f32;
            a_xdata[20] = -1.750000_f32;
            a_xdata[21] = -2.250000_f32;
            a_xdata[22] = -1.250000_f32;
            a_xdata[23] = -2.000000_f32;
            a_xdata[24] = 0.250000_f32;
            a_xdata[25] = -1.750000_f32;
            a_xdata[26] = -2.250000_f32;
            a_xdata[27] = 3.000000_f32;
            a_xdata[28] = 2.250000_f32;
            a_xdata[29] = -1.000000_f32;
            a_xdata[30] = 1.750000_f32;
            a_xdata[31] = -0.250000_f32;
            let mut a_ydata: Vec<f32> = vec![0.0f32; 2048];
            a_ydata[0] = -2.250000_f32;
            a_ydata[1] = 0.500000_f32;
            a_ydata[2] = -1.000000_f32;
            a_ydata[3] = 3.750000_f32;
            a_ydata[4] = 0.500000_f32;
            a_ydata[5] = -0.250000_f32;
            a_ydata[6] = -2.000000_f32;
            a_ydata[7] = 1.250000_f32;
            a_ydata[8] = -1.500000_f32;
            a_ydata[9] = 1.750000_f32;
            a_ydata[10] = -0.250000_f32;
            a_ydata[11] = 1.750000_f32;
            a_ydata[12] = -1.750000_f32;
            a_ydata[13] = 1.750000_f32;
            a_ydata[14] = 3.500000_f32;
            a_ydata[15] = -3.750000_f32;
            a_ydata[16] = -3.000000_f32;
            a_ydata[17] = 1.750000_f32;
            a_ydata[18] = -1.500000_f32;
            a_ydata[19] = -3.000000_f32;
            a_ydata[20] = 2.750000_f32;
            a_ydata[21] = -3.750000_f32;
            a_ydata[22] = 2.500000_f32;
            a_ydata[23] = 3.000000_f32;
            a_ydata[24] = -1.500000_f32;
            a_ydata[25] = -2.500000_f32;
            a_ydata[26] = -0.750000_f32;
            a_ydata[27] = 0.750000_f32;
            a_ydata[28] = 1.500000_f32;
            a_ydata[29] = -2.750000_f32;
            a_ydata[30] = -3.250000_f32;
            a_ydata[31] = 2.500000_f32;
            let mut a_ndata: i32 = 4i32;
            let mut a_xin: Vec<f32> = vec![0.0f32; 2048];
            a_xin[0] = 2.000000_f32;
            a_xin[1] = 0.250000_f32;
            a_xin[2] = -2.500000_f32;
            a_xin[3] = 2.250000_f32;
            a_xin[4] = -2.000000_f32;
            a_xin[5] = 2.250000_f32;
            a_xin[6] = -0.750000_f32;
            a_xin[7] = 0.500000_f32;
            a_xin[8] = 1.500000_f32;
            a_xin[9] = -1.500000_f32;
            a_xin[10] = -1.000000_f32;
            a_xin[11] = -0.750000_f32;
            a_xin[12] = -3.500000_f32;
            a_xin[13] = -3.250000_f32;
            a_xin[14] = 3.000000_f32;
            a_xin[15] = -2.750000_f32;
            a_xin[16] = 3.500000_f32;
            a_xin[17] = 0.500000_f32;
            a_xin[18] = 3.000000_f32;
            a_xin[19] = 1.250000_f32;
            a_xin[20] = -2.750000_f32;
            a_xin[21] = 0.250000_f32;
            a_xin[22] = 2.250000_f32;
            a_xin[23] = -1.750000_f32;
            a_xin[24] = 1.250000_f32;
            a_xin[25] = -3.250000_f32;
            a_xin[26] = -0.750000_f32;
            a_xin[27] = -1.000000_f32;
            a_xin[28] = -3.000000_f32;
            a_xin[29] = 1.000000_f32;
            a_xin[30] = -2.250000_f32;
            a_xin[31] = -1.250000_f32;
            let mut a_yout: Vec<f32> = vec![0.0f32; 2048];
            a_yout[0] = 3.750000_f32;
            a_yout[1] = -0.500000_f32;
            a_yout[2] = -3.500000_f32;
            a_yout[3] = 0.750000_f32;
            a_yout[4] = -2.250000_f32;
            a_yout[5] = 3.250000_f32;
            a_yout[6] = 0.500000_f32;
            a_yout[7] = 0.750000_f32;
            a_yout[8] = -3.000000_f32;
            a_yout[9] = -3.250000_f32;
            a_yout[10] = -0.500000_f32;
            a_yout[11] = 0.750000_f32;
            a_yout[12] = 1.250000_f32;
            a_yout[13] = -3.000000_f32;
            a_yout[14] = -2.250000_f32;
            a_yout[15] = -1.000000_f32;
            a_yout[16] = 0.750000_f32;
            a_yout[17] = -3.750000_f32;
            a_yout[18] = 3.000000_f32;
            a_yout[19] = 3.750000_f32;
            a_yout[20] = 1.250000_f32;
            a_yout[21] = -3.250000_f32;
            a_yout[22] = 1.250000_f32;
            a_yout[23] = 1.000000_f32;
            a_yout[24] = 3.500000_f32;
            a_yout[25] = -1.500000_f32;
            a_yout[26] = 0.500000_f32;
            a_yout[27] = -2.000000_f32;
            a_yout[28] = -3.750000_f32;
            a_yout[29] = -3.500000_f32;
            a_yout[30] = 1.000000_f32;
            a_yout[31] = 0.500000_f32;
            let mut a_yprime: Vec<f32> = vec![0.0f32; 2048];
            a_yprime[0] = -2.500000_f32;
            a_yprime[1] = 3.000000_f32;
            a_yprime[2] = 0.500000_f32;
            a_yprime[3] = -1.750000_f32;
            a_yprime[4] = -1.250000_f32;
            a_yprime[5] = 0.750000_f32;
            a_yprime[6] = 0.500000_f32;
            a_yprime[7] = 1.000000_f32;
            a_yprime[8] = 1.000000_f32;
            a_yprime[9] = -2.250000_f32;
            a_yprime[10] = 1.750000_f32;
            a_yprime[11] = -3.750000_f32;
            a_yprime[12] = -3.750000_f32;
            a_yprime[13] = 0.500000_f32;
            a_yprime[14] = -2.000000_f32;
            a_yprime[15] = 1.250000_f32;
            a_yprime[16] = -3.750000_f32;
            a_yprime[17] = -1.000000_f32;
            a_yprime[18] = -1.250000_f32;
            a_yprime[19] = -3.000000_f32;
            a_yprime[20] = -2.250000_f32;
            a_yprime[21] = -2.000000_f32;
            a_yprime[22] = -0.250000_f32;
            a_yprime[23] = 2.250000_f32;
            a_yprime[24] = 2.750000_f32;
            a_yprime[25] = 0.750000_f32;
            a_yprime[26] = -1.250000_f32;
            a_yprime[27] = -3.500000_f32;
            a_yprime[28] = -0.500000_f32;
            a_yprime[29] = -3.000000_f32;
            a_yprime[30] = 2.250000_f32;
            a_yprime[31] = -1.000000_f32;
            let mut a_nxy: i32 = 4i32;
            let mut a_nwot: i32 = 4i32;
            alg14(&a_xdata, &a_ydata, a_ndata, &a_xin, &mut a_yout, &mut a_yprime, a_nxy, a_nwot);
            out.push_str(&format!("CASE {:2}\n", 1));
            for (idx0, &val) in a_yout.iter().enumerate() {
                if val == 0.0_f32 { continue; }
                out.push_str(&format!("    YOUT({:4})={:08X}\n", idx0 + 1, val.to_bits()));
            }
            for (idx0, &val) in a_yprime.iter().enumerate() {
                if val == 0.0_f32 { continue; }
                out.push_str(&format!("  YPRIME({:4})={:08X}\n", idx0 + 1, val.to_bits()));
            }
        }
        // ---- CASE 2 ----
        {
            let mut a_xdata: Vec<f32> = vec![0.0f32; 2048];
            a_xdata[0] = 0.000000_f32;
            a_xdata[1] = 0.000000_f32;
            a_xdata[2] = 0.000000_f32;
            a_xdata[3] = 2.000000_f32;
            a_xdata[4] = 0.750000_f32;
            a_xdata[5] = 3.000000_f32;
            a_xdata[6] = -0.500000_f32;
            a_xdata[7] = -1.000000_f32;
            a_xdata[8] = 3.500000_f32;
            a_xdata[9] = 1.750000_f32;
            a_xdata[10] = -3.250000_f32;
            a_xdata[11] = 2.000000_f32;
            a_xdata[12] = -2.000000_f32;
            a_xdata[13] = 3.500000_f32;
            a_xdata[14] = 1.750000_f32;
            a_xdata[15] = 2.750000_f32;
            a_xdata[16] = 0.750000_f32;
            a_xdata[17] = -2.250000_f32;
            a_xdata[18] = 0.000000_f32;
            a_xdata[19] = -3.250000_f32;
            a_xdata[20] = -2.500000_f32;
            a_xdata[21] = 2.750000_f32;
            a_xdata[22] = 1.000000_f32;
            a_xdata[23] = -2.000000_f32;
            a_xdata[24] = 0.500000_f32;
            a_xdata[25] = 0.750000_f32;
            a_xdata[26] = 2.000000_f32;
            a_xdata[27] = -0.500000_f32;
            a_xdata[28] = -2.500000_f32;
            a_xdata[29] = 3.000000_f32;
            a_xdata[30] = -1.750000_f32;
            a_xdata[31] = -2.500000_f32;
            let mut a_ydata: Vec<f32> = vec![0.0f32; 2048];
            a_ydata[0] = 0.000000_f32;
            a_ydata[1] = 0.000000_f32;
            a_ydata[2] = 0.000000_f32;
            a_ydata[3] = 0.250000_f32;
            a_ydata[4] = 2.750000_f32;
            a_ydata[5] = -2.750000_f32;
            a_ydata[6] = 3.250000_f32;
            a_ydata[7] = 3.250000_f32;
            a_ydata[8] = -1.250000_f32;
            a_ydata[9] = 3.500000_f32;
            a_ydata[10] = 2.250000_f32;
            a_ydata[11] = -1.000000_f32;
            a_ydata[12] = 0.000000_f32;
            a_ydata[13] = -0.250000_f32;
            a_ydata[14] = -2.500000_f32;
            a_ydata[15] = 1.250000_f32;
            a_ydata[16] = -3.000000_f32;
            a_ydata[17] = 1.750000_f32;
            a_ydata[18] = 2.500000_f32;
            a_ydata[19] = 3.750000_f32;
            a_ydata[20] = 1.250000_f32;
            a_ydata[21] = 0.750000_f32;
            a_ydata[22] = 2.500000_f32;
            a_ydata[23] = 2.000000_f32;
            a_ydata[24] = 1.500000_f32;
            a_ydata[25] = -2.750000_f32;
            a_ydata[26] = 1.750000_f32;
            a_ydata[27] = 1.250000_f32;
            a_ydata[28] = 0.500000_f32;
            a_ydata[29] = -0.500000_f32;
            a_ydata[30] = -3.750000_f32;
            a_ydata[31] = 2.000000_f32;
            let mut a_ndata: i32 = 3i32;
            let mut a_xin: Vec<f32> = vec![0.0f32; 2048];
            a_xin[0] = 0.000000_f32;
            a_xin[1] = 0.000000_f32;
            a_xin[2] = 0.000000_f32;
            a_xin[3] = 0.250000_f32;
            a_xin[4] = 0.500000_f32;
            a_xin[5] = -3.000000_f32;
            a_xin[6] = 1.000000_f32;
            a_xin[7] = 0.250000_f32;
            a_xin[8] = -0.750000_f32;
            a_xin[9] = 0.500000_f32;
            a_xin[10] = 0.250000_f32;
            a_xin[11] = -0.250000_f32;
            a_xin[12] = 1.000000_f32;
            a_xin[13] = 2.500000_f32;
            a_xin[14] = -1.500000_f32;
            a_xin[15] = 1.750000_f32;
            a_xin[16] = -2.500000_f32;
            a_xin[17] = -3.000000_f32;
            a_xin[18] = -0.500000_f32;
            a_xin[19] = -1.750000_f32;
            a_xin[20] = 3.500000_f32;
            a_xin[21] = -0.750000_f32;
            a_xin[22] = 2.750000_f32;
            a_xin[23] = -1.000000_f32;
            a_xin[24] = -3.750000_f32;
            a_xin[25] = -2.000000_f32;
            a_xin[26] = 3.750000_f32;
            a_xin[27] = 1.000000_f32;
            a_xin[28] = 0.500000_f32;
            a_xin[29] = 3.500000_f32;
            a_xin[30] = 1.500000_f32;
            a_xin[31] = 1.750000_f32;
            let mut a_yout: Vec<f32> = vec![0.0f32; 2048];
            a_yout[0] = 0.000000_f32;
            a_yout[1] = 0.000000_f32;
            a_yout[2] = 0.000000_f32;
            a_yout[3] = -2.250000_f32;
            a_yout[4] = -0.750000_f32;
            a_yout[5] = 0.250000_f32;
            a_yout[6] = 3.000000_f32;
            a_yout[7] = -3.750000_f32;
            a_yout[8] = 0.750000_f32;
            a_yout[9] = 3.500000_f32;
            a_yout[10] = -3.500000_f32;
            a_yout[11] = -0.250000_f32;
            a_yout[12] = 2.000000_f32;
            a_yout[13] = -3.000000_f32;
            a_yout[14] = 0.250000_f32;
            a_yout[15] = 1.000000_f32;
            a_yout[16] = -3.000000_f32;
            a_yout[17] = -3.250000_f32;
            a_yout[18] = 3.500000_f32;
            a_yout[19] = -0.250000_f32;
            a_yout[20] = 1.750000_f32;
            a_yout[21] = 2.500000_f32;
            a_yout[22] = -1.750000_f32;
            a_yout[23] = 3.750000_f32;
            a_yout[24] = 3.250000_f32;
            a_yout[25] = 3.250000_f32;
            a_yout[26] = 0.250000_f32;
            a_yout[27] = 2.000000_f32;
            a_yout[28] = 2.000000_f32;
            a_yout[29] = 0.750000_f32;
            a_yout[30] = 2.250000_f32;
            a_yout[31] = -3.250000_f32;
            let mut a_yprime: Vec<f32> = vec![0.0f32; 2048];
            a_yprime[0] = 0.000000_f32;
            a_yprime[1] = 0.000000_f32;
            a_yprime[2] = 0.000000_f32;
            a_yprime[3] = -0.750000_f32;
            a_yprime[4] = 0.250000_f32;
            a_yprime[5] = 3.000000_f32;
            a_yprime[6] = 2.500000_f32;
            a_yprime[7] = 3.250000_f32;
            a_yprime[8] = 0.750000_f32;
            a_yprime[9] = -2.000000_f32;
            a_yprime[10] = 3.250000_f32;
            a_yprime[11] = -0.500000_f32;
            a_yprime[12] = 3.250000_f32;
            a_yprime[13] = -3.000000_f32;
            a_yprime[14] = 1.500000_f32;
            a_yprime[15] = 3.250000_f32;
            a_yprime[16] = -0.250000_f32;
            a_yprime[17] = -0.500000_f32;
            a_yprime[18] = 1.750000_f32;
            a_yprime[19] = 2.500000_f32;
            a_yprime[20] = 1.250000_f32;
            a_yprime[21] = 3.500000_f32;
            a_yprime[22] = -3.250000_f32;
            a_yprime[23] = 2.750000_f32;
            a_yprime[24] = -1.500000_f32;
            a_yprime[25] = -0.500000_f32;
            a_yprime[26] = 1.500000_f32;
            a_yprime[27] = -3.250000_f32;
            a_yprime[28] = 0.000000_f32;
            a_yprime[29] = -0.250000_f32;
            a_yprime[30] = 3.000000_f32;
            a_yprime[31] = -0.750000_f32;
            let mut a_nxy: i32 = 3i32;
            let mut a_nwot: i32 = 1i32;
            alg14(&a_xdata, &a_ydata, a_ndata, &a_xin, &mut a_yout, &mut a_yprime, a_nxy, a_nwot);
            out.push_str(&format!("CASE {:2}\n", 2));
            for (idx0, &val) in a_yout.iter().enumerate() {
                if val == 0.0_f32 { continue; }
                out.push_str(&format!("    YOUT({:4})={:08X}\n", idx0 + 1, val.to_bits()));
            }
            for (idx0, &val) in a_yprime.iter().enumerate() {
                if val == 0.0_f32 { continue; }
                out.push_str(&format!("  YPRIME({:4})={:08X}\n", idx0 + 1, val.to_bits()));
            }
        }
        // ---- CASE 3 ----
        {
            let mut a_xdata: Vec<f32> = vec![0.0f32; 2048];
            a_xdata[0] = 2.000000_f32;
            a_xdata[1] = 0.750000_f32;
            a_xdata[2] = 1.750000_f32;
            a_xdata[3] = -1.250000_f32;
            a_xdata[4] = -0.750000_f32;
            a_xdata[5] = 3.250000_f32;
            a_xdata[6] = 0.750000_f32;
            a_xdata[7] = -1.250000_f32;
            a_xdata[8] = 1.000000_f32;
            a_xdata[9] = 3.000000_f32;
            a_xdata[10] = -3.000000_f32;
            a_xdata[11] = -3.750000_f32;
            a_xdata[12] = -2.250000_f32;
            a_xdata[13] = 3.000000_f32;
            a_xdata[14] = -2.750000_f32;
            a_xdata[15] = -0.500000_f32;
            a_xdata[16] = 2.000000_f32;
            a_xdata[17] = -0.500000_f32;
            a_xdata[18] = -1.750000_f32;
            a_xdata[19] = 0.750000_f32;
            a_xdata[20] = -1.000000_f32;
            a_xdata[21] = -1.250000_f32;
            a_xdata[22] = 1.750000_f32;
            a_xdata[23] = -2.500000_f32;
            a_xdata[24] = -2.750000_f32;
            a_xdata[25] = 1.500000_f32;
            a_xdata[26] = -1.500000_f32;
            a_xdata[27] = -2.500000_f32;
            a_xdata[28] = -1.250000_f32;
            a_xdata[29] = -1.250000_f32;
            a_xdata[30] = -1.000000_f32;
            a_xdata[31] = 2.000000_f32;
            let mut a_ydata: Vec<f32> = vec![0.0f32; 2048];
            a_ydata[0] = 3.500000_f32;
            a_ydata[1] = 0.250000_f32;
            a_ydata[2] = -1.000000_f32;
            a_ydata[3] = -3.750000_f32;
            a_ydata[4] = -2.250000_f32;
            a_ydata[5] = 0.750000_f32;
            a_ydata[6] = 3.750000_f32;
            a_ydata[7] = 2.750000_f32;
            a_ydata[8] = -2.750000_f32;
            a_ydata[9] = 3.000000_f32;
            a_ydata[10] = 2.750000_f32;
            a_ydata[11] = 3.750000_f32;
            a_ydata[12] = -3.000000_f32;
            a_ydata[13] = 2.500000_f32;
            a_ydata[14] = 1.750000_f32;
            a_ydata[15] = -0.750000_f32;
            a_ydata[16] = -1.500000_f32;
            a_ydata[17] = -0.500000_f32;
            a_ydata[18] = 0.750000_f32;
            a_ydata[19] = -3.500000_f32;
            a_ydata[20] = -3.500000_f32;
            a_ydata[21] = 1.000000_f32;
            a_ydata[22] = 1.000000_f32;
            a_ydata[23] = 2.750000_f32;
            a_ydata[24] = 1.000000_f32;
            a_ydata[25] = 0.750000_f32;
            a_ydata[26] = -0.500000_f32;
            a_ydata[27] = 3.000000_f32;
            a_ydata[28] = 1.250000_f32;
            a_ydata[29] = 0.500000_f32;
            a_ydata[30] = 1.750000_f32;
            a_ydata[31] = 0.250000_f32;
            let mut a_ndata: i32 = 6i32;
            let mut a_xin: Vec<f32> = vec![0.0f32; 2048];
            a_xin[0] = 1.250000_f32;
            a_xin[1] = 2.000000_f32;
            a_xin[2] = 1.250000_f32;
            a_xin[3] = 3.750000_f32;
            a_xin[4] = 2.000000_f32;
            a_xin[5] = -3.000000_f32;
            a_xin[6] = -1.500000_f32;
            a_xin[7] = -2.750000_f32;
            a_xin[8] = -2.500000_f32;
            a_xin[9] = 1.000000_f32;
            a_xin[10] = -2.750000_f32;
            a_xin[11] = 3.750000_f32;
            a_xin[12] = -0.250000_f32;
            a_xin[13] = -1.500000_f32;
            a_xin[14] = 2.750000_f32;
            a_xin[15] = 3.000000_f32;
            a_xin[16] = 1.250000_f32;
            a_xin[17] = 2.500000_f32;
            a_xin[18] = 0.750000_f32;
            a_xin[19] = -0.750000_f32;
            a_xin[20] = 2.750000_f32;
            a_xin[21] = 3.000000_f32;
            a_xin[22] = -2.500000_f32;
            a_xin[23] = -2.000000_f32;
            a_xin[24] = 0.250000_f32;
            a_xin[25] = -0.250000_f32;
            a_xin[26] = 1.500000_f32;
            a_xin[27] = 0.500000_f32;
            a_xin[28] = -2.250000_f32;
            a_xin[29] = 0.500000_f32;
            a_xin[30] = -3.750000_f32;
            a_xin[31] = -1.750000_f32;
            let mut a_yout: Vec<f32> = vec![0.0f32; 2048];
            a_yout[0] = 2.500000_f32;
            a_yout[1] = -0.500000_f32;
            a_yout[2] = -2.750000_f32;
            a_yout[3] = -2.000000_f32;
            a_yout[4] = 3.500000_f32;
            a_yout[5] = -1.000000_f32;
            a_yout[6] = 2.500000_f32;
            a_yout[7] = 3.500000_f32;
            a_yout[8] = 3.500000_f32;
            a_yout[9] = 1.250000_f32;
            a_yout[10] = 1.250000_f32;
            a_yout[11] = 1.000000_f32;
            a_yout[12] = -3.250000_f32;
            a_yout[13] = -1.750000_f32;
            a_yout[14] = -1.500000_f32;
            a_yout[15] = -2.250000_f32;
            a_yout[16] = -1.250000_f32;
            a_yout[17] = 3.250000_f32;
            a_yout[18] = -0.500000_f32;
            a_yout[19] = 0.750000_f32;
            a_yout[20] = -0.750000_f32;
            a_yout[21] = 1.250000_f32;
            a_yout[22] = 1.000000_f32;
            a_yout[23] = -3.750000_f32;
            a_yout[24] = 1.750000_f32;
            a_yout[25] = -1.250000_f32;
            a_yout[26] = -1.000000_f32;
            a_yout[27] = -1.750000_f32;
            a_yout[28] = 0.750000_f32;
            a_yout[29] = -3.500000_f32;
            a_yout[30] = 3.750000_f32;
            a_yout[31] = -1.000000_f32;
            let mut a_yprime: Vec<f32> = vec![0.0f32; 2048];
            a_yprime[0] = 2.000000_f32;
            a_yprime[1] = -1.250000_f32;
            a_yprime[2] = 3.000000_f32;
            a_yprime[3] = -1.000000_f32;
            a_yprime[4] = -1.250000_f32;
            a_yprime[5] = 1.500000_f32;
            a_yprime[6] = -2.000000_f32;
            a_yprime[7] = 1.250000_f32;
            a_yprime[8] = -2.250000_f32;
            a_yprime[9] = 0.750000_f32;
            a_yprime[10] = -3.000000_f32;
            a_yprime[11] = -2.500000_f32;
            a_yprime[12] = 2.500000_f32;
            a_yprime[13] = 1.500000_f32;
            a_yprime[14] = -3.000000_f32;
            a_yprime[15] = 3.500000_f32;
            a_yprime[16] = -2.250000_f32;
            a_yprime[17] = -3.000000_f32;
            a_yprime[18] = -2.500000_f32;
            a_yprime[19] = 3.000000_f32;
            a_yprime[20] = -1.000000_f32;
            a_yprime[21] = -1.000000_f32;
            a_yprime[22] = -2.750000_f32;
            a_yprime[23] = -1.500000_f32;
            a_yprime[24] = 0.500000_f32;
            a_yprime[25] = -2.000000_f32;
            a_yprime[26] = 0.250000_f32;
            a_yprime[27] = -0.750000_f32;
            a_yprime[28] = 0.750000_f32;
            a_yprime[29] = -2.750000_f32;
            a_yprime[30] = -0.500000_f32;
            a_yprime[31] = 0.500000_f32;
            let mut a_nxy: i32 = 6i32;
            let mut a_nwot: i32 = 5i32;
            alg14(&a_xdata, &a_ydata, a_ndata, &a_xin, &mut a_yout, &mut a_yprime, a_nxy, a_nwot);
            out.push_str(&format!("CASE {:2}\n", 3));
            for (idx0, &val) in a_yout.iter().enumerate() {
                if val == 0.0_f32 { continue; }
                out.push_str(&format!("    YOUT({:4})={:08X}\n", idx0 + 1, val.to_bits()));
            }
            for (idx0, &val) in a_yprime.iter().enumerate() {
                if val == 0.0_f32 { continue; }
                out.push_str(&format!("  YPRIME({:4})={:08X}\n", idx0 + 1, val.to_bits()));
            }
        }
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/alg14.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
