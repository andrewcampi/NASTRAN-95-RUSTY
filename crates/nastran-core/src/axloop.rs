//! Port of `vendor/nastran95/mis/axloop.f` (`SUBROUTINE AXLOOP`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

#[allow(unused_mut, unused_variables, unused_assignments, unused_parens, clippy::all)]
/// Port of Fortran `SUBROUTINE AXLOOP`.
pub fn axloop(ctx: &mut crate::commons::Context, buf: &[f32], ibuf: &[i32], xx: f32, yy: f32, zz: f32, hc1: &mut f32, hc2: &mut f32, hc3: &mut f32) {
    let mut anx: f32 = 0.0f32;
    let mut any: f32 = 0.0f32;
    let mut anz: f32 = 0.0f32;
    let mut at1: f32 = 0.0f32;
    let mut at2: f32 = 0.0f32;
    let mut at3: f32 = 0.0f32;
    let mut br: f32 = 0.0f32;
    let mut bthe: f32 = 0.0f32;
    let mut bx: f32 = 0.0f32;
    let mut by: f32 = 0.0f32;
    let mut bz: f32 = 0.0f32;
    let mut c: f32 = 0.0f32;
    let mut costhe: f32 = 0.0f32;
    let mut cx: f32 = 0.0f32;
    let mut cy: f32 = 0.0f32;
    let mut cz: f32 = 0.0f32;
    let mut dele: f32 = 0.0f32;
    let mut delf: f32 = 0.0f32;
    let mut delte1: f32 = 0.0f32;
    let mut delte2: f32 = 0.0f32;
    let mut deltf1: f32 = 0.0f32;
    let mut deltf2: f32 = 0.0f32;
    let mut e: f32 = 0.0f32;
    let mut f: f32 = 0.0f32;
    let mut fpi: f32 = 0.0f32;
    let mut hcx: f32 = 0.0f32;
    let mut hcy: f32 = 0.0f32;
    let mut hcz: f32 = 0.0f32;
    let mut iaxi: i32 = 0i32;
    let mut icid: i32 = 0i32;
    let mut n: i32 = 0i32;
    let mut pi: f32 = 0.0f32;
    let mut piby2: f32 = 0.0f32;
    let mut r: f32 = 0.0f32;
    let mut r2: f32 = 0.0f32;
    let mut rad2: f32 = 0.0f32;
    let mut radius: f32 = 0.0f32;
    let mut realk: f32 = 0.0f32;
    let mut realk2: f32 = 0.0f32;
    let mut rpx: f32 = 0.0f32;
    let mut rpy: f32 = 0.0f32;
    let mut rpz: f32 = 0.0f32;
    let mut rx: f32 = 0.0f32;
    let mut ry: f32 = 0.0f32;
    let mut rz: f32 = 0.0f32;
    let mut sinthe: f32 = 0.0f32;
    let mut sqar2s: f32 = 0.0f32;
    let mut trpx: f32 = 0.0f32;
    let mut trpy: f32 = 0.0f32;
    let mut trpz: f32 = 0.0f32;
    let mut tx: f32 = 0.0f32;
    let mut ty: f32 = 0.0f32;
    let mut tz: f32 = 0.0f32;
    let mut x1: f32 = 0.0f32;
    let mut x2: f32 = 0.0f32;
    let mut xc: f32 = 0.0f32;
    let mut xiacpi: f32 = 0.0f32;
    let mut xiacr: f32 = 0.0f32;
    let mut xj: f32 = 0.0f32;
    let mut xn2: f32 = 0.0f32;
    let mut xn21: f32 = 0.0f32;
    let mut y1: f32 = 0.0f32;
    let mut y2: f32 = 0.0f32;
    let mut yc: f32 = 0.0f32;
    let mut z1: f32 = 0.0f32;
    let mut z2: f32 = 0.0f32;
    let mut zc: f32 = 0.0f32;
    let mut __label: i32 = 0;
    'dispatch: loop {
        match __label {
            0 => {
                pi = 3.1415926536_f32;
                piby2 = 1.5707963268_f32;
                fpi = 12.56637062_f32;
                c = 1.0_f32;
                xj = buf[etch_f77_rt::f_idx(1)];
                iaxi = ibuf[etch_f77_rt::f_idx(2)];
                x1 = buf[etch_f77_rt::f_idx(3)];
                y1 = buf[etch_f77_rt::f_idx(4)];
                z1 = buf[etch_f77_rt::f_idx(5)];
                x2 = buf[etch_f77_rt::f_idx(6)];
                y2 = buf[etch_f77_rt::f_idx(7)];
                z2 = buf[etch_f77_rt::f_idx(8)];
                xc = buf[etch_f77_rt::f_idx(9)];
                yc = buf[etch_f77_rt::f_idx(10)];
                zc = buf[etch_f77_rt::f_idx(11)];
                // FOR NOW, ICID = 0
                icid = ibuf[etch_f77_rt::f_idx(12)];
                // CHECK FOR AXISYMMETRIC PROBLEM
                if iaxi != 1 {
                    __label = 10;
                    continue 'dispatch;
                }
                xc = 0.0_f32;
                yc = 0.0_f32;
                zc = z1;
                x2 = 0.0_f32;
                y2 = x1;
                z2 = z1;
                __label = 10;
            }
            10 => {
                // DETERMINE THE DIRECTION OF THE CURRENT LOOP AXIS
                cx = x1 - xc;
                cy = y1 - yc;
                cz = z1 - zc;
                bx = x2 - xc;
                by = y2 - yc;
                bz = z2 - zc;
                // THE VECTOR AN IS NORMAL TO THE PLANE OF THE LOOP
                anx = cy*bz - cz*by;
                any = cz*bx - cx*bz;
                anz = cx*by - cy*bx;
                at1 = f32::sqrt(anx*anx + any*any + anz*anz);
                at2 = bx*bx + by*by + bz*bz;
                rad2 = cx*cx + cy*cy + cz*cz;
                radius = f32::sqrt(rad2);
                xiacpi = (xj*rad2*pi)/c;
                anx = anx/at1;
                any = any/at1;
                anz = anz/at1;
                // THE VECTOR R IS FROM THE CENTER OF LOOP TO THE FIELD POINT
                rx = xx - xc;
                ry = yy - yc;
                rz = zz - zc;
                r2 = rx*rx + ry*ry + rz*rz;
                r = f32::sqrt(r2);
                // AT (OR NEAR) CENTER OF LOOP TEST
                if r >= 0.001 {
                    __label = 218;
                    continue 'dispatch;
                }
                costhe = 1.0_f32;
                sinthe = 0.0_f32;
                sqar2s = f32::sqrt(rad2+r2);
                rx = anx;
                ry = any;
                rz = anz;
                rpx = 0.0_f32;
                rpy = 0.0_f32;
                rpz = 0.0_f32;
                __label = 220;
                continue 'dispatch;
            }
            218 => {
                rx = rx/r;
                ry = ry/r;
                rz = rz/r;
                costhe = anx*rx + any*ry + anz*rz;
                sinthe = f32::sqrt(1.0_f32 - costhe*costhe);
                // ON (OR VERY NEAR) AXIS OF LOOP TEST
                if sinthe >= 0.000001 {
                    __label = 219;
                    continue 'dispatch;
                }
                costhe = 1.0_f32;
                sinthe = 0.0_f32;
                sqar2s = f32::sqrt(rad2+r2);
                rx = anx;
                ry = any;
                rz = anz;
                rpx = 0.0_f32;
                rpy = 0.0_f32;
                rpz = 0.0_f32;
                __label = 220;
                continue 'dispatch;
            }
            219 => {
                sqar2s = f32::sqrt(rad2 + r2 + (2.0_f32*radius*r*sinthe));
                realk2 = (4.0_f32*radius*r*sinthe)/(rad2+r2+(2.0_f32*radius*r*sinthe));
                realk = f32::sqrt(realk2);
                xiacr = (xj*radius)/(c*r);
                // A CROSS R, NORMAL TO THE PLANE OF A AND R
                tx = any*rz - anz*ry;
                ty = anz*rx - anx*rz;
                tz = anx*ry - any*rx;
                // (A CROSS R) CROSS R, NORMAL TO THE PLANE OF R AND (A AND R)
                trpx = ty*rz - tz*ry;
                trpy = tz*rx - tx*rz;
                trpz = tx*ry - ty*rx;
                at3 = f32::sqrt(trpx*trpx + trpy*trpy + trpz*trpz);
                // RPERP, PERPENDICULAR TO THE VECTOR FROM THE CENTER TO THE FIELD PT
                rpx = trpx/at3;
                rpy = trpy/at3;
                rpz = trpz/at3;
                // FOR SMALL POLAR ANGLE OR SMALL RADIUS USE ALTERNATIVE APPROX.
                if realk2 < 0.0001 {
                    __label = 220;
                    continue 'dispatch;
                }
                // COMPUTE ELLIPTIC INTEGRAL OF FIRST KIND
                f = 1.0_f32;
                deltf1 = 1.0_f32;
                n = 1;
                let __do_end_143 = 15000;
                let __do_step_143 = 1;
                while (__do_step_143 > 0 && n <= __do_end_143) || (__do_step_143 < 0 && n >= __do_end_143) {
                    xn2 = 2.0_f32*((n) as f32);
                    xn21 = xn2 - 1.0_f32;
                    deltf1 = deltf1*(xn21/xn2)*realk;
                    deltf2 = deltf1*deltf1;
                    f = f + deltf2;
                    if f32::abs(deltf2/f) <= ctx.blank.get_f32(4) {
                        __label = 250;
                        continue 'dispatch;
                    }
                    n = n + __do_step_143;
                }
                delf = f32::abs(deltf2/f);
                {
                    let mut __io_args: Vec<etch_f77_rt::FmtArg> = Vec::new();
                    etch_f77_rt::push_fmt_arg(&mut __io_args, &(ctx.xmssg.get_str(7, 25)));
                    etch_f77_rt::push_fmt_arg(&mut __io_args, &(xx));
                    etch_f77_rt::push_fmt_arg(&mut __io_args, &(yy));
                    etch_f77_rt::push_fmt_arg(&mut __io_args, &(zz));
                    etch_f77_rt::push_fmt_arg(&mut __io_args, &(xc));
                    etch_f77_rt::push_fmt_arg(&mut __io_args, &(yc));
                    etch_f77_rt::push_fmt_arg(&mut __io_args, &(zc));
                    etch_f77_rt::push_fmt_arg(&mut __io_args, &(x1));
                    etch_f77_rt::push_fmt_arg(&mut __io_args, &(y1));
                    etch_f77_rt::push_fmt_arg(&mut __io_args, &(z1));
                    etch_f77_rt::push_fmt_arg(&mut __io_args, &(x2));
                    etch_f77_rt::push_fmt_arg(&mut __io_args, &(y2));
                    etch_f77_rt::push_fmt_arg(&mut __io_args, &(z2));
                    etch_f77_rt::push_fmt_arg(&mut __io_args, &(delf));
                    etch_f77_rt::push_fmt_arg(&mut __io_args, &(ctx.blank.get_f32(4)));
                    let __unit: i32 = ctx.system.get_i32(2);
                    ctx.io.write_formatted(__unit, "A25,', CONVERGENCE OF ELLIPTIC INTEGRAL IS UNCERTAIN. ',     'GRID OR INTEGRATION POINT AT COORDINATES', /5X,     1P,3E15.6,'  IS TOO CLOSE TO CURRENT LOOP WITH CENTER AT',     /5X,1P,3E15.6,' AND 2 POINTS AT ',1P,3E15.6, /5X,4HAND ,1P,     3E15.6,' COMPUTATIONS WILL CONTINUE WITH LAST VALUES', /5X,     'CONVERGENCE VALUE WAS ',1P,E15.6,     ' CONVERGENCE CRITERION IS ',1P,E15.6", &__io_args);
                }
                __label = 250;
            }
            250 => {
                f = piby2*f;
                // COMPUTE ELLIPTIC INTEGRAL OF SECOND KIND
                e = 1.0_f32;
                delte1 = 1.0_f32;
                n = 1;
                let __do_end_166 = 15000;
                let __do_step_166 = 1;
                while (__do_step_166 > 0 && n <= __do_end_166) || (__do_step_166 < 0 && n >= __do_end_166) {
                    xn2 = 2.0_f32*((n) as f32);
                    xn21 = xn2-1.0_f32;
                    delte1 = delte1*(xn21/xn2)*realk;
                    delte2 = (delte1*delte1)/xn21;
                    e = e - delte2;
                    if f32::abs(delte2/e) <= 0.000001 {
                        __label = 270;
                        continue 'dispatch;
                    }
                    n = n + __do_step_166;
                }
                dele = f32::abs(delte2/e);
                {
                    let mut __io_args: Vec<etch_f77_rt::FmtArg> = Vec::new();
                    etch_f77_rt::push_fmt_arg(&mut __io_args, &(ctx.xmssg.get_str(7, 25)));
                    etch_f77_rt::push_fmt_arg(&mut __io_args, &(xx));
                    etch_f77_rt::push_fmt_arg(&mut __io_args, &(yy));
                    etch_f77_rt::push_fmt_arg(&mut __io_args, &(zz));
                    etch_f77_rt::push_fmt_arg(&mut __io_args, &(xc));
                    etch_f77_rt::push_fmt_arg(&mut __io_args, &(yc));
                    etch_f77_rt::push_fmt_arg(&mut __io_args, &(zc));
                    etch_f77_rt::push_fmt_arg(&mut __io_args, &(x1));
                    etch_f77_rt::push_fmt_arg(&mut __io_args, &(y1));
                    etch_f77_rt::push_fmt_arg(&mut __io_args, &(z1));
                    etch_f77_rt::push_fmt_arg(&mut __io_args, &(x2));
                    etch_f77_rt::push_fmt_arg(&mut __io_args, &(y2));
                    etch_f77_rt::push_fmt_arg(&mut __io_args, &(z2));
                    etch_f77_rt::push_fmt_arg(&mut __io_args, &(dele));
                    let __unit: i32 = ctx.system.get_i32(2);
                    ctx.io.write_formatted(__unit, "A25,', CONVERGENCE OF ELLIPTIC INTEGRAL IS UNCERTAIN. ',     'GRID OR INTEGRATION POINT AT COORDINATES', /5X,     1P,3E15.6,'  IS TOO CLOSE TO CURRENT LOOP WITH CENTER AT',     /5X,1P,3E15.6,' AND 2 POINTS AT ',1P,3E15.6, /5X,4HAND ,1P,     3E15.6,' COMPUTATIONS WILL CONTINUE WITH LAST VALUES', /5X,     'CONVERGENCE VALUE WAS ',1P,E15.6,     ' CONVERGENCE CRITERION IS ',1P,E15.6", &__io_args);
                }
                __label = 270;
            }
            270 => {
                e = piby2*e;
                // COMPUTE THE RADIAL COMPONENT OF THE MAGNETIC FIELD
                br = xiacr*(costhe/sinthe)*(e/sqar2s)*(realk2/(1.0_f32-realk2));
                // COMPUTE THE POLAR COMPONENT OF THE MAGNETIC FIELD
                bthe = xiacr*(1.0_f32/(sqar2s*radius*r*sinthe))* (((((2.0_f32*r2)-((r2+(radius*r*sinthe))*realk2))/ (1.0_f32-realk2))*e)-(2.0_f32*r2*f));
                // GO TO THE RESOLUTION OF FIELD COMPONENTS
                __label = 230;
                continue 'dispatch;
            }
            220 => {
                // ALTERNATIVE APPROXIMATION FOR SMALL K**2
                // COMPUTE THE RADIAL COMPONENT OF THE MAGNETIC FIELD
                br = xiacpi*costhe*(((2.0_f32*rad2)+(2.0_f32*r2)+(radius*r*sinthe))/ ((sqar2s).powi(5)));
                // COMPUTE THE POLAR COMPONENT OF THE MAGNETIC FIELD
                bthe = -xiacpi*sinthe* (((2.0_f32*rad2)-r2+(radius*r*sinthe))/((sqar2s).powi(5)));
                __label = 230;
            }
            230 => {
                // RESOLVE MAGNETIC FIELD COMPONENTS INTO RECTANGULAR COMPONENTS
                hcx = rx*br + rpx*bthe;
                hcy = ry*br + rpy*bthe;
                hcz = rz*br + rpz*bthe;
                (*hc1) = hcx/fpi;
                (*hc2) = hcy/fpi;
                (*hc3) = hcz/fpi;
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
    fn axloop_matches_gfortran_oracle_bit_exact() {
        let mut out = String::new();
        // ---- CASE 1 ----
        {
            let mut ctx = crate::commons::Context::new();
            ctx.blank = etch_f77_rt::WordBuf::new(2048);
            ctx.blank.set_i32(1, 2);
            ctx.blank.set_i32(2, 3);
            ctx.blank.set_i32(3, 4);
            ctx.blank.set_i32(4, 1);
            ctx.blank.set_i32(5, 2);
            ctx.blank.set_i32(6, 3);
            ctx.blank.set_i32(7, 4);
            ctx.blank.set_i32(8, 1);
            ctx.blank.set_i32(9, 2);
            ctx.blank.set_i32(10, 3);
            ctx.blank.set_i32(11, 4);
            ctx.blank.set_i32(12, 1);
            ctx.blank.set_i32(13, 2);
            ctx.blank.set_i32(14, 3);
            ctx.blank.set_i32(15, 4);
            ctx.blank.set_i32(16, 1);
            ctx.system = etch_f77_rt::WordBuf::new(2048);
            ctx.system.set_i32(2, 6);
            ctx.system.set_i32(46, 30030011);
            ctx.system.set_i32(47, 40060022);
            ctx.system.set_i32(48, 50090030);
            ctx.system.set_i32(49, 20120041);
            ctx.system.set_i32(50, 30150002);
            ctx.system.set_i32(51, 40180010);
            ctx.system.set_i32(52, 50210021);
            ctx.system.set_i32(53, 20240032);
            ctx.system.set_i32(54, 30270040);
            ctx.xmssg = etch_f77_rt::WordBuf::new(2048);
            ctx.xmssg.set_i32(1, 2);
            ctx.xmssg.set_i32(2, 3);
            ctx.xmssg.set_i32(3, 4);
            ctx.xmssg.set_i32(4, 1);
            ctx.xmssg.set_i32(5, 2);
            ctx.xmssg.set_i32(6, 3);
            ctx.xmssg.set_i32(7, 4);
            ctx.xmssg.set_i32(8, 1);
            ctx.xmssg.set_i32(9, 2);
            ctx.xmssg.set_i32(10, 3);
            ctx.xmssg.set_i32(11, 4);
            ctx.xmssg.set_i32(12, 1);
            ctx.xmssg.set_i32(13, 2);
            ctx.xmssg.set_i32(14, 3);
            ctx.xmssg.set_i32(15, 4);
            ctx.xmssg.set_i32(16, 1);
            let mut a_buf: [f32; 50] = [0.0f32; 50];
            a_buf[0] = 1.000000_f32;
            a_buf[1] = 3.500000_f32;
            a_buf[2] = -1.250000_f32;
            a_buf[3] = 0.250000_f32;
            a_buf[4] = -1.250000_f32;
            a_buf[5] = -1.500000_f32;
            a_buf[6] = -0.500000_f32;
            a_buf[7] = 0.750000_f32;
            a_buf[8] = 3.750000_f32;
            a_buf[9] = 1.750000_f32;
            a_buf[10] = 0.250000_f32;
            a_buf[11] = -3.000000_f32;
            a_buf[12] = 3.750000_f32;
            a_buf[13] = 2.500000_f32;
            a_buf[14] = 0.250000_f32;
            a_buf[15] = -2.750000_f32;
            a_buf[16] = 0.750000_f32;
            a_buf[17] = -0.250000_f32;
            a_buf[18] = 3.500000_f32;
            a_buf[19] = 1.250000_f32;
            a_buf[20] = 0.250000_f32;
            a_buf[21] = 3.000000_f32;
            a_buf[22] = 1.250000_f32;
            a_buf[23] = -1.250000_f32;
            a_buf[24] = -2.500000_f32;
            a_buf[25] = -3.000000_f32;
            a_buf[26] = -2.750000_f32;
            a_buf[27] = 3.250000_f32;
            a_buf[28] = 0.750000_f32;
            a_buf[29] = 1.750000_f32;
            a_buf[30] = -1.500000_f32;
            a_buf[31] = -2.250000_f32;
            let mut a_ibuf: [i32; 50] = [0i32; 50];
            a_ibuf[0] = 1i32;
            a_ibuf[1] = 2i32;
            a_ibuf[2] = 3i32;
            a_ibuf[3] = 4i32;
            a_ibuf[4] = 1i32;
            a_ibuf[5] = 2i32;
            a_ibuf[6] = 3i32;
            a_ibuf[7] = 4i32;
            a_ibuf[8] = 1i32;
            a_ibuf[9] = 2i32;
            a_ibuf[10] = 3i32;
            a_ibuf[11] = 4i32;
            a_ibuf[12] = 1i32;
            a_ibuf[13] = 2i32;
            a_ibuf[14] = 3i32;
            a_ibuf[15] = 4i32;
            a_ibuf[16] = 1i32;
            a_ibuf[17] = 2i32;
            a_ibuf[18] = 3i32;
            a_ibuf[19] = 4i32;
            a_ibuf[20] = 1i32;
            a_ibuf[21] = 2i32;
            a_ibuf[22] = 3i32;
            a_ibuf[23] = 4i32;
            a_ibuf[24] = 1i32;
            a_ibuf[25] = 2i32;
            a_ibuf[26] = 3i32;
            a_ibuf[27] = 4i32;
            a_ibuf[28] = 1i32;
            a_ibuf[29] = 2i32;
            a_ibuf[30] = 3i32;
            a_ibuf[31] = 4i32;
            let mut a_xx: f32 = 0.500000_f32;
            let mut a_yy: f32 = 1.250000_f32;
            let mut a_zz: f32 = -0.750000_f32;
            let mut a_hc1: f32 = 1.500000_f32;
            let mut a_hc2: f32 = -3.250000_f32;
            let mut a_hc3: f32 = 0.750000_f32;
            axloop(&mut ctx, &a_buf, &a_ibuf, a_xx, a_yy, a_zz, &mut a_hc1, &mut a_hc2, &mut a_hc3);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 1));
            out.push_str(&format!("     HC1({:4})={:08X}\n", 1, a_hc1.to_bits()));
            out.push_str(&format!("     HC2({:4})={:08X}\n", 1, a_hc2.to_bits()));
            out.push_str(&format!("     HC3({:4})={:08X}\n", 1, a_hc3.to_bits()));
            for w in 1..=2048i32 {
                let v = ctx.blank.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("   BLANK({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.system.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  SYSTEM({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.xmssg.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("   XMSSG({:4})={:08X}\n", w, v as u32));
                }
            }
        }
        // ---- CASE 2 ----
        {
            let mut ctx = crate::commons::Context::new();
            ctx.blank = etch_f77_rt::WordBuf::new(2048);
            ctx.blank.set_i32(1, 1);
            ctx.blank.set_i32(2, 2);
            ctx.blank.set_i32(3, 3);
            ctx.blank.set_i32(4, 4);
            ctx.blank.set_i32(5, 1);
            ctx.blank.set_i32(6, 2);
            ctx.blank.set_i32(7, 3);
            ctx.blank.set_i32(8, 4);
            ctx.blank.set_i32(9, 1);
            ctx.blank.set_i32(10, 2);
            ctx.blank.set_i32(11, 3);
            ctx.blank.set_i32(12, 4);
            ctx.blank.set_i32(13, 1);
            ctx.blank.set_i32(14, 2);
            ctx.blank.set_i32(15, 3);
            ctx.blank.set_i32(16, 4);
            ctx.system = etch_f77_rt::WordBuf::new(2048);
            ctx.system.set_i32(2, 6);
            ctx.system.set_i32(46, 40030021);
            ctx.system.set_i32(47, 50060032);
            ctx.system.set_i32(48, 20090040);
            ctx.system.set_i32(49, 30120001);
            ctx.system.set_i32(50, 40150012);
            ctx.system.set_i32(51, 50180020);
            ctx.system.set_i32(52, 20210031);
            ctx.system.set_i32(53, 30240042);
            ctx.system.set_i32(54, 40270000);
            ctx.xmssg = etch_f77_rt::WordBuf::new(2048);
            ctx.xmssg.set_i32(1, 1);
            ctx.xmssg.set_i32(2, 2);
            ctx.xmssg.set_i32(3, 3);
            ctx.xmssg.set_i32(4, 4);
            ctx.xmssg.set_i32(5, 1);
            ctx.xmssg.set_i32(6, 2);
            ctx.xmssg.set_i32(7, 3);
            ctx.xmssg.set_i32(8, 4);
            ctx.xmssg.set_i32(9, 1);
            ctx.xmssg.set_i32(10, 2);
            ctx.xmssg.set_i32(11, 3);
            ctx.xmssg.set_i32(12, 4);
            ctx.xmssg.set_i32(13, 1);
            ctx.xmssg.set_i32(14, 2);
            ctx.xmssg.set_i32(15, 3);
            ctx.xmssg.set_i32(16, 4);
            let mut a_buf: [f32; 50] = [0.0f32; 50];
            a_buf[0] = -3.000000_f32;
            a_buf[1] = 0.500000_f32;
            a_buf[2] = 1.500000_f32;
            a_buf[3] = 3.000000_f32;
            a_buf[4] = 3.250000_f32;
            a_buf[5] = 3.250000_f32;
            a_buf[6] = 2.250000_f32;
            a_buf[7] = 1.000000_f32;
            a_buf[8] = -2.750000_f32;
            a_buf[9] = 3.000000_f32;
            a_buf[10] = 2.750000_f32;
            a_buf[11] = 3.750000_f32;
            a_buf[12] = -1.000000_f32;
            a_buf[13] = -3.250000_f32;
            a_buf[14] = 2.250000_f32;
            a_buf[15] = 3.000000_f32;
            a_buf[16] = 2.000000_f32;
            a_buf[17] = 3.250000_f32;
            a_buf[18] = -3.000000_f32;
            a_buf[19] = 0.500000_f32;
            a_buf[20] = 0.500000_f32;
            a_buf[21] = 2.500000_f32;
            a_buf[22] = -0.500000_f32;
            a_buf[23] = -3.750000_f32;
            a_buf[24] = -1.250000_f32;
            a_buf[25] = -1.500000_f32;
            a_buf[26] = -0.250000_f32;
            a_buf[27] = 3.750000_f32;
            a_buf[28] = -3.750000_f32;
            a_buf[29] = -2.250000_f32;
            a_buf[30] = -3.000000_f32;
            a_buf[31] = 3.500000_f32;
            let mut a_ibuf: [i32; 50] = [0i32; 50];
            a_ibuf[0] = 4i32;
            a_ibuf[1] = 1i32;
            a_ibuf[2] = 2i32;
            a_ibuf[3] = 3i32;
            a_ibuf[4] = 4i32;
            a_ibuf[5] = 1i32;
            a_ibuf[6] = 2i32;
            a_ibuf[7] = 3i32;
            a_ibuf[8] = 4i32;
            a_ibuf[9] = 1i32;
            a_ibuf[10] = 2i32;
            a_ibuf[11] = 3i32;
            a_ibuf[12] = 4i32;
            a_ibuf[13] = 1i32;
            a_ibuf[14] = 2i32;
            a_ibuf[15] = 3i32;
            a_ibuf[16] = 4i32;
            a_ibuf[17] = 1i32;
            a_ibuf[18] = 2i32;
            a_ibuf[19] = 3i32;
            a_ibuf[20] = 4i32;
            a_ibuf[21] = 1i32;
            a_ibuf[22] = 2i32;
            a_ibuf[23] = 3i32;
            a_ibuf[24] = 4i32;
            a_ibuf[25] = 1i32;
            a_ibuf[26] = 2i32;
            a_ibuf[27] = 3i32;
            a_ibuf[28] = 4i32;
            a_ibuf[29] = 1i32;
            a_ibuf[30] = 2i32;
            a_ibuf[31] = 3i32;
            let mut a_xx: f32 = 3.750000_f32;
            let mut a_yy: f32 = -3.500000_f32;
            let mut a_zz: f32 = 1.250000_f32;
            let mut a_hc1: f32 = 2.750000_f32;
            let mut a_hc2: f32 = 1.500000_f32;
            let mut a_hc3: f32 = 0.750000_f32;
            axloop(&mut ctx, &a_buf, &a_ibuf, a_xx, a_yy, a_zz, &mut a_hc1, &mut a_hc2, &mut a_hc3);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 2));
            out.push_str(&format!("     HC1({:4})={:08X}\n", 1, a_hc1.to_bits()));
            out.push_str(&format!("     HC2({:4})={:08X}\n", 1, a_hc2.to_bits()));
            out.push_str(&format!("     HC3({:4})={:08X}\n", 1, a_hc3.to_bits()));
            for w in 1..=2048i32 {
                let v = ctx.blank.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("   BLANK({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.system.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  SYSTEM({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.xmssg.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("   XMSSG({:4})={:08X}\n", w, v as u32));
                }
            }
        }
        // ---- CASE 3 ----
        {
            let mut ctx = crate::commons::Context::new();
            ctx.blank = etch_f77_rt::WordBuf::new(2048);
            ctx.blank.set_i32(1, 4);
            ctx.blank.set_i32(2, 1);
            ctx.blank.set_i32(3, 2);
            ctx.blank.set_i32(4, 3);
            ctx.blank.set_i32(5, 4);
            ctx.blank.set_i32(6, 1);
            ctx.blank.set_i32(7, 2);
            ctx.blank.set_i32(8, 3);
            ctx.blank.set_i32(9, 4);
            ctx.blank.set_i32(10, 1);
            ctx.blank.set_i32(11, 2);
            ctx.blank.set_i32(12, 3);
            ctx.blank.set_i32(13, 4);
            ctx.blank.set_i32(14, 1);
            ctx.blank.set_i32(15, 2);
            ctx.blank.set_i32(16, 3);
            ctx.system = etch_f77_rt::WordBuf::new(2048);
            ctx.system.set_i32(2, 6);
            ctx.system.set_i32(46, 50030031);
            ctx.system.set_i32(47, 20060042);
            ctx.system.set_i32(48, 30090000);
            ctx.system.set_i32(49, 40120011);
            ctx.system.set_i32(50, 50150022);
            ctx.system.set_i32(51, 20180030);
            ctx.system.set_i32(52, 30210041);
            ctx.system.set_i32(53, 40240002);
            ctx.system.set_i32(54, 50270010);
            ctx.xmssg = etch_f77_rt::WordBuf::new(2048);
            ctx.xmssg.set_i32(1, 4);
            ctx.xmssg.set_i32(2, 1);
            ctx.xmssg.set_i32(3, 2);
            ctx.xmssg.set_i32(4, 3);
            ctx.xmssg.set_i32(5, 4);
            ctx.xmssg.set_i32(6, 1);
            ctx.xmssg.set_i32(7, 2);
            ctx.xmssg.set_i32(8, 3);
            ctx.xmssg.set_i32(9, 4);
            ctx.xmssg.set_i32(10, 1);
            ctx.xmssg.set_i32(11, 2);
            ctx.xmssg.set_i32(12, 3);
            ctx.xmssg.set_i32(13, 4);
            ctx.xmssg.set_i32(14, 1);
            ctx.xmssg.set_i32(15, 2);
            ctx.xmssg.set_i32(16, 3);
            let mut a_buf: [f32; 50] = [0.0f32; 50];
            a_buf[0] = 0.750000_f32;
            a_buf[1] = 3.750000_f32;
            a_buf[2] = -2.500000_f32;
            a_buf[3] = -2.000000_f32;
            a_buf[4] = -1.500000_f32;
            a_buf[5] = 3.250000_f32;
            a_buf[6] = 0.250000_f32;
            a_buf[7] = -2.750000_f32;
            a_buf[8] = -2.000000_f32;
            a_buf[9] = 3.750000_f32;
            a_buf[10] = 2.750000_f32;
            a_buf[11] = -2.500000_f32;
            a_buf[12] = -0.250000_f32;
            a_buf[13] = 0.500000_f32;
            a_buf[14] = 2.000000_f32;
            a_buf[15] = 1.000000_f32;
            a_buf[16] = -3.250000_f32;
            a_buf[17] = 2.500000_f32;
            a_buf[18] = 1.750000_f32;
            a_buf[19] = 1.750000_f32;
            a_buf[20] = -0.750000_f32;
            a_buf[21] = 0.250000_f32;
            a_buf[22] = -1.750000_f32;
            a_buf[23] = 3.500000_f32;
            a_buf[24] = 0.250000_f32;
            a_buf[25] = 0.250000_f32;
            a_buf[26] = -3.000000_f32;
            a_buf[27] = 0.750000_f32;
            a_buf[28] = 0.250000_f32;
            a_buf[29] = 2.750000_f32;
            a_buf[30] = -0.250000_f32;
            a_buf[31] = -0.500000_f32;
            let mut a_ibuf: [i32; 50] = [0i32; 50];
            a_ibuf[0] = 3i32;
            a_ibuf[1] = 4i32;
            a_ibuf[2] = 1i32;
            a_ibuf[3] = 2i32;
            a_ibuf[4] = 3i32;
            a_ibuf[5] = 4i32;
            a_ibuf[6] = 1i32;
            a_ibuf[7] = 2i32;
            a_ibuf[8] = 3i32;
            a_ibuf[9] = 4i32;
            a_ibuf[10] = 1i32;
            a_ibuf[11] = 2i32;
            a_ibuf[12] = 3i32;
            a_ibuf[13] = 4i32;
            a_ibuf[14] = 1i32;
            a_ibuf[15] = 2i32;
            a_ibuf[16] = 3i32;
            a_ibuf[17] = 4i32;
            a_ibuf[18] = 1i32;
            a_ibuf[19] = 2i32;
            a_ibuf[20] = 3i32;
            a_ibuf[21] = 4i32;
            a_ibuf[22] = 1i32;
            a_ibuf[23] = 2i32;
            a_ibuf[24] = 3i32;
            a_ibuf[25] = 4i32;
            a_ibuf[26] = 1i32;
            a_ibuf[27] = 2i32;
            a_ibuf[28] = 3i32;
            a_ibuf[29] = 4i32;
            a_ibuf[30] = 1i32;
            a_ibuf[31] = 2i32;
            let mut a_xx: f32 = 0.500000_f32;
            let mut a_yy: f32 = 3.500000_f32;
            let mut a_zz: f32 = 3.500000_f32;
            let mut a_hc1: f32 = -0.750000_f32;
            let mut a_hc2: f32 = -2.250000_f32;
            let mut a_hc3: f32 = -2.250000_f32;
            axloop(&mut ctx, &a_buf, &a_ibuf, a_xx, a_yy, a_zz, &mut a_hc1, &mut a_hc2, &mut a_hc3);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 3));
            out.push_str(&format!("     HC1({:4})={:08X}\n", 1, a_hc1.to_bits()));
            out.push_str(&format!("     HC2({:4})={:08X}\n", 1, a_hc2.to_bits()));
            out.push_str(&format!("     HC3({:4})={:08X}\n", 1, a_hc3.to_bits()));
            for w in 1..=2048i32 {
                let v = ctx.blank.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("   BLANK({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.system.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  SYSTEM({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.xmssg.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("   XMSSG({:4})={:08X}\n", w, v as u32));
                }
            }
        }
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/axloop.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
