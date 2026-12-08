//! Port of `vendor/nastran95/mis/alg15.f` (`SUBROUTINE ALG15`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

#[allow(unused_mut, unused_variables, unused_assignments, clippy::all)]
/// Port of Fortran `SUBROUTINE ALG15`.
pub fn alg15(xdata: &[f32], ydata: &[f32], ndata: i32, xin: &[f32], yout: &mut [f32], nxy: i32, ntype: i32) {
    let mut a: [f32; 21] = [0.0f32; 21];
    let mut b: [f32; 21] = [0.0f32; 21];
    let mut d: [f32; 21] = [0.0f32; 21];
    let mut dx: f32 = 0.0f32;
    let mut i: i32 = 0i32;
    let mut ii: i32 = 0i32;
    let mut j: i32 = 0i32;
    let mut jp: i32 = 0i32;
    let mut kp: i32 = 0i32;
    let mut m: [f32; 21] = [0.0f32; 21];
    let mut n: i32 = 0i32;
    let mut yprime: f32 = 0.0f32;
    let mut __label: i32 = 0;
    'dispatch: loop {
        match __label {
            0 => {
                if etch_f77_rt::arith_cmp(ndata-1) <= 0 {
                    __label = 10;
                } else {
                    __label = 30;
                }
                continue 'dispatch;
            }
            10 => {
                i = 1;
                let __do_end_9 = nxy;
                let __do_step_9 = 1;
                while (__do_step_9 > 0 && i <= __do_end_9) || (__do_step_9 < 0 && i >= __do_end_9) {
                    yout[etch_f77_rt::f_idx(i)] = ydata[etch_f77_rt::f_idx(1)];
                    i += __do_step_9;
                }
                return;
            }
            30 => {
                if etch_f77_rt::arith_cmp(ndata-2) <= 0 {
                    __label = 50;
                } else {
                    __label = 40;
                }
                continue 'dispatch;
            }
            40 => {
                if etch_f77_rt::arith_cmp(ntype) <= 0 {
                    __label = 180;
                } else {
                    __label = 50;
                }
                continue 'dispatch;
            }
            50 => {
                j = 1;
                i = 1;
                __label = 60;
            }
            60 => {
                if etch_f77_rt::arith_cmp(xin[etch_f77_rt::f_idx(i)]-xdata[etch_f77_rt::f_idx(2)]) <= 0 {
                    __label = 130;
                } else {
                    __label = 70;
                }
                continue 'dispatch;
            }
            70 => {
                if etch_f77_rt::arith_cmp(xin[etch_f77_rt::f_idx(i)]-xdata[etch_f77_rt::f_idx(ndata-1)]) < 0 {
                    __label = 80;
                } else {
                    __label = 140;
                }
                continue 'dispatch;
            }
            80 => {
                match etch_f77_rt::arith_cmp(xin[etch_f77_rt::f_idx(i)]-xdata[etch_f77_rt::f_idx(j)]) {
                    -1 => { __label = 100; }
                    0 => { __label = 120; }
                    _ => { __label = 90; }
                }
                continue 'dispatch;
            }
            90 => {
                if etch_f77_rt::arith_cmp(xin[etch_f77_rt::f_idx(i)]-xdata[etch_f77_rt::f_idx(j+1)]) <= 0 {
                    __label = 120;
                } else {
                    __label = 100;
                }
                continue 'dispatch;
            }
            100 => {
                j = j+1;
                if etch_f77_rt::arith_cmp(j-ndata) < 0 {
                    __label = 80;
                } else {
                    __label = 110;
                }
                continue 'dispatch;
            }
            110 => {
                j = 1;
                __label = 80;
                continue 'dispatch;
            }
            120 => {
                yout[etch_f77_rt::f_idx(i)] = ydata[etch_f77_rt::f_idx(j)]+(ydata[etch_f77_rt::f_idx(j+1)]-ydata[etch_f77_rt::f_idx(j)])/(xdata[etch_f77_rt::f_idx(j+1)]-xdata[etch_f77_rt::f_idx(j)])*(xin[etch_f77_rt::f_idx(i)]-xdata[etch_f77_rt::f_idx(j)]);
                __label = 150;
                continue 'dispatch;
            }
            130 => {
                yout[etch_f77_rt::f_idx(i)] = ydata[etch_f77_rt::f_idx(1)]+(ydata[etch_f77_rt::f_idx(2)]-ydata[etch_f77_rt::f_idx(1)])/(xdata[etch_f77_rt::f_idx(2)]-xdata[etch_f77_rt::f_idx(1)])*(xin[etch_f77_rt::f_idx(i)]-xdata[etch_f77_rt::f_idx(1)]);
                __label = 150;
                continue 'dispatch;
            }
            140 => {
                yout[etch_f77_rt::f_idx(i)] = ydata[etch_f77_rt::f_idx(ndata-1)]+(ydata[etch_f77_rt::f_idx(ndata)]-ydata[etch_f77_rt::f_idx(ndata-1)])/(xdata[etch_f77_rt::f_idx(ndata)]-xdata[etch_f77_rt::f_idx(ndata-1)])*(xin[etch_f77_rt::f_idx(i)]-xdata[etch_f77_rt::f_idx(ndata-1)]);
                __label = 150;
            }
            150 => {
                if etch_f77_rt::arith_cmp(i-nxy) < 0 {
                    __label = 160;
                } else {
                    __label = 170;
                }
                continue 'dispatch;
            }
            160 => {
                i = i+1;
                __label = 60;
                continue 'dispatch;
            }
            170 => {
                return;
            }
            180 => {
                a[etch_f77_rt::f_idx(1)] = 1.0_f32;
                b[etch_f77_rt::f_idx(1)] = 0.0_f32;
                d[etch_f77_rt::f_idx(1)] = 0.0_f32;
                n = ndata-1;
                i = 2;
                let __do_end_40 = n;
                let __do_step_40 = 1;
                while (__do_step_40 > 0 && i <= __do_end_40) || (__do_step_40 < 0 && i >= __do_end_40) {
                    a[etch_f77_rt::f_idx(i)] = (xdata[etch_f77_rt::f_idx(i+1)]-xdata[etch_f77_rt::f_idx(i-1)])/3.0_f32-(xdata[etch_f77_rt::f_idx(i)]-xdata[etch_f77_rt::f_idx(i-1)])*b[etch_f77_rt::f_idx(i-1)]/(6.0_f32*a[etch_f77_rt::f_idx(i-1)]);
                    b[etch_f77_rt::f_idx(i)] = (xdata[etch_f77_rt::f_idx(i+1)]-xdata[etch_f77_rt::f_idx(i)])/6.0_f32;
                    d[etch_f77_rt::f_idx(i)] = (ydata[etch_f77_rt::f_idx(i+1)]-ydata[etch_f77_rt::f_idx(i)])/(xdata[etch_f77_rt::f_idx(i+1)]-xdata[etch_f77_rt::f_idx(i)])-(ydata[etch_f77_rt::f_idx(i)]-ydata[etch_f77_rt::f_idx(i-1)])/(xdata[etch_f77_rt::f_idx(i)]-xdata[etch_f77_rt::f_idx(i-1)])-(xdata[etch_f77_rt::f_idx(i)]-xdata[etch_f77_rt::f_idx(i-1)])*d[etch_f77_rt::f_idx(i-1)]/6.0_f32/a[etch_f77_rt::f_idx(i-1)];
                    i += __do_step_40;
                }
                m[etch_f77_rt::f_idx(ndata)] = 0.0_f32;
                ii = 2;
                let __do_end_47 = n;
                let __do_step_47 = 1;
                while (__do_step_47 > 0 && ii <= __do_end_47) || (__do_step_47 < 0 && ii >= __do_end_47) {
                    i = ndata+1-ii;
                    m[etch_f77_rt::f_idx(i)] = (d[etch_f77_rt::f_idx(i)]-b[etch_f77_rt::f_idx(i)]*m[etch_f77_rt::f_idx(i+1)])/a[etch_f77_rt::f_idx(i)];
                    ii += __do_step_47;
                }
                m[etch_f77_rt::f_idx(1)] = 0.0_f32;
                j = 1;
                i = 1;
                __label = 210;
            }
            210 => {
                match etch_f77_rt::arith_cmp(xin[etch_f77_rt::f_idx(i)]-xdata[etch_f77_rt::f_idx(1)]) {
                    -1 => { __label = 230; }
                    0 => { __label = 260; }
                    _ => { __label = 220; }
                }
                continue 'dispatch;
            }
            220 => {
                match etch_f77_rt::arith_cmp(xin[etch_f77_rt::f_idx(i)]-xdata[etch_f77_rt::f_idx(ndata)]) {
                    -1 => { __label = 280; }
                    0 => { __label = 270; }
                    _ => { __label = 240; }
                }
                continue 'dispatch;
            }
            230 => {
                jp = 1;
                kp = 2;
                __label = 250;
                continue 'dispatch;
            }
            240 => {
                jp = ndata;
                kp = ndata-1;
                __label = 250;
            }
            250 => {
                yprime = (ydata[etch_f77_rt::f_idx(kp)]-ydata[etch_f77_rt::f_idx(jp)])/(xdata[etch_f77_rt::f_idx(kp)]-xdata[etch_f77_rt::f_idx(jp)])-m[etch_f77_rt::f_idx(kp)]/6.0_f32*(xdata[etch_f77_rt::f_idx(kp)]-xdata[etch_f77_rt::f_idx(jp)]);
                yout[etch_f77_rt::f_idx(i)] = ydata[etch_f77_rt::f_idx(jp)]+(xin[etch_f77_rt::f_idx(i)]-xdata[etch_f77_rt::f_idx(jp)])*yprime;
                __label = 350;
                continue 'dispatch;
            }
            260 => {
                yout[etch_f77_rt::f_idx(i)] = ydata[etch_f77_rt::f_idx(1)];
                __label = 350;
                continue 'dispatch;
            }
            270 => {
                yout[etch_f77_rt::f_idx(i)] = ydata[etch_f77_rt::f_idx(ndata)];
                __label = 350;
                continue 'dispatch;
            }
            280 => {
                match etch_f77_rt::arith_cmp(xin[etch_f77_rt::f_idx(i)]-xdata[etch_f77_rt::f_idx(j)]) {
                    -1 => { __label = 300; }
                    0 => { __label = 320; }
                    _ => { __label = 290; }
                }
                continue 'dispatch;
            }
            290 => {
                match etch_f77_rt::arith_cmp(xin[etch_f77_rt::f_idx(i)]-xdata[etch_f77_rt::f_idx(j+1)]) {
                    -1 => { __label = 340; }
                    0 => { __label = 330; }
                    _ => { __label = 300; }
                }
                continue 'dispatch;
            }
            300 => {
                j = j+1;
                if etch_f77_rt::arith_cmp(j-ndata) < 0 {
                    __label = 280;
                } else {
                    __label = 310;
                }
                continue 'dispatch;
            }
            310 => {
                j = 1;
                __label = 280;
                continue 'dispatch;
            }
            320 => {
                yout[etch_f77_rt::f_idx(i)] = ydata[etch_f77_rt::f_idx(j)];
                __label = 350;
                continue 'dispatch;
            }
            330 => {
                yout[etch_f77_rt::f_idx(i)] = ydata[etch_f77_rt::f_idx(j+1)];
                __label = 350;
                continue 'dispatch;
            }
            340 => {
                dx = xdata[etch_f77_rt::f_idx(j+1)]-xdata[etch_f77_rt::f_idx(j)];
                yout[etch_f77_rt::f_idx(i)] = m[etch_f77_rt::f_idx(j)]/(6.0_f32*dx)*((xdata[etch_f77_rt::f_idx(j+1)]-xin[etch_f77_rt::f_idx(i)])).powi(3)+m[etch_f77_rt::f_idx(j+1)]/(6.0_f32*dx)*((xin[etch_f77_rt::f_idx(i)]-xdata[etch_f77_rt::f_idx(j)])).powi(3)+(xdata[etch_f77_rt::f_idx(j+1)]-xin[etch_f77_rt::f_idx(i)])*(ydata[etch_f77_rt::f_idx(j)]/dx-m[etch_f77_rt::f_idx(j)]/6.0_f32*dx)+(xin[etch_f77_rt::f_idx(i)]-xdata[etch_f77_rt::f_idx(j)])*(ydata[etch_f77_rt::f_idx(j+1)]/dx-m[etch_f77_rt::f_idx(j+1)]/6.0_f32*dx);
                __label = 350;
            }
            350 => {
                if etch_f77_rt::arith_cmp(i-nxy) < 0 {
                    __label = 360;
                } else {
                    __label = 370;
                }
                continue 'dispatch;
            }
            360 => {
                i = i+1;
                __label = 210;
                continue 'dispatch;
            }
            370 => {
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
    fn alg15_matches_gfortran_oracle_bit_exact() {
        let mut out = String::new();
        // ---- CASE 1 ----
        {
            let mut a_xdata: Vec<f32> = vec![0.0f32; 2048];
            a_xdata[0] = 1.250000_f32;
            a_xdata[1] = 0.750000_f32;
            a_xdata[2] = 0.500000_f32;
            a_xdata[3] = 3.500000_f32;
            a_xdata[4] = 3.250000_f32;
            a_xdata[5] = 1.250000_f32;
            a_xdata[6] = 1.250000_f32;
            a_xdata[7] = -1.500000_f32;
            a_xdata[8] = -0.500000_f32;
            a_xdata[9] = 1.000000_f32;
            a_xdata[10] = -1.250000_f32;
            a_xdata[11] = 3.250000_f32;
            a_xdata[12] = 1.250000_f32;
            a_xdata[13] = 1.500000_f32;
            a_xdata[14] = 1.250000_f32;
            a_xdata[15] = 3.250000_f32;
            a_xdata[16] = -3.500000_f32;
            a_xdata[17] = 0.750000_f32;
            a_xdata[18] = 0.500000_f32;
            a_xdata[19] = -0.250000_f32;
            a_xdata[20] = 3.500000_f32;
            a_xdata[21] = 2.250000_f32;
            a_xdata[22] = -1.750000_f32;
            a_xdata[23] = 2.000000_f32;
            a_xdata[24] = -1.250000_f32;
            a_xdata[25] = -3.250000_f32;
            a_xdata[26] = -2.250000_f32;
            a_xdata[27] = 3.250000_f32;
            a_xdata[28] = -2.000000_f32;
            a_xdata[29] = -3.000000_f32;
            a_xdata[30] = -1.250000_f32;
            a_xdata[31] = 1.250000_f32;
            let mut a_ydata: Vec<f32> = vec![0.0f32; 2048];
            a_ydata[0] = 1.500000_f32;
            a_ydata[1] = 3.750000_f32;
            a_ydata[2] = -3.000000_f32;
            a_ydata[3] = 3.000000_f32;
            a_ydata[4] = 0.750000_f32;
            a_ydata[5] = -3.250000_f32;
            a_ydata[6] = -1.750000_f32;
            a_ydata[7] = -3.750000_f32;
            a_ydata[8] = -1.500000_f32;
            a_ydata[9] = -1.250000_f32;
            a_ydata[10] = -3.250000_f32;
            a_ydata[11] = -3.500000_f32;
            a_ydata[12] = -0.500000_f32;
            a_ydata[13] = -0.500000_f32;
            a_ydata[14] = 3.000000_f32;
            a_ydata[15] = 3.000000_f32;
            a_ydata[16] = 3.500000_f32;
            a_ydata[17] = -2.250000_f32;
            a_ydata[18] = 2.500000_f32;
            a_ydata[19] = -0.500000_f32;
            a_ydata[20] = -0.750000_f32;
            a_ydata[21] = -1.750000_f32;
            a_ydata[22] = 0.250000_f32;
            a_ydata[23] = -2.750000_f32;
            a_ydata[24] = -3.750000_f32;
            a_ydata[25] = -1.000000_f32;
            a_ydata[26] = -3.500000_f32;
            a_ydata[27] = 0.750000_f32;
            a_ydata[28] = -0.250000_f32;
            a_ydata[29] = 2.000000_f32;
            a_ydata[30] = 2.250000_f32;
            a_ydata[31] = 3.500000_f32;
            let mut a_ndata: i32 = 4i32;
            let mut a_xin: Vec<f32> = vec![0.0f32; 2048];
            a_xin[0] = -1.000000_f32;
            a_xin[1] = 0.250000_f32;
            a_xin[2] = 3.000000_f32;
            a_xin[3] = 1.500000_f32;
            a_xin[4] = 3.500000_f32;
            a_xin[5] = 0.750000_f32;
            a_xin[6] = -2.250000_f32;
            a_xin[7] = 0.750000_f32;
            a_xin[8] = -1.250000_f32;
            a_xin[9] = 2.250000_f32;
            a_xin[10] = -2.000000_f32;
            a_xin[11] = 2.000000_f32;
            a_xin[12] = -0.750000_f32;
            a_xin[13] = -0.250000_f32;
            a_xin[14] = -3.750000_f32;
            a_xin[15] = -3.000000_f32;
            a_xin[16] = -1.500000_f32;
            a_xin[17] = 3.250000_f32;
            a_xin[18] = 1.500000_f32;
            a_xin[19] = -1.750000_f32;
            a_xin[20] = 3.000000_f32;
            a_xin[21] = 3.750000_f32;
            a_xin[22] = -2.250000_f32;
            a_xin[23] = 3.750000_f32;
            a_xin[24] = 3.750000_f32;
            a_xin[25] = 1.250000_f32;
            a_xin[26] = 2.750000_f32;
            a_xin[27] = 3.000000_f32;
            a_xin[28] = 0.750000_f32;
            a_xin[29] = -2.750000_f32;
            a_xin[30] = 1.500000_f32;
            a_xin[31] = 3.250000_f32;
            let mut a_yout: Vec<f32> = vec![0.0f32; 2048];
            a_yout[0] = 1.250000_f32;
            a_yout[1] = 3.750000_f32;
            a_yout[2] = -2.750000_f32;
            a_yout[3] = 0.750000_f32;
            a_yout[4] = 2.500000_f32;
            a_yout[5] = 0.750000_f32;
            a_yout[6] = 1.750000_f32;
            a_yout[7] = 1.250000_f32;
            a_yout[8] = -0.750000_f32;
            a_yout[9] = 1.500000_f32;
            a_yout[10] = -2.000000_f32;
            a_yout[11] = 1.500000_f32;
            a_yout[12] = 3.000000_f32;
            a_yout[13] = -0.500000_f32;
            a_yout[14] = -1.000000_f32;
            a_yout[15] = -2.250000_f32;
            a_yout[16] = -2.500000_f32;
            a_yout[17] = 3.250000_f32;
            a_yout[18] = 3.000000_f32;
            a_yout[19] = 0.750000_f32;
            a_yout[20] = -2.000000_f32;
            a_yout[21] = 3.750000_f32;
            a_yout[22] = 2.250000_f32;
            a_yout[23] = -0.750000_f32;
            a_yout[24] = 2.000000_f32;
            a_yout[25] = -1.000000_f32;
            a_yout[26] = -1.500000_f32;
            a_yout[27] = -2.250000_f32;
            a_yout[28] = -2.750000_f32;
            a_yout[29] = -3.500000_f32;
            a_yout[30] = -3.000000_f32;
            a_yout[31] = 2.750000_f32;
            let mut a_nxy: i32 = 4i32;
            let mut a_ntype: i32 = 3i32;
            alg15(&a_xdata, &a_ydata, a_ndata, &a_xin, &mut a_yout, a_nxy, a_ntype);
            out.push_str(&format!("CASE {:2}\n", 1));
            for (idx0, &val) in a_yout.iter().enumerate() {
                if val == 0.0_f32 { continue; }
                out.push_str(&format!("    YOUT({:4})={:08X}\n", idx0 + 1, val.to_bits()));
            }
        }
        // ---- CASE 2 ----
        {
            let mut a_xdata: Vec<f32> = vec![0.0f32; 2048];
            a_xdata[0] = 0.000000_f32;
            a_xdata[1] = 0.000000_f32;
            a_xdata[2] = 0.000000_f32;
            a_xdata[3] = 2.250000_f32;
            a_xdata[4] = 0.000000_f32;
            a_xdata[5] = -3.000000_f32;
            a_xdata[6] = -0.500000_f32;
            a_xdata[7] = 2.000000_f32;
            a_xdata[8] = -2.250000_f32;
            a_xdata[9] = -0.250000_f32;
            a_xdata[10] = -1.250000_f32;
            a_xdata[11] = -0.500000_f32;
            a_xdata[12] = 3.000000_f32;
            a_xdata[13] = 1.750000_f32;
            a_xdata[14] = 0.500000_f32;
            a_xdata[15] = 2.500000_f32;
            a_xdata[16] = 3.000000_f32;
            a_xdata[17] = -1.000000_f32;
            a_xdata[18] = -0.500000_f32;
            a_xdata[19] = 3.750000_f32;
            a_xdata[20] = -2.000000_f32;
            a_xdata[21] = 0.000000_f32;
            a_xdata[22] = -3.500000_f32;
            a_xdata[23] = 0.000000_f32;
            a_xdata[24] = 2.000000_f32;
            a_xdata[25] = -1.000000_f32;
            a_xdata[26] = -1.500000_f32;
            a_xdata[27] = -1.250000_f32;
            a_xdata[28] = -2.000000_f32;
            a_xdata[29] = 3.500000_f32;
            a_xdata[30] = 2.000000_f32;
            a_xdata[31] = -2.750000_f32;
            let mut a_ydata: Vec<f32> = vec![0.0f32; 2048];
            a_ydata[0] = 0.000000_f32;
            a_ydata[1] = 0.000000_f32;
            a_ydata[2] = 0.000000_f32;
            a_ydata[3] = 1.000000_f32;
            a_ydata[4] = -2.000000_f32;
            a_ydata[5] = -3.750000_f32;
            a_ydata[6] = 1.000000_f32;
            a_ydata[7] = -1.500000_f32;
            a_ydata[8] = -1.000000_f32;
            a_ydata[9] = -2.750000_f32;
            a_ydata[10] = -3.250000_f32;
            a_ydata[11] = 0.000000_f32;
            a_ydata[12] = 3.750000_f32;
            a_ydata[13] = -2.750000_f32;
            a_ydata[14] = -0.750000_f32;
            a_ydata[15] = -2.000000_f32;
            a_ydata[16] = 2.000000_f32;
            a_ydata[17] = -0.500000_f32;
            a_ydata[18] = 1.250000_f32;
            a_ydata[19] = 1.750000_f32;
            a_ydata[20] = -2.250000_f32;
            a_ydata[21] = -1.000000_f32;
            a_ydata[22] = 3.250000_f32;
            a_ydata[23] = 2.750000_f32;
            a_ydata[24] = -1.750000_f32;
            a_ydata[25] = 1.250000_f32;
            a_ydata[26] = -0.750000_f32;
            a_ydata[27] = -2.000000_f32;
            a_ydata[28] = 0.500000_f32;
            a_ydata[29] = 1.250000_f32;
            a_ydata[30] = -3.250000_f32;
            a_ydata[31] = -2.250000_f32;
            let mut a_ndata: i32 = 3i32;
            let mut a_xin: Vec<f32> = vec![0.0f32; 2048];
            a_xin[0] = 0.000000_f32;
            a_xin[1] = 0.000000_f32;
            a_xin[2] = 0.000000_f32;
            a_xin[3] = -3.250000_f32;
            a_xin[4] = -2.250000_f32;
            a_xin[5] = -3.000000_f32;
            a_xin[6] = -1.000000_f32;
            a_xin[7] = 2.250000_f32;
            a_xin[8] = -1.000000_f32;
            a_xin[9] = 2.000000_f32;
            a_xin[10] = -3.000000_f32;
            a_xin[11] = -2.750000_f32;
            a_xin[12] = 2.500000_f32;
            a_xin[13] = 0.750000_f32;
            a_xin[14] = 2.500000_f32;
            a_xin[15] = -2.500000_f32;
            a_xin[16] = -3.250000_f32;
            a_xin[17] = -0.250000_f32;
            a_xin[18] = 1.750000_f32;
            a_xin[19] = 0.250000_f32;
            a_xin[20] = 2.000000_f32;
            a_xin[21] = 2.000000_f32;
            a_xin[22] = -2.500000_f32;
            a_xin[23] = -0.750000_f32;
            a_xin[24] = 1.000000_f32;
            a_xin[25] = 1.750000_f32;
            a_xin[26] = 2.500000_f32;
            a_xin[27] = 3.500000_f32;
            a_xin[28] = 2.000000_f32;
            a_xin[29] = 0.500000_f32;
            a_xin[30] = 1.000000_f32;
            a_xin[31] = -2.500000_f32;
            let mut a_yout: Vec<f32> = vec![0.0f32; 2048];
            a_yout[0] = 0.000000_f32;
            a_yout[1] = 0.000000_f32;
            a_yout[2] = 0.000000_f32;
            a_yout[3] = -0.750000_f32;
            a_yout[4] = -1.250000_f32;
            a_yout[5] = 3.000000_f32;
            a_yout[6] = -3.000000_f32;
            a_yout[7] = -0.750000_f32;
            a_yout[8] = -0.500000_f32;
            a_yout[9] = 3.250000_f32;
            a_yout[10] = -2.750000_f32;
            a_yout[11] = -0.500000_f32;
            a_yout[12] = -3.250000_f32;
            a_yout[13] = 2.000000_f32;
            a_yout[14] = 1.500000_f32;
            a_yout[15] = 3.500000_f32;
            a_yout[16] = 1.250000_f32;
            a_yout[17] = 2.500000_f32;
            a_yout[18] = 2.750000_f32;
            a_yout[19] = 0.750000_f32;
            a_yout[20] = -0.500000_f32;
            a_yout[21] = 2.500000_f32;
            a_yout[22] = 0.000000_f32;
            a_yout[23] = -3.000000_f32;
            a_yout[24] = 1.250000_f32;
            a_yout[25] = -2.250000_f32;
            a_yout[26] = -1.750000_f32;
            a_yout[27] = 3.750000_f32;
            a_yout[28] = 1.000000_f32;
            a_yout[29] = -0.750000_f32;
            a_yout[30] = 1.250000_f32;
            a_yout[31] = -2.250000_f32;
            let mut a_nxy: i32 = 3i32;
            let mut a_ntype: i32 = 1i32;
            alg15(&a_xdata, &a_ydata, a_ndata, &a_xin, &mut a_yout, a_nxy, a_ntype);
            out.push_str(&format!("CASE {:2}\n", 2));
            for (idx0, &val) in a_yout.iter().enumerate() {
                if val == 0.0_f32 { continue; }
                out.push_str(&format!("    YOUT({:4})={:08X}\n", idx0 + 1, val.to_bits()));
            }
        }
        // ---- CASE 3 ----
        {
            let mut a_xdata: Vec<f32> = vec![0.0f32; 2048];
            a_xdata[0] = -3.000000_f32;
            a_xdata[1] = 0.500000_f32;
            a_xdata[2] = 1.250000_f32;
            a_xdata[3] = 2.750000_f32;
            a_xdata[4] = -2.500000_f32;
            a_xdata[5] = 2.500000_f32;
            a_xdata[6] = 1.500000_f32;
            a_xdata[7] = 0.750000_f32;
            a_xdata[8] = -2.000000_f32;
            a_xdata[9] = -0.750000_f32;
            a_xdata[10] = 3.250000_f32;
            a_xdata[11] = 0.750000_f32;
            a_xdata[12] = -3.000000_f32;
            a_xdata[13] = -2.500000_f32;
            a_xdata[14] = -3.500000_f32;
            a_xdata[15] = 2.500000_f32;
            a_xdata[16] = 1.500000_f32;
            a_xdata[17] = 3.000000_f32;
            a_xdata[18] = 3.250000_f32;
            a_xdata[19] = -3.000000_f32;
            a_xdata[20] = 1.750000_f32;
            a_xdata[21] = -0.250000_f32;
            a_xdata[22] = -1.000000_f32;
            a_xdata[23] = 1.750000_f32;
            a_xdata[24] = 1.000000_f32;
            a_xdata[25] = -3.500000_f32;
            a_xdata[26] = 0.250000_f32;
            a_xdata[27] = 3.250000_f32;
            a_xdata[28] = 1.500000_f32;
            a_xdata[29] = 2.500000_f32;
            a_xdata[30] = 0.500000_f32;
            a_xdata[31] = -2.000000_f32;
            let mut a_ydata: Vec<f32> = vec![0.0f32; 2048];
            a_ydata[0] = 2.500000_f32;
            a_ydata[1] = -2.750000_f32;
            a_ydata[2] = -0.250000_f32;
            a_ydata[3] = 2.750000_f32;
            a_ydata[4] = 1.000000_f32;
            a_ydata[5] = -2.250000_f32;
            a_ydata[6] = 2.750000_f32;
            a_ydata[7] = 0.750000_f32;
            a_ydata[8] = 3.500000_f32;
            a_ydata[9] = -1.750000_f32;
            a_ydata[10] = 2.000000_f32;
            a_ydata[11] = -2.750000_f32;
            a_ydata[12] = 0.750000_f32;
            a_ydata[13] = -0.750000_f32;
            a_ydata[14] = 2.250000_f32;
            a_ydata[15] = 2.750000_f32;
            a_ydata[16] = -2.500000_f32;
            a_ydata[17] = 3.500000_f32;
            a_ydata[18] = -3.000000_f32;
            a_ydata[19] = 0.250000_f32;
            a_ydata[20] = 1.250000_f32;
            a_ydata[21] = -2.250000_f32;
            a_ydata[22] = 0.250000_f32;
            a_ydata[23] = 2.750000_f32;
            a_ydata[24] = -1.000000_f32;
            a_ydata[25] = -0.500000_f32;
            a_ydata[26] = -2.500000_f32;
            a_ydata[27] = -0.250000_f32;
            a_ydata[28] = -3.250000_f32;
            a_ydata[29] = -3.500000_f32;
            a_ydata[30] = -0.750000_f32;
            a_ydata[31] = -3.250000_f32;
            let mut a_ndata: i32 = 6i32;
            let mut a_xin: Vec<f32> = vec![0.0f32; 2048];
            a_xin[0] = 2.500000_f32;
            a_xin[1] = 0.750000_f32;
            a_xin[2] = -0.500000_f32;
            a_xin[3] = -2.250000_f32;
            a_xin[4] = 1.750000_f32;
            a_xin[5] = -2.750000_f32;
            a_xin[6] = 3.250000_f32;
            a_xin[7] = 2.000000_f32;
            a_xin[8] = -3.250000_f32;
            a_xin[9] = 1.500000_f32;
            a_xin[10] = -1.000000_f32;
            a_xin[11] = -3.500000_f32;
            a_xin[12] = 1.000000_f32;
            a_xin[13] = 1.500000_f32;
            a_xin[14] = -1.750000_f32;
            a_xin[15] = 0.750000_f32;
            a_xin[16] = 2.000000_f32;
            a_xin[17] = 1.750000_f32;
            a_xin[18] = -2.000000_f32;
            a_xin[19] = -2.000000_f32;
            a_xin[20] = 1.250000_f32;
            a_xin[21] = -1.250000_f32;
            a_xin[22] = -0.250000_f32;
            a_xin[23] = -3.750000_f32;
            a_xin[24] = 1.750000_f32;
            a_xin[25] = -1.250000_f32;
            a_xin[26] = -2.250000_f32;
            a_xin[27] = -2.250000_f32;
            a_xin[28] = -2.750000_f32;
            a_xin[29] = 1.500000_f32;
            a_xin[30] = -3.000000_f32;
            a_xin[31] = 3.750000_f32;
            let mut a_yout: Vec<f32> = vec![0.0f32; 2048];
            a_yout[0] = -1.500000_f32;
            a_yout[1] = -1.500000_f32;
            a_yout[2] = -0.750000_f32;
            a_yout[3] = 0.750000_f32;
            a_yout[4] = -0.250000_f32;
            a_yout[5] = -3.000000_f32;
            a_yout[6] = -1.500000_f32;
            a_yout[7] = 3.000000_f32;
            a_yout[8] = 3.500000_f32;
            a_yout[9] = -1.500000_f32;
            a_yout[10] = 1.000000_f32;
            a_yout[11] = -3.500000_f32;
            a_yout[12] = 1.250000_f32;
            a_yout[13] = -2.750000_f32;
            a_yout[14] = 1.750000_f32;
            a_yout[15] = -0.750000_f32;
            a_yout[16] = -1.500000_f32;
            a_yout[17] = 2.500000_f32;
            a_yout[18] = 3.250000_f32;
            a_yout[19] = 3.000000_f32;
            a_yout[20] = 2.500000_f32;
            a_yout[21] = 3.000000_f32;
            a_yout[22] = -3.750000_f32;
            a_yout[23] = 0.750000_f32;
            a_yout[24] = 3.500000_f32;
            a_yout[25] = -1.250000_f32;
            a_yout[26] = 3.000000_f32;
            a_yout[27] = 2.250000_f32;
            a_yout[28] = 2.500000_f32;
            a_yout[29] = 2.250000_f32;
            a_yout[30] = 2.000000_f32;
            a_yout[31] = 1.000000_f32;
            let mut a_nxy: i32 = 6i32;
            let mut a_ntype: i32 = 1i32;
            alg15(&a_xdata, &a_ydata, a_ndata, &a_xin, &mut a_yout, a_nxy, a_ntype);
            out.push_str(&format!("CASE {:2}\n", 3));
            for (idx0, &val) in a_yout.iter().enumerate() {
                if val == 0.0_f32 { continue; }
                out.push_str(&format!("    YOUT({:4})={:08X}\n", idx0 + 1, val.to_bits()));
            }
        }
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/alg15.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
