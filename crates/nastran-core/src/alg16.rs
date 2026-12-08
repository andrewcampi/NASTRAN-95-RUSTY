//! Port of `vendor/nastran95/mis/alg16.f` (`SUBROUTINE ALG16`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

/// `DATA SYMBOL / 1H* /` (`0x2020202A`).
pub const SYMBOL: f32 = f32::from_bits((etch_f77_rt::a4(b"*   ")) as u32);
/// `DATA DASH / 1H- /` (`0x2020202D`).
pub const DASH: f32 = f32::from_bits((etch_f77_rt::a4(b"-   ")) as u32);
/// `DATA CROSS / 1H+ /` (`0x2020202B`).
pub const CROSS: f32 = f32::from_bits((etch_f77_rt::a4(b"+   ")) as u32);
/// `DATA BLANK / 1H /` (`0x20202020`).
pub const BLANK: f32 = f32::from_bits((etch_f77_rt::a4(b"    ")) as u32);
/// `DATA XI / 1HI /` (`0x20202049`).
pub const XI: f32 = f32::from_bits((etch_f77_rt::a4(b"I   ")) as u32);

#[allow(unused_mut, unused_variables, unused_assignments, unused_parens, clippy::all)]
/// Port of Fortran `SUBROUTINE ALG16`.
pub fn alg16(ctx: &mut crate::commons::Context, ix: i32, log1: i32, x1: &[f32], y1: &[f32], x2: &[f32], y2: &[f32]) {
    let mut i: i32 = 0i32;
    let mut kline: i32 = 0i32;
    let mut l: i32 = 0i32;
    let mut line: [f32; 121] = [0.0f32; 121];
    let mut mx: i32 = 0i32;
    let mut my: i32 = 0i32;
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
    let mut __do_end_41: i32 = 0;
    let mut __do_step_41: i32 = 1;
    let mut __do_end_59: i32 = 0;
    let mut __do_step_59: i32 = 1;
    let mut __label: i32 = 0;
    'dispatch: loop {
        match __label {
            0 => {
                ymin = y1[etch_f77_rt::f_idx(1)];
                xmin = x1[etch_f77_rt::f_idx(1)];
                ymax = ymin;
                xmax = xmin;
                i = 1;
                let __do_end_13 = ix;
                let __do_step_13 = 1;
                while (__do_step_13 > 0 && i <= __do_end_13) || (__do_step_13 < 0 && i >= __do_end_13) {
                    if y2[etch_f77_rt::f_idx(i)] < ymin {
                        ymin = y2[etch_f77_rt::f_idx(i)];
                    }
                    if y2[etch_f77_rt::f_idx(i)] > ymax {
                        ymax = y2[etch_f77_rt::f_idx(i)];
                    }
                    if x2[etch_f77_rt::f_idx(i)] < xmin {
                        xmin = x2[etch_f77_rt::f_idx(i)];
                    }
                    if x2[etch_f77_rt::f_idx(i)] > xmax {
                        xmax = x2[etch_f77_rt::f_idx(i)];
                    }
                    if y1[etch_f77_rt::f_idx(i)] > ymax {
                        ymax = y1[etch_f77_rt::f_idx(i)];
                    }
                    if x1[etch_f77_rt::f_idx(i)] > xmax {
                        xmax = x1[etch_f77_rt::f_idx(i)];
                    }
                    i = i + __do_step_13;
                }
                if xmax == xmin || ymin == ymax {
                    __label = 170;
                    continue 'dispatch;
                }
                yh = ymax+(ymax-ymin)/25.0_f32;
                yl = ymin-(ymax-ymin)/25.0_f32;
                xh = xmax+(xmax-xmin)/38.3333_f32;
                xl = xmin-(xmax-xmin)/38.3333_f32;
                if (yh-yl)/(xh-xl) > 0.75 {
                    xh = 1.3333_f32*(yh-yl)+xl;
                }
                if (yh-yl)/(xh-xl) < 0.75 {
                    yh = 0.75_f32*(xh-xl)+yl;
                }
                xmax = (xmin+xmax-xh+xl)/2.0_f32;
                xh = xh-xl+xmax;
                xl = xmax;
                xmax = (ymin+ymax-yh+yl)/2.0_f32;
                yh = yh-yl+xmax;
                yl = xmax;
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
                    xmax = xmax-1.0_f32;
                }
                if ymax < 0.0 {
                    ymax = ymax-1.0_f32;
                }
                mx = (-xmax) as i32;
                my = (-ymax) as i32;
                {
                    let mut __io_args: Vec<etch_f77_rt::FmtArg> = Vec::new();
                    etch_f77_rt::push_fmt_arg(&mut __io_args, &(mx));
                    etch_f77_rt::push_fmt_arg(&mut __io_args, &(my));
                    let __unit: i32 = log1;
                    ctx.io.write_formatted(__unit, "20X,46HSCALES -  X  IS SHOWN TIMES 10 TO THE POWER OF,I3,40H    Y  IS SHOWN TIMES 10 TO THE POWER OF,I3,/", &__io_args);
                }
                yinc = (yh-yl)/54.0_f32;
                yinc2 = yinc/2.0_f32;
                xrange = xh-xl;
                kline = 1;
                __do_end_41 = 55;
                __do_step_41 = 1;
                if (__do_step_41 > 0 && kline <= __do_end_41) || (__do_step_41 < 0 && kline >= __do_end_41) {
                    __label = 1000041;
                } else {
                    __label = 2000041;
                }
            }
            1000041 => {
                if kline == 1 || kline == 55 {
                    __label = 50;
                    continue 'dispatch;
                }
                l = 2;
                let __do_end_54 = 120;
                let __do_step_54 = 1;
                while (__do_step_54 > 0 && l <= __do_end_54) || (__do_step_54 < 0 && l >= __do_end_54) {
                    line[etch_f77_rt::f_idx(l)] = BLANK;
                    l = l + __do_step_54;
                }
                if kline == 7 || kline == 13 || kline == 19 || kline == 25 || kline == 31 || kline == 37 || kline == 43 || kline == 49 {
                    __label = 40;
                    continue 'dispatch;
                }
                line[etch_f77_rt::f_idx(1)] = XI;
                line[etch_f77_rt::f_idx(121)] = XI;
                __label = 80;
                continue 'dispatch;
            }
            40 => {
                line[etch_f77_rt::f_idx(1)] = DASH;
                line[etch_f77_rt::f_idx(121)] = DASH;
                __label = 80;
                continue 'dispatch;
            }
            50 => {
                l = 2;
                let __do_end_64 = 120;
                let __do_step_64 = 1;
                while (__do_step_64 > 0 && l <= __do_end_64) || (__do_step_64 < 0 && l >= __do_end_64) {
                    line[etch_f77_rt::f_idx(l)] = DASH;
                    l = l + __do_step_64;
                }
                line[etch_f77_rt::f_idx(1)] = CROSS;
                line[etch_f77_rt::f_idx(121)] = CROSS;
                l = 11;
                let __do_end_68 = 111;
                let __do_step_68 = 10;
                while (__do_step_68 > 0 && l <= __do_end_68) || (__do_step_68 < 0 && l >= __do_end_68) {
                    line[etch_f77_rt::f_idx(l)] = XI;
                    l = l + __do_step_68;
                }
                __label = 120;
                continue 'dispatch;
            }
            80 => {
                i = 1;
                __do_end_59 = ix;
                __do_step_59 = 1;
                if (__do_step_59 > 0 && i <= __do_end_59) || (__do_step_59 < 0 && i >= __do_end_59) {
                    __label = 1000059;
                } else {
                    __label = 2000059;
                }
            }
            1000059 => {
                if y2[etch_f77_rt::f_idx(i)] > yh+yinc2 || y2[etch_f77_rt::f_idx(i)] <= yh-yinc2 {
                    __label = 90;
                    continue 'dispatch;
                }
                l = ((x2[etch_f77_rt::f_idx(i)]-xl)/xrange*120.0+1.5) as i32;
                line[etch_f77_rt::f_idx(l)] = SYMBOL;
                __label = 90;
            }
            90 => {
                if y1[etch_f77_rt::f_idx(i)] > yh+yinc2 || y1[etch_f77_rt::f_idx(i)] <= yh-yinc2 {
                    __label = 100;
                    continue 'dispatch;
                }
                l = ((x1[etch_f77_rt::f_idx(i)]-xl)/xrange*120.0+1.5) as i32;
                line[etch_f77_rt::f_idx(l)] = SYMBOL;
                __label = 100;
            }
            100 => {
                i = i + __do_step_59;
                if (__do_step_59 > 0 && i <= __do_end_59) || (__do_step_59 < 0 && i >= __do_end_59) {
                    __label = 1000059;
                    continue 'dispatch;
                }
                __label = 2000059;
            }
            2000059 => {
                if kline == 1 || kline == 7 || kline == 13 || kline == 19 || kline == 25 || kline == 31 || kline == 37 || kline == 43 || kline == 49 || kline == 55 {
                    __label = 120;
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
                __label = 140;
                continue 'dispatch;
            }
            120 => {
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
                __label = 140;
            }
            140 => {
                yh = yh-yinc;
                kline = kline + __do_step_41;
                if (__do_step_41 > 0 && kline <= __do_end_41) || (__do_step_41 < 0 && kline >= __do_end_41) {
                    __label = 1000041;
                    continue 'dispatch;
                }
                __label = 2000041;
            }
            2000041 => {
                xnum[etch_f77_rt::f_idx(1)] = xl*(10.0_f32).powi(mx);
                xinc = ((xh-xl)/12.0_f32)*(10.0_f32).powi(mx);
                i = 2;
                let __do_end_91 = 13;
                let __do_step_91 = 1;
                while (__do_step_91 > 0 && i <= __do_end_91) || (__do_step_91 < 0 && i >= __do_end_91) {
                    xnum[etch_f77_rt::f_idx(i)] = xnum[etch_f77_rt::f_idx(i-1)]+xinc;
                    i = i + __do_step_91;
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
            170 => {
                {
                    let mut __io_args: Vec<etch_f77_rt::FmtArg> = Vec::new();
                    let __unit: i32 = log1;
                    ctx.io.write_formatted(__unit, "//,35X,54HNO PLOT HAS BEEN MADE BECAUSE  X  OR  Y  RANGE IS ZERO", &__io_args);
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
    fn alg16_matches_gfortran_oracle_bit_exact() {
        let mut out = String::new();
        // ---- CASE 1 ----
        {
            let mut ctx = crate::commons::Context::new();
            let mut a_ix: i32 = 1i32;
            let mut a_log1: i32 = 1i32;
            let mut a_x1: Vec<f32> = vec![0.0f32; 2048];
            a_x1[0] = 3.000000_f32;
            a_x1[1] = 0.500000_f32;
            a_x1[2] = -0.750000_f32;
            a_x1[3] = 3.000000_f32;
            a_x1[4] = 1.500000_f32;
            a_x1[5] = -0.500000_f32;
            a_x1[6] = 0.750000_f32;
            a_x1[7] = -3.750000_f32;
            a_x1[8] = 2.000000_f32;
            a_x1[9] = 0.500000_f32;
            a_x1[10] = 1.250000_f32;
            a_x1[11] = 3.000000_f32;
            a_x1[12] = -0.500000_f32;
            a_x1[13] = -1.750000_f32;
            a_x1[14] = 0.750000_f32;
            a_x1[15] = -3.000000_f32;
            a_x1[16] = 2.250000_f32;
            a_x1[17] = 3.500000_f32;
            a_x1[18] = -1.750000_f32;
            a_x1[19] = 3.750000_f32;
            a_x1[20] = 0.500000_f32;
            a_x1[21] = 2.500000_f32;
            a_x1[22] = 3.000000_f32;
            a_x1[23] = 3.000000_f32;
            a_x1[24] = -0.500000_f32;
            a_x1[25] = 2.000000_f32;
            a_x1[26] = 1.000000_f32;
            a_x1[27] = -2.250000_f32;
            a_x1[28] = 2.750000_f32;
            a_x1[29] = -2.750000_f32;
            a_x1[30] = -3.000000_f32;
            a_x1[31] = -2.000000_f32;
            let mut a_y1: Vec<f32> = vec![0.0f32; 2048];
            a_y1[0] = -2.250000_f32;
            a_y1[1] = 0.250000_f32;
            a_y1[2] = 1.250000_f32;
            a_y1[3] = 0.500000_f32;
            a_y1[4] = -3.250000_f32;
            a_y1[5] = -2.500000_f32;
            a_y1[6] = 2.000000_f32;
            a_y1[7] = -0.250000_f32;
            a_y1[8] = 2.000000_f32;
            a_y1[9] = -1.250000_f32;
            a_y1[10] = -2.750000_f32;
            a_y1[11] = -3.250000_f32;
            a_y1[12] = 2.250000_f32;
            a_y1[13] = 0.500000_f32;
            a_y1[14] = 1.000000_f32;
            a_y1[15] = 0.500000_f32;
            a_y1[16] = -1.500000_f32;
            a_y1[17] = -1.250000_f32;
            a_y1[18] = 2.250000_f32;
            a_y1[19] = -1.500000_f32;
            a_y1[20] = 3.000000_f32;
            a_y1[21] = 1.750000_f32;
            a_y1[22] = 1.000000_f32;
            a_y1[23] = -3.000000_f32;
            a_y1[24] = -3.250000_f32;
            a_y1[25] = -0.750000_f32;
            a_y1[26] = 0.250000_f32;
            a_y1[27] = -0.500000_f32;
            a_y1[28] = -2.000000_f32;
            a_y1[29] = -2.000000_f32;
            a_y1[30] = 2.750000_f32;
            a_y1[31] = 3.750000_f32;
            let mut a_x2: Vec<f32> = vec![0.0f32; 2048];
            a_x2[0] = 2.750000_f32;
            a_x2[1] = -1.500000_f32;
            a_x2[2] = -0.250000_f32;
            a_x2[3] = 3.750000_f32;
            a_x2[4] = 2.750000_f32;
            a_x2[5] = 0.250000_f32;
            a_x2[6] = -3.500000_f32;
            a_x2[7] = 2.750000_f32;
            a_x2[8] = -3.250000_f32;
            a_x2[9] = 1.750000_f32;
            a_x2[10] = -0.500000_f32;
            a_x2[11] = -3.750000_f32;
            a_x2[12] = -0.750000_f32;
            a_x2[13] = 2.250000_f32;
            a_x2[14] = 1.500000_f32;
            a_x2[15] = 3.000000_f32;
            a_x2[16] = -3.500000_f32;
            a_x2[17] = -0.750000_f32;
            a_x2[18] = -1.000000_f32;
            a_x2[19] = 2.750000_f32;
            a_x2[20] = -0.250000_f32;
            a_x2[21] = 2.250000_f32;
            a_x2[22] = -3.500000_f32;
            a_x2[23] = -2.250000_f32;
            a_x2[24] = -0.500000_f32;
            a_x2[25] = -0.250000_f32;
            a_x2[26] = 1.000000_f32;
            a_x2[27] = 2.250000_f32;
            a_x2[28] = -0.750000_f32;
            a_x2[29] = 2.250000_f32;
            a_x2[30] = 1.000000_f32;
            a_x2[31] = -3.250000_f32;
            let mut a_y2: Vec<f32> = vec![0.0f32; 2048];
            a_y2[0] = -0.250000_f32;
            a_y2[1] = 0.500000_f32;
            a_y2[2] = -1.750000_f32;
            a_y2[3] = -2.000000_f32;
            a_y2[4] = 0.750000_f32;
            a_y2[5] = 0.250000_f32;
            a_y2[6] = 0.750000_f32;
            a_y2[7] = 2.250000_f32;
            a_y2[8] = 2.500000_f32;
            a_y2[9] = 0.500000_f32;
            a_y2[10] = 0.250000_f32;
            a_y2[11] = -1.750000_f32;
            a_y2[12] = 3.500000_f32;
            a_y2[13] = 2.250000_f32;
            a_y2[14] = -2.250000_f32;
            a_y2[15] = -3.500000_f32;
            a_y2[16] = -3.500000_f32;
            a_y2[17] = 2.500000_f32;
            a_y2[18] = 2.000000_f32;
            a_y2[19] = -0.250000_f32;
            a_y2[20] = 0.250000_f32;
            a_y2[21] = 0.750000_f32;
            a_y2[22] = -2.250000_f32;
            a_y2[23] = 2.250000_f32;
            a_y2[24] = 2.000000_f32;
            a_y2[25] = -3.500000_f32;
            a_y2[26] = -1.250000_f32;
            a_y2[27] = -2.500000_f32;
            a_y2[28] = -3.750000_f32;
            a_y2[29] = 0.250000_f32;
            a_y2[30] = 3.750000_f32;
            a_y2[31] = -0.250000_f32;
            alg16(&mut ctx, a_ix, a_log1, &a_x1, &a_y1, &a_x2, &a_y2);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 1));
        }
        // ---- CASE 2 ----
        {
            let mut ctx = crate::commons::Context::new();
            let mut a_ix: i32 = 1i32;
            let mut a_log1: i32 = 1i32;
            let mut a_x1: Vec<f32> = vec![0.0f32; 2048];
            a_x1[0] = -3.000000_f32;
            a_x1[1] = -2.500000_f32;
            a_x1[2] = 3.500000_f32;
            a_x1[3] = -2.000000_f32;
            a_x1[4] = -1.000000_f32;
            a_x1[5] = 3.750000_f32;
            a_x1[6] = -3.250000_f32;
            a_x1[7] = 1.000000_f32;
            a_x1[8] = 3.250000_f32;
            a_x1[9] = 3.500000_f32;
            a_x1[10] = 2.250000_f32;
            a_x1[11] = 1.000000_f32;
            a_x1[12] = -1.500000_f32;
            a_x1[13] = -3.000000_f32;
            a_x1[14] = 0.500000_f32;
            a_x1[15] = 3.250000_f32;
            a_x1[16] = -3.500000_f32;
            a_x1[17] = 3.250000_f32;
            a_x1[18] = 2.500000_f32;
            a_x1[19] = 2.750000_f32;
            a_x1[20] = 1.250000_f32;
            a_x1[21] = 0.250000_f32;
            a_x1[22] = -2.250000_f32;
            a_x1[23] = -3.750000_f32;
            a_x1[24] = 0.250000_f32;
            a_x1[25] = 1.500000_f32;
            a_x1[26] = -1.500000_f32;
            a_x1[27] = -3.250000_f32;
            a_x1[28] = -0.250000_f32;
            a_x1[29] = 1.500000_f32;
            a_x1[30] = -1.750000_f32;
            a_x1[31] = -1.500000_f32;
            let mut a_y1: Vec<f32> = vec![0.0f32; 2048];
            a_y1[0] = -2.750000_f32;
            a_y1[1] = 3.000000_f32;
            a_y1[2] = 3.500000_f32;
            a_y1[3] = 2.250000_f32;
            a_y1[4] = -3.250000_f32;
            a_y1[5] = -3.500000_f32;
            a_y1[6] = 1.250000_f32;
            a_y1[7] = -0.750000_f32;
            a_y1[8] = 3.000000_f32;
            a_y1[9] = 3.250000_f32;
            a_y1[10] = 1.250000_f32;
            a_y1[11] = -3.000000_f32;
            a_y1[12] = -3.500000_f32;
            a_y1[13] = 3.000000_f32;
            a_y1[14] = -0.250000_f32;
            a_y1[15] = 3.500000_f32;
            a_y1[16] = 0.250000_f32;
            a_y1[17] = 0.250000_f32;
            a_y1[18] = -2.000000_f32;
            a_y1[19] = -0.750000_f32;
            a_y1[20] = 3.500000_f32;
            a_y1[21] = 2.250000_f32;
            a_y1[22] = 3.000000_f32;
            a_y1[23] = 3.250000_f32;
            a_y1[24] = 0.250000_f32;
            a_y1[25] = 2.750000_f32;
            a_y1[26] = -0.250000_f32;
            a_y1[27] = 1.500000_f32;
            a_y1[28] = -3.500000_f32;
            a_y1[29] = -3.750000_f32;
            a_y1[30] = -3.250000_f32;
            a_y1[31] = -3.250000_f32;
            let mut a_x2: Vec<f32> = vec![0.0f32; 2048];
            a_x2[0] = 0.250000_f32;
            a_x2[1] = 2.500000_f32;
            a_x2[2] = -0.750000_f32;
            a_x2[3] = -2.000000_f32;
            a_x2[4] = 3.500000_f32;
            a_x2[5] = -1.250000_f32;
            a_x2[6] = -1.750000_f32;
            a_x2[7] = 1.750000_f32;
            a_x2[8] = 0.250000_f32;
            a_x2[9] = -3.000000_f32;
            a_x2[10] = -2.000000_f32;
            a_x2[11] = 0.750000_f32;
            a_x2[12] = -1.750000_f32;
            a_x2[13] = 2.750000_f32;
            a_x2[14] = 1.250000_f32;
            a_x2[15] = 3.000000_f32;
            a_x2[16] = 2.250000_f32;
            a_x2[17] = -1.500000_f32;
            a_x2[18] = -1.250000_f32;
            a_x2[19] = -2.250000_f32;
            a_x2[20] = 2.250000_f32;
            a_x2[21] = -2.750000_f32;
            a_x2[22] = 0.750000_f32;
            a_x2[23] = -1.250000_f32;
            a_x2[24] = 3.250000_f32;
            a_x2[25] = 2.500000_f32;
            a_x2[26] = 2.500000_f32;
            a_x2[27] = -2.500000_f32;
            a_x2[28] = -3.500000_f32;
            a_x2[29] = 1.250000_f32;
            a_x2[30] = 2.250000_f32;
            a_x2[31] = -0.750000_f32;
            let mut a_y2: Vec<f32> = vec![0.0f32; 2048];
            a_y2[0] = 0.250000_f32;
            a_y2[1] = -3.000000_f32;
            a_y2[2] = -2.250000_f32;
            a_y2[3] = -3.000000_f32;
            a_y2[4] = -2.500000_f32;
            a_y2[5] = 0.250000_f32;
            a_y2[6] = -2.750000_f32;
            a_y2[7] = 0.750000_f32;
            a_y2[8] = 1.250000_f32;
            a_y2[9] = 2.500000_f32;
            a_y2[10] = -0.750000_f32;
            a_y2[11] = 3.750000_f32;
            a_y2[12] = 3.750000_f32;
            a_y2[13] = 3.750000_f32;
            a_y2[14] = -3.000000_f32;
            a_y2[15] = 1.250000_f32;
            a_y2[16] = 3.750000_f32;
            a_y2[17] = 0.750000_f32;
            a_y2[18] = -1.000000_f32;
            a_y2[19] = -1.250000_f32;
            a_y2[20] = 3.750000_f32;
            a_y2[21] = -0.750000_f32;
            a_y2[22] = -2.750000_f32;
            a_y2[23] = -1.000000_f32;
            a_y2[24] = -1.000000_f32;
            a_y2[25] = 2.250000_f32;
            a_y2[26] = 2.000000_f32;
            a_y2[27] = -3.500000_f32;
            a_y2[28] = -1.750000_f32;
            a_y2[29] = -3.750000_f32;
            a_y2[30] = 0.750000_f32;
            a_y2[31] = 2.500000_f32;
            alg16(&mut ctx, a_ix, a_log1, &a_x1, &a_y1, &a_x2, &a_y2);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 2));
        }
        // ---- CASE 3 ----
        {
            let mut ctx = crate::commons::Context::new();
            let mut a_ix: i32 = 1i32;
            let mut a_log1: i32 = 2i32;
            let mut a_x1: Vec<f32> = vec![0.0f32; 2048];
            a_x1[0] = 1.500000_f32;
            a_x1[1] = -1.500000_f32;
            a_x1[2] = 0.250000_f32;
            a_x1[3] = 3.500000_f32;
            a_x1[4] = -0.250000_f32;
            a_x1[5] = -1.000000_f32;
            a_x1[6] = -0.250000_f32;
            a_x1[7] = 0.750000_f32;
            a_x1[8] = -3.000000_f32;
            a_x1[9] = 1.750000_f32;
            a_x1[10] = 0.750000_f32;
            a_x1[11] = 0.500000_f32;
            a_x1[12] = -0.500000_f32;
            a_x1[13] = -3.000000_f32;
            a_x1[14] = 3.500000_f32;
            a_x1[15] = 3.500000_f32;
            a_x1[16] = 0.750000_f32;
            a_x1[17] = 0.750000_f32;
            a_x1[18] = -2.750000_f32;
            a_x1[19] = 3.750000_f32;
            a_x1[20] = -0.750000_f32;
            a_x1[21] = -1.500000_f32;
            a_x1[22] = 2.500000_f32;
            a_x1[23] = -2.000000_f32;
            a_x1[24] = -2.250000_f32;
            a_x1[25] = -2.250000_f32;
            a_x1[26] = 2.500000_f32;
            a_x1[27] = 0.250000_f32;
            a_x1[28] = 0.500000_f32;
            a_x1[29] = 0.500000_f32;
            a_x1[30] = 0.750000_f32;
            a_x1[31] = 2.250000_f32;
            let mut a_y1: Vec<f32> = vec![0.0f32; 2048];
            a_y1[0] = 0.500000_f32;
            a_y1[1] = -2.000000_f32;
            a_y1[2] = 1.500000_f32;
            a_y1[3] = -3.000000_f32;
            a_y1[4] = 2.000000_f32;
            a_y1[5] = -2.000000_f32;
            a_y1[6] = -1.500000_f32;
            a_y1[7] = -2.500000_f32;
            a_y1[8] = 0.750000_f32;
            a_y1[9] = 3.750000_f32;
            a_y1[10] = -1.250000_f32;
            a_y1[11] = 3.500000_f32;
            a_y1[12] = -1.750000_f32;
            a_y1[13] = -2.250000_f32;
            a_y1[14] = 3.250000_f32;
            a_y1[15] = 1.250000_f32;
            a_y1[16] = 0.750000_f32;
            a_y1[17] = -0.250000_f32;
            a_y1[18] = -2.000000_f32;
            a_y1[19] = 3.750000_f32;
            a_y1[20] = 2.500000_f32;
            a_y1[21] = 1.250000_f32;
            a_y1[22] = -3.250000_f32;
            a_y1[23] = -2.500000_f32;
            a_y1[24] = -1.000000_f32;
            a_y1[25] = 2.000000_f32;
            a_y1[26] = -3.250000_f32;
            a_y1[27] = 1.250000_f32;
            a_y1[28] = 2.250000_f32;
            a_y1[29] = -0.250000_f32;
            a_y1[30] = 3.250000_f32;
            a_y1[31] = -0.500000_f32;
            let mut a_x2: Vec<f32> = vec![0.0f32; 2048];
            a_x2[0] = 1.500000_f32;
            a_x2[1] = 0.750000_f32;
            a_x2[2] = 0.250000_f32;
            a_x2[3] = 1.750000_f32;
            a_x2[4] = 0.500000_f32;
            a_x2[5] = -3.000000_f32;
            a_x2[6] = 3.750000_f32;
            a_x2[7] = 1.250000_f32;
            a_x2[8] = 2.250000_f32;
            a_x2[9] = 0.250000_f32;
            a_x2[10] = 2.500000_f32;
            a_x2[11] = 1.500000_f32;
            a_x2[12] = 3.250000_f32;
            a_x2[13] = -0.250000_f32;
            a_x2[14] = 1.750000_f32;
            a_x2[15] = -0.750000_f32;
            a_x2[16] = -2.500000_f32;
            a_x2[17] = 0.750000_f32;
            a_x2[18] = -0.500000_f32;
            a_x2[19] = -3.000000_f32;
            a_x2[20] = -3.250000_f32;
            a_x2[21] = 2.250000_f32;
            a_x2[22] = -1.500000_f32;
            a_x2[23] = 2.250000_f32;
            a_x2[24] = 2.000000_f32;
            a_x2[25] = 3.500000_f32;
            a_x2[26] = -2.500000_f32;
            a_x2[27] = 0.250000_f32;
            a_x2[28] = 1.250000_f32;
            a_x2[29] = 3.750000_f32;
            a_x2[30] = -0.500000_f32;
            a_x2[31] = 0.750000_f32;
            let mut a_y2: Vec<f32> = vec![0.0f32; 2048];
            a_y2[0] = -0.500000_f32;
            a_y2[1] = -1.750000_f32;
            a_y2[2] = 3.500000_f32;
            a_y2[3] = -3.250000_f32;
            a_y2[4] = 2.750000_f32;
            a_y2[5] = 3.500000_f32;
            a_y2[6] = -1.500000_f32;
            a_y2[7] = 3.750000_f32;
            a_y2[8] = 0.750000_f32;
            a_y2[9] = -3.500000_f32;
            a_y2[10] = 3.500000_f32;
            a_y2[11] = -2.000000_f32;
            a_y2[12] = -2.250000_f32;
            a_y2[13] = -3.000000_f32;
            a_y2[14] = -2.000000_f32;
            a_y2[15] = -1.250000_f32;
            a_y2[16] = -1.750000_f32;
            a_y2[17] = 1.000000_f32;
            a_y2[18] = -3.750000_f32;
            a_y2[19] = -1.250000_f32;
            a_y2[20] = -2.500000_f32;
            a_y2[21] = -3.000000_f32;
            a_y2[22] = -1.750000_f32;
            a_y2[23] = -2.750000_f32;
            a_y2[24] = -2.250000_f32;
            a_y2[25] = -1.500000_f32;
            a_y2[26] = 0.750000_f32;
            a_y2[27] = 0.500000_f32;
            a_y2[28] = -2.750000_f32;
            a_y2[29] = -0.500000_f32;
            a_y2[30] = -1.750000_f32;
            a_y2[31] = -3.500000_f32;
            alg16(&mut ctx, a_ix, a_log1, &a_x1, &a_y1, &a_x2, &a_y2);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 3));
        }
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/alg16.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
