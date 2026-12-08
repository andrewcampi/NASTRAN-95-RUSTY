//! Port of `vendor/nastran95/mis/alg25.f` (`SUBROUTINE ALG25`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

/// `DATA DASH / 1H- /` (`0x2020202D`).
pub const DASH: f32 = f32::from_bits((etch_f77_rt::a4(b"-   ")) as u32);
/// `DATA CROSS / 1H+ /` (`0x2020202B`).
pub const CROSS: f32 = f32::from_bits((etch_f77_rt::a4(b"+   ")) as u32);
/// `DATA BLANK / 1H /` (`0x20202020`).
pub const BLANK: f32 = f32::from_bits((etch_f77_rt::a4(b"    ")) as u32);
/// `DATA XI / 1HI /` (`0x20202049`).
pub const XI: f32 = f32::from_bits((etch_f77_rt::a4(b"I   ")) as u32);

#[allow(unused_mut, unused_variables, unused_assignments, unused_parens, clippy::all)]
/// Port of Fortran `SUBROUTINE ALG25`.
pub fn alg25(ctx: &mut crate::commons::Context, ix: i32, lx: i32, log1: i32, x: &[f32], y1: &[f32]) {
    let mut i: i32 = 0i32;
    let mut kline: i32 = 0i32;
    let mut l: i32 = 0i32;
    let mut line: [f32; 121] = [0.0f32; 121];
    let mut mx: i32 = 0i32;
    let mut my: i32 = 0i32;
    let mut symbol: [f32; 1] = [0.0f32; 1];
    let mut xh: f32 = 0.0f32;
    let mut xinc: f32 = 0.0f32;
    let mut xl: f32 = 0.0f32;
    let mut xmax: f32 = 0.0f32;
    let mut xmin: f32 = 0.0f32;
    let mut xnum: [f32; 13] = [0.0f32; 13];
    let mut xrange: f32 = 0.0f32;
    let mut yh: f32 = 0.0f32;
    let mut yinc: f32 = 0.0f32;
    let mut yinc2: f32 = 0.0f32;
    let mut yl: f32 = 0.0f32;
    let mut ymax: f32 = 0.0f32;
    let mut ymin: f32 = 0.0f32;
    let mut ynum: f32 = 0.0f32;
    let mut __do_end_28: i32 = 0;
    let mut __do_step_28: i32 = 1;
    let mut __do_end_46: i32 = 0;
    let mut __do_step_46: i32 = 1;
    let mut __label: i32 = 0;
    'dispatch: loop {
        match __label {
            0 => {
                ymin = y1[etch_f77_rt::f_idx(1)];
                ymax = ymin;
                i = 1;
                let __do_end_9 = ix;
                let __do_step_9 = 1;
                while (__do_step_9 > 0 && i <= __do_end_9) || (__do_step_9 < 0 && i >= __do_end_9) {
                    if y1[etch_f77_rt::f_idx(i)] < ymin {
                        ymin = y1[etch_f77_rt::f_idx(i)];
                    }
                    if y1[etch_f77_rt::f_idx(i)] > ymax {
                        ymax = y1[etch_f77_rt::f_idx(i)];
                    }
                    i = i + __do_step_9;
                }
                if ymin == ymax {
                    __label = 900;
                    continue 'dispatch;
                }
                yh = ymax + (ymax-ymin)/18.0_f32;
                yl = ymin - (ymax-ymin)/18.0_f32;
                xh = 60.0_f32;
                if lx > 59 {
                    xh = ((lx) as f32) + 1.0_f32;
                }
                xl = xh - 60.0_f32;
                xmax = f32::abs(xh);
                xmin = f32::abs(xl);
                ymin = f32::abs(yl);
                ymax = f32::abs(yh);
                if xmin > xmax {
                    xmax = xmin;
                }
                if ymin > ymax {
                    ymax = ymin;
                }
                xmax = f32::log10(xmax);
                ymax = f32::log10(ymax);
                if xmax < 0.0 {
                    xmax = xmax - 1.0_f32;
                }
                if ymax < 0.0 {
                    ymax = ymax - 1.0_f32;
                }
                mx = (-xmax) as i32;
                my = (-ymax) as i32;
                {
                    let mut __io_args: Vec<etch_f77_rt::FmtArg> = Vec::new();
                    etch_f77_rt::push_fmt_arg(&mut __io_args, &(mx));
                    etch_f77_rt::push_fmt_arg(&mut __io_args, &(my));
                    let __unit: i32 = log1;
                    ctx.io.write_formatted(__unit, "20X,46HSCALES - 'X' IS SHOWN TIMES 10 TO THE POWER OF,I3,        40H   'Y' IS SHOWN TIMES 10 TO THE POWER OF,I3,/", &__io_args);
                }
                yinc = (yh-yl)/54.0_f32;
                yinc2 = yinc/2.0_f32;
                xrange = xh - xl;
                kline = 1;
                __do_end_28 = 55;
                __do_step_28 = 1;
                if (__do_step_28 > 0 && kline <= __do_end_28) || (__do_step_28 < 0 && kline >= __do_end_28) {
                    __label = 1000028;
                } else {
                    __label = 2000028;
                }
            }
            1000028 => {
                if kline == 1 || kline == 55 {
                    __label = 350;
                    continue 'dispatch;
                }
                l = 2;
                let __do_end_39 = 120;
                let __do_step_39 = 1;
                while (__do_step_39 > 0 && l <= __do_end_39) || (__do_step_39 < 0 && l >= __do_end_39) {
                    line[etch_f77_rt::f_idx(l)] = BLANK;
                    l = l + __do_step_39;
                }
                if kline == 7 || kline == 13 || kline == 19 || kline == 25 || kline == 31 || kline == 37 || kline == 43 || kline == 49 {
                    __label = 300;
                    continue 'dispatch;
                }
                line[etch_f77_rt::f_idx(1)] = XI;
                line[etch_f77_rt::f_idx(121)] = XI;
                __label = 400;
                continue 'dispatch;
            }
            300 => {
                line[etch_f77_rt::f_idx(1)] = DASH;
                line[etch_f77_rt::f_idx(121)] = DASH;
                __label = 400;
                continue 'dispatch;
            }
            350 => {
                l = 2;
                let __do_end_50 = 120;
                let __do_step_50 = 1;
                while (__do_step_50 > 0 && l <= __do_end_50) || (__do_step_50 < 0 && l >= __do_end_50) {
                    line[etch_f77_rt::f_idx(l)] = DASH;
                    l = l + __do_step_50;
                }
                line[etch_f77_rt::f_idx(1)] = CROSS;
                line[etch_f77_rt::f_idx(121)] = CROSS;
                l = 11;
                let __do_end_54 = 111;
                let __do_step_54 = 10;
                while (__do_step_54 > 0 && l <= __do_end_54) || (__do_step_54 < 0 && l >= __do_end_54) {
                    line[etch_f77_rt::f_idx(l)] = XI;
                    l = l + __do_step_54;
                }
                __label = 650;
                continue 'dispatch;
            }
            400 => {
                i = 1;
                __do_end_46 = ix;
                __do_step_46 = 1;
                if (__do_step_46 > 0 && i <= __do_end_46) || (__do_step_46 < 0 && i >= __do_end_46) {
                    __label = 1000046;
                } else {
                    __label = 2000046;
                }
            }
            1000046 => {
                if y1[etch_f77_rt::f_idx(i)] > yh+yinc2 || y1[etch_f77_rt::f_idx(i)] <= yh-yinc2 {
                    __label = 600;
                    continue 'dispatch;
                }
                l = ((x[etch_f77_rt::f_idx(i)]-xl)/xrange*120.0 + 1.5) as i32;
                line[etch_f77_rt::f_idx(l)] = symbol[etch_f77_rt::f_idx(1)];
                __label = 600;
            }
            600 => {
                i = i + __do_step_46;
                if (__do_step_46 > 0 && i <= __do_end_46) || (__do_step_46 < 0 && i >= __do_end_46) {
                    __label = 1000046;
                    continue 'dispatch;
                }
                __label = 2000046;
            }
            2000046 => {
                if kline == 1 || kline == 7 || kline == 13 || kline == 19 || kline == 25 || kline == 31 || kline == 37 || kline == 43 || kline == 49 || kline == 55 {
                    __label = 650;
                    continue 'dispatch;
                }
                {
                    let mut __io_args: Vec<etch_f77_rt::FmtArg> = Vec::new();
                    for __el in line.iter().take(121) {
                        etch_f77_rt::push_fmt_arg(&mut __io_args, __el);
                    }
                    let __unit: i32 = log1;
                    ctx.io.write_formatted(__unit, "8X,121A1", &__io_args);
                }
                __label = 750;
                continue 'dispatch;
            }
            650 => {
                ynum = yh*(10.0_f32).powi(my);
                {
                    let mut __io_args: Vec<etch_f77_rt::FmtArg> = Vec::new();
                    etch_f77_rt::push_fmt_arg(&mut __io_args, &(ynum));
                    for __el in line.iter().take(121) {
                        etch_f77_rt::push_fmt_arg(&mut __io_args, __el);
                    }
                    let __unit: i32 = log1;
                    ctx.io.write_formatted(__unit, "1X,F6.3,1X,121A1", &__io_args);
                }
                __label = 750;
            }
            750 => {
                yh = yh - yinc;
                kline = kline + __do_step_28;
                if (__do_step_28 > 0 && kline <= __do_end_28) || (__do_step_28 < 0 && kline >= __do_end_28) {
                    __label = 1000028;
                    continue 'dispatch;
                }
                __label = 2000028;
            }
            2000028 => {
                xnum[etch_f77_rt::f_idx(1)] = xl*(10.0_f32).powi(mx);
                xinc = ((xh-xl)/12.0_f32)*(10.0_f32).powi(mx);
                i = 2;
                let __do_end_75 = 13;
                let __do_step_75 = 1;
                while (__do_step_75 > 0 && i <= __do_end_75) || (__do_step_75 < 0 && i >= __do_end_75) {
                    xnum[etch_f77_rt::f_idx(i)] = xnum[etch_f77_rt::f_idx(i-1)] + xinc;
                    i = i + __do_step_75;
                }
                {
                    let mut __io_args: Vec<etch_f77_rt::FmtArg> = Vec::new();
                    for __el in xnum.iter().take(13) {
                        etch_f77_rt::push_fmt_arg(&mut __io_args, __el);
                    }
                    let __unit: i32 = log1;
                    ctx.io.write_formatted(__unit, "6X,12(F6.3,4X),F6.3", &__io_args);
                }
                return;
            }
            900 => {
                {
                    let mut __io_args: Vec<etch_f77_rt::FmtArg> = Vec::new();
                    let __unit: i32 = log1;
                    ctx.io.write_formatted(__unit, "//35X,54HNO PLOT HAS BEEN MADE BECAUSE 'X' OR 'Y' RANGE IS ZERO", &__io_args);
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
    fn alg25_matches_gfortran_oracle_bit_exact() {
        let mut out = String::new();
        // ---- CASE 1 ----
        {
            let mut ctx = crate::commons::Context::new();
            let mut a_ix: i32 = 3i32;
            let mut a_lx: i32 = 4i32;
            let mut a_log1: i32 = 4i32;
            let mut a_x: Vec<f32> = vec![0.0f32; 2048];
            a_x[0] = 1.500000_f32;
            a_x[1] = -3.500000_f32;
            a_x[2] = -3.000000_f32;
            a_x[3] = 0.500000_f32;
            a_x[4] = 1.750000_f32;
            a_x[5] = 3.250000_f32;
            a_x[6] = 2.000000_f32;
            a_x[7] = -0.250000_f32;
            a_x[8] = -0.250000_f32;
            a_x[9] = 1.500000_f32;
            a_x[10] = -0.500000_f32;
            a_x[11] = -3.000000_f32;
            a_x[12] = -2.250000_f32;
            a_x[13] = 0.500000_f32;
            a_x[14] = -1.000000_f32;
            a_x[15] = -3.250000_f32;
            a_x[16] = 0.500000_f32;
            a_x[17] = -0.750000_f32;
            a_x[18] = 3.500000_f32;
            a_x[19] = 1.250000_f32;
            a_x[20] = 0.750000_f32;
            a_x[21] = -3.250000_f32;
            a_x[22] = 3.750000_f32;
            a_x[23] = 3.250000_f32;
            a_x[24] = 0.250000_f32;
            a_x[25] = 2.500000_f32;
            a_x[26] = 2.500000_f32;
            a_x[27] = 0.500000_f32;
            a_x[28] = 3.750000_f32;
            a_x[29] = -3.750000_f32;
            a_x[30] = 2.750000_f32;
            a_x[31] = -1.000000_f32;
            let mut a_y1: Vec<f32> = vec![0.0f32; 2048];
            a_y1[0] = -1.750000_f32;
            a_y1[1] = -0.250000_f32;
            a_y1[2] = 0.250000_f32;
            a_y1[3] = -3.000000_f32;
            a_y1[4] = -3.000000_f32;
            a_y1[5] = 3.250000_f32;
            a_y1[6] = 3.500000_f32;
            a_y1[7] = 1.750000_f32;
            a_y1[8] = 0.500000_f32;
            a_y1[9] = 3.250000_f32;
            a_y1[10] = 0.500000_f32;
            a_y1[11] = 1.250000_f32;
            a_y1[12] = 3.500000_f32;
            a_y1[13] = -2.500000_f32;
            a_y1[14] = 0.250000_f32;
            a_y1[15] = -2.500000_f32;
            a_y1[16] = 1.250000_f32;
            a_y1[17] = 3.250000_f32;
            a_y1[18] = 2.000000_f32;
            a_y1[19] = -1.250000_f32;
            a_y1[20] = -1.500000_f32;
            a_y1[21] = 0.500000_f32;
            a_y1[22] = -2.250000_f32;
            a_y1[23] = -0.250000_f32;
            a_y1[24] = 0.500000_f32;
            a_y1[25] = -3.000000_f32;
            a_y1[26] = -2.000000_f32;
            a_y1[27] = 3.250000_f32;
            a_y1[28] = 3.000000_f32;
            a_y1[29] = 2.750000_f32;
            a_y1[30] = 1.750000_f32;
            a_y1[31] = -3.500000_f32;
            alg25(&mut ctx, a_ix, a_lx, a_log1, &a_x, &a_y1);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 1));
        }
        // ---- CASE 2 ----
        {
            let mut ctx = crate::commons::Context::new();
            let mut a_ix: i32 = 1i32;
            let mut a_lx: i32 = 1i32;
            let mut a_log1: i32 = 1i32;
            let mut a_x: Vec<f32> = vec![0.0f32; 2048];
            a_x[0] = -3.250000_f32;
            a_x[1] = -2.500000_f32;
            a_x[2] = -2.750000_f32;
            a_x[3] = -0.250000_f32;
            a_x[4] = 1.000000_f32;
            a_x[5] = 0.750000_f32;
            a_x[6] = 0.500000_f32;
            a_x[7] = -1.750000_f32;
            a_x[8] = 3.500000_f32;
            a_x[9] = -1.750000_f32;
            a_x[10] = 1.250000_f32;
            a_x[11] = 0.750000_f32;
            a_x[12] = -0.750000_f32;
            a_x[13] = 2.000000_f32;
            a_x[14] = 3.000000_f32;
            a_x[15] = 2.000000_f32;
            a_x[16] = -0.250000_f32;
            a_x[17] = 0.250000_f32;
            a_x[18] = 3.250000_f32;
            a_x[19] = 1.250000_f32;
            a_x[20] = 2.000000_f32;
            a_x[21] = 2.000000_f32;
            a_x[22] = -2.250000_f32;
            a_x[23] = 3.250000_f32;
            a_x[24] = -3.500000_f32;
            a_x[25] = -2.250000_f32;
            a_x[26] = 1.750000_f32;
            a_x[27] = -1.500000_f32;
            a_x[28] = -0.750000_f32;
            a_x[29] = -3.000000_f32;
            a_x[30] = 0.750000_f32;
            a_x[31] = 0.750000_f32;
            let mut a_y1: Vec<f32> = vec![0.0f32; 2048];
            a_y1[0] = 1.500000_f32;
            a_y1[1] = -3.750000_f32;
            a_y1[2] = -3.000000_f32;
            a_y1[3] = 0.750000_f32;
            a_y1[4] = 3.000000_f32;
            a_y1[5] = -0.250000_f32;
            a_y1[6] = -0.750000_f32;
            a_y1[7] = -2.250000_f32;
            a_y1[8] = 3.500000_f32;
            a_y1[9] = -0.750000_f32;
            a_y1[10] = -2.250000_f32;
            a_y1[11] = -0.750000_f32;
            a_y1[12] = 0.500000_f32;
            a_y1[13] = 3.500000_f32;
            a_y1[14] = -1.750000_f32;
            a_y1[15] = 2.250000_f32;
            a_y1[16] = -2.750000_f32;
            a_y1[17] = -3.000000_f32;
            a_y1[18] = -2.750000_f32;
            a_y1[19] = 0.500000_f32;
            a_y1[20] = 3.250000_f32;
            a_y1[21] = -0.250000_f32;
            a_y1[22] = -1.000000_f32;
            a_y1[23] = -0.500000_f32;
            a_y1[24] = 2.750000_f32;
            a_y1[25] = 0.750000_f32;
            a_y1[26] = -0.500000_f32;
            a_y1[27] = 2.500000_f32;
            a_y1[28] = 0.250000_f32;
            a_y1[29] = 0.250000_f32;
            a_y1[30] = -1.750000_f32;
            a_y1[31] = -2.750000_f32;
            alg25(&mut ctx, a_ix, a_lx, a_log1, &a_x, &a_y1);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 2));
        }
        // ---- CASE 3 ----
        {
            let mut ctx = crate::commons::Context::new();
            let mut a_ix: i32 = 3i32;
            let mut a_lx: i32 = 4i32;
            let mut a_log1: i32 = 1i32;
            let mut a_x: Vec<f32> = vec![0.0f32; 2048];
            a_x[0] = -2.250000_f32;
            a_x[1] = -1.250000_f32;
            a_x[2] = 1.500000_f32;
            a_x[3] = 1.250000_f32;
            a_x[4] = 0.750000_f32;
            a_x[5] = -2.750000_f32;
            a_x[6] = -3.000000_f32;
            a_x[7] = 3.750000_f32;
            a_x[8] = -2.000000_f32;
            a_x[9] = -1.500000_f32;
            a_x[10] = 2.750000_f32;
            a_x[11] = 2.000000_f32;
            a_x[12] = 3.750000_f32;
            a_x[13] = -1.750000_f32;
            a_x[14] = -2.750000_f32;
            a_x[15] = 0.500000_f32;
            a_x[16] = 0.750000_f32;
            a_x[17] = 3.000000_f32;
            a_x[18] = 2.500000_f32;
            a_x[19] = 2.000000_f32;
            a_x[20] = -3.250000_f32;
            a_x[21] = 2.750000_f32;
            a_x[22] = 3.250000_f32;
            a_x[23] = -3.000000_f32;
            a_x[24] = 0.750000_f32;
            a_x[25] = -0.250000_f32;
            a_x[26] = -3.500000_f32;
            a_x[27] = -2.750000_f32;
            a_x[28] = -3.000000_f32;
            a_x[29] = 2.000000_f32;
            a_x[30] = -3.500000_f32;
            a_x[31] = 2.250000_f32;
            let mut a_y1: Vec<f32> = vec![0.0f32; 2048];
            a_y1[0] = -3.750000_f32;
            a_y1[1] = -2.250000_f32;
            a_y1[2] = -0.750000_f32;
            a_y1[3] = 2.750000_f32;
            a_y1[4] = 0.750000_f32;
            a_y1[5] = 1.000000_f32;
            a_y1[6] = -0.250000_f32;
            a_y1[7] = 3.250000_f32;
            a_y1[8] = 2.250000_f32;
            a_y1[9] = 2.250000_f32;
            a_y1[10] = -1.500000_f32;
            a_y1[11] = -3.250000_f32;
            a_y1[12] = 3.500000_f32;
            a_y1[13] = 3.500000_f32;
            a_y1[14] = -0.250000_f32;
            a_y1[15] = 3.750000_f32;
            a_y1[16] = 1.750000_f32;
            a_y1[17] = -2.500000_f32;
            a_y1[18] = -0.500000_f32;
            a_y1[19] = -1.750000_f32;
            a_y1[20] = -0.750000_f32;
            a_y1[21] = 1.250000_f32;
            a_y1[22] = -0.250000_f32;
            a_y1[23] = -3.750000_f32;
            a_y1[24] = -3.500000_f32;
            a_y1[25] = -0.250000_f32;
            a_y1[26] = 0.750000_f32;
            a_y1[27] = 1.250000_f32;
            a_y1[28] = 2.750000_f32;
            a_y1[29] = 2.500000_f32;
            a_y1[30] = 0.750000_f32;
            a_y1[31] = 1.500000_f32;
            alg25(&mut ctx, a_ix, a_lx, a_log1, &a_x, &a_y1);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 3));
        }
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/alg25.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
