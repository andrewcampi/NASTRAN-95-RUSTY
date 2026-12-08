//! Port of `vendor/nastran95/mis/int2a8.f` (`SUBROUTINE INT2A8`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

#[allow(unused_mut, unused_variables, unused_assignments, unused_parens, clippy::all)]
fn int2a8_impl(__entry: i32, ctx: &mut crate::commons::Context, x: &[f32], a8: &mut [i32], k8: &mut [etch_f77_rt::FStr]) -> i32 {
    let mut __eq_0 = etch_f77_rt::WordBuf::new(16);
    let mut __eq_1 = etch_f77_rt::WordBuf::new(16);
    let mut __eq_2 = etch_f77_rt::WordBuf::new(16);
    __eq_0.set_str_bytes(0, 8, &etch_f77_rt::FStr::from_str(8, "T"));
    __eq_1.set_str_bytes(0, 10, &etch_f77_rt::FStr::from_str(10, "1234567890"));
    let mut absx: f32 = 0.0f32;
    let mut ib: etch_f77_rt::FStr = etch_f77_rt::FStr::from_str(1, " ");
    let mut im: etch_f77_rt::FStr = etch_f77_rt::FStr::from_str(1, "-");
    let mut int: i32 = 0i32;
    let mut ip: etch_f77_rt::FStr = etch_f77_rt::FStr::from_str(1, "+");
    let mut ip1: i32 = 0i32;
    let mut ip110: i32 = 0i32;
    let mut ix: i32 = 0i32;
    let mut j: i32 = 0i32;
    let mut ll: i32 = 0i32;
    let mut lu: i32 = 0i32;
    let mut n: i32 = 0i32;
    let mut n1: i32 = 0i32;
    let mut nn: i32 = 0i32;
    let mut np1: i32 = 0i32;
    let mut np10: i32 = 0i32;
    let mut nt: i32 = 0i32;
    let mut power: i32 = 0i32;
    let mut pt: etch_f77_rt::FStr = etch_f77_rt::FStr::from_str(1, ".");
    let mut xll: f32 = 0.0f32;
    let mut xlu: f32 = 0.0f32;
    let mut zero: etch_f77_rt::FStr = etch_f77_rt::FStr::from_str(8, "0");
    let mut zerox: etch_f77_rt::FStr = etch_f77_rt::FStr::from_str(8, "0.0");
    let mut __label: i32 = __entry;
    'dispatch: loop {
        match __label {
            0 => {
                // THESE ROUTINES ENCODE AN INTEGER OR F.P. NUMBER IN X, TO AN 8-BYTE
                // BCD WORD IN A8, OR AN 8-CHARACTER WORD IN K8, LEFT ADJUSTED.
                // WITH MAXIMUM NUMBERS OF DIGITS SQUEEZED INTO THE 8-BYTE FORMAT.
                // ENTRY POINT    INT 2 A8  (INTEGER-BCD VERSION)
                // INT 2 K8  (INTEGER-CHARACTER VERSION)
                // FP  2 A8  (REAL-BCD VERSION)
                // FP  2 K8  (REAL-CHARACTER VERSION)
                // WRITTEN BY G.CHAN/UNISYS IN AUG. 1985
                // PARTICULARLY FOR XREAD ROUTINE, IN SUPPORT OF ITS NEW FREE-FIELD
                // INPUT FORMAT.
                // THIS ROUTINE IS MACHINE INDEPENDENT
                nt = 1;
                __label = 100;
                continue 'dispatch;
            }
            3000000 => {
                // =====================
                nt = -1;
                __label = 100;
                continue 'dispatch;
            }
            3000001 => {
                // ====================
                nt = 2;
                __label = 100;
                continue 'dispatch;
            }
            3000002 => {
                // ======================
                nt = -2;
                __label = 100;
            }
            100 => {
                int = i32::abs(nt);
                j = 1;
                let __do_end_50 = 8;
                let __do_step_50 = 1;
                while (__do_step_50 > 0 && j <= __do_end_50) || (__do_step_50 < 0 && j >= __do_end_50) {
                    { let __boff = ((1 - 1) * 4) + (((j) - 1)) * 1; let __rhs = (ip).as_ref().clone(); __eq_0.set_str_bytes(__boff, 1, &__rhs); }
                    j = j + __do_step_50;
                }
                { let __boff = ((1 - 1) * 4) + (((9) - 1)) * 1; let __rhs = (ib).as_ref().clone(); __eq_0.set_str_bytes(__boff, 1, &__rhs); }
                { let __boff = ((1 - 1) * 4) + (((10) - 1)) * 1; let __rhs = (ib).as_ref().clone(); __eq_0.set_str_bytes(__boff, 1, &__rhs); }
                if int != 1 {
                    __label = 200;
                    continue 'dispatch;
                }
                // INTEGER
                lu = 8;
                n = 0;
                __eq_2.set_f32(1, x[etch_f77_rt::f_idx(1)]);
                ix = i32::abs(__eq_2.get_i32(1));
                xll = ((ix) as f32) + 0.01_f32;
                absx = f32::abs(xll);
                nn = 0;
                if __eq_2.get_i32(1) >= 0 && ix < etch_f77_rt::pow_i32(10, 8) {
                    __label = 140;
                    continue 'dispatch;
                }
                if __eq_2.get_i32(1) < 0 && ix < etch_f77_rt::pow_i32(10, 7) {
                    __label = 140;
                    continue 'dispatch;
                }
                return 1;
            }
            140 => {
                match etch_f77_rt::arith_cmp(__eq_2.get_i32(1)) {
                    -1 => { __label = 210; }
                    0 => { __label = 150; }
                    _ => { __label = 220; }
                }
                continue 'dispatch;
            }
            150 => {
                { let __rhs = (zero).as_ref().clone(); __eq_0.set_str_bytes((1 - 1) * 4, 8, &__rhs); }
                __label = 310;
                continue 'dispatch;
            }
            160 => {
                { let __rhs = (zerox).as_ref().clone(); __eq_0.set_str_bytes((1 - 1) * 4, 8, &__rhs); }
                __label = 310;
                continue 'dispatch;
            }
            200 => {
                // F.P. NUMBER
                absx = f32::abs(x[etch_f77_rt::f_idx(1)]);
                if absx < 1.0e-20_f32 {
                    __label = 160;
                    continue 'dispatch;
                }
                absx = absx*(1.0_f32+1.0e-20_f32);
                lu = 7;
                ll = -3;
                n = 0;
                if x[etch_f77_rt::f_idx(1)] > 0.0 {
                    __label = 220;
                    continue 'dispatch;
                }
                lu = lu - 1;
                ll = ll + 1;
                __label = 210;
            }
            210 => {
                n = 1;
                { let __boff = ((1 - 1) * 4) + (((1) - 1)) * 1; let __rhs = (im).as_ref().clone(); __eq_0.set_str_bytes(__boff, 1, &__rhs); }
                __label = 220;
            }
            220 => {
                n1 = n;
                if int == 1 {
                    __label = 240;
                    continue 'dispatch;
                }
                xll = f32::log10(absx);
                if xll < 0.0 {
                    xll = xll - 0.99998_f32;
                }
                if xll > 0.0 {
                    xll = xll + 0.00002_f32;
                }
                power = ((xll) as i32);
                np1 = power + 1;
                ip1 = i32::abs(np1);
                xlu = (10.0_f32).powi(lu);
                xll = (10.0_f32).powi(ll);
                if absx < xll || absx > xlu {
                    __label = 400;
                    continue 'dispatch;
                }
                __label = 230;
            }
            230 => {
                // F.P. NUMBER IS SQUEEZED INTO AN EIGHT DIGIT F FORMAT, IF
                // X IS BETWWEN 10**-3 AND 10**7 AND X IS POSITUVE, OR
                // BETWWEN 10**-2 AND 10**6 AND X IS NEGATIVE,
                if ip1 >= 10 {
                    lu = lu - 1;
                }
                if np1 == -1 {
                    lu = lu + 1;
                }
                nn = lu - np1;
                if int == 2 && nn > 7 {
                    nn = 7;
                }
                ix = (((absx*(10.0_f32).powi(nn)) as i32)) as i32;
                __label = 240;
            }
            240 => {
                lu = lu - 1;
                if lu < 0 && int == 3 {
                    __label = 420;
                    continue 'dispatch;
                }
                if lu < 0 && n == 7 {
                    __label = 260;
                    continue 'dispatch;
                }
                power = etch_f77_rt::pow_i32(10, lu);
                if power == 0 {
                    power = 1;
                }
                j = ix/power;
                if j >= 10 {
                    __label = 240;
                    continue 'dispatch;
                }
                ix = etch_f77_rt::f_mod_i32(ix, power);
                match etch_f77_rt::arith_cmp(lu-nn+1) {
                    -1 => { __label = 280; }
                    0 => { __label = 250; }
                    _ => { __label = 270; }
                }
                continue 'dispatch;
            }
            250 => {
                if int == 3 {
                    __label = 420;
                    continue 'dispatch;
                }
                __label = 260;
            }
            260 => {
                n = n + 1;
                { let __boff = ((1 - 1) * 4) + (((n) - 1)) * 1; let __rhs = (pt).as_ref().clone(); __eq_0.set_str_bytes(__boff, 1, &__rhs); }
                if n >= 8 {
                    __label = 290;
                    continue 'dispatch;
                }
                __label = 270;
            }
            270 => {
                if j == 0 && n <= n1 {
                    match int {
                        1 => { __label = 240; continue 'dispatch; }
                        2 => { __label = 280; continue 'dispatch; }
                        3 => { __label = 280; continue 'dispatch; }
                        _ => {}
                    }
                }
                __label = 280;
            }
            280 => {
                if j == 0 {
                    j = 10;
                }
                n = n + 1;
                { let __boff = ((1 - 1) * 4) + (((n) - 1)) * 1; let __rhs = (__eq_1.get_str_bytes(((1 - 1) * 4) + (((j) - 1)) * 1, 1)).as_ref().clone(); __eq_0.set_str_bytes(__boff, 1, &__rhs); }
                if lu == 0 && int == 1 {
                    __label = 350;
                    continue 'dispatch;
                }
                if n < 8 {
                    __label = 240;
                    continue 'dispatch;
                }
                __label = 290;
            }
            290 => {
                j = 1;
                let __do_end_128 = 8;
                let __do_step_128 = 1;
                while (__do_step_128 > 0 && j <= __do_end_128) || (__do_step_128 < 0 && j >= __do_end_128) {
                    if __eq_0.get_str_bytes(((1 - 1) * 4) + (((n) - 1)) * 1, 1) == pt {
                        __label = 310;
                        continue 'dispatch;
                    }
                    if __eq_0.get_str_bytes(((1 - 1) * 4) + (((n) - 1)) * 1, 1) != __eq_1.get_str_bytes(((1 - 1) * 4) + (((10) - 1)) * 1, 1) {
                        __label = 310;
                        continue 'dispatch;
                    }
                    { let __boff = ((1 - 1) * 4) + (((n) - 1)) * 1; let __rhs = (ib).as_ref().clone(); __eq_0.set_str_bytes(__boff, 1, &__rhs); }
                    n = n - 1;
                    j = j + __do_step_128;
                }
                __label = 310;
            }
            310 => {
                match etch_f77_rt::arith_cmp(nt) {
                    -1 => { __label = 320; }
                    0 => { __label = 440; }
                    _ => { __label = 330; }
                }
                continue 'dispatch;
            }
            320 => {
                { let __rhs = (__eq_0.get_str(1, 8)).as_ref().clone(); k8[etch_f77_rt::f_idx(1)].assign(&__rhs); }
                __label = 440;
                continue 'dispatch;
            }
            330 => {
                if ctx.machin.get_i32(1) != 4 {
                    {
                        let __stg_w_0: i32 = 1i32;
                        let mut __stg_0 = __eq_0.get_str(__stg_w_0, 8);
                        crate::khrbcd::khrbc2(&mut __stg_0, &mut a8[etch_f77_rt::f_idx(1)..]);
                        __eq_0.set_str_bytes((__stg_w_0 - 1) * 4, 8, &__stg_0);
                    }
                }
                // WKBD IF (MACH .EQ. 4) A8(1) = ISWAP(TEMP10)
                // IF (NCPW .GE. 8) A8(2) = LSHIFT(A8(1),4*NBPC)
                __label = 440;
                continue 'dispatch;
            }
            350 => {
                n = n + 1;
                if n > 8 {
                    __label = 310;
                    continue 'dispatch;
                }
                j = n;
                let __do_end_144 = 8;
                let __do_step_144 = 1;
                while (__do_step_144 > 0 && j <= __do_end_144) || (__do_step_144 < 0 && j >= __do_end_144) {
                    { let __boff = ((1 - 1) * 4) + (((j) - 1)) * 1; let __rhs = (ib).as_ref().clone(); __eq_0.set_str_bytes(__boff, 1, &__rhs); }
                    j = j + __do_step_144;
                }
                __label = 310;
                continue 'dispatch;
            }
            400 => {
                // F.P. NUMBER IN .XXXXX+X, .XXXX-XX, -.XXXX-X, OR -.XXX+XX FORMS
                // FOR MAXIMUM NOS. OF DIGITS POSSIBLE IN AN A8 WROD.
                int = 3;
                n = n + 1;
                { let __boff = ((1 - 1) * 4) + (((n) - 1)) * 1; let __rhs = (pt).as_ref().clone(); __eq_0.set_str_bytes(__boff, 1, &__rhs); }
                lu = lu - 2;
                __label = 230;
                continue 'dispatch;
            }
            420 => {
                n = n + 1;
                if np1 >= 0 {
                    { let __boff = ((1 - 1) * 4) + (((n) - 1)) * 1; let __rhs = (ip).as_ref().clone(); __eq_0.set_str_bytes(__boff, 1, &__rhs); }
                }
                if np1 < 0 {
                    { let __boff = ((1 - 1) * 4) + (((n) - 1)) * 1; let __rhs = (im).as_ref().clone(); __eq_0.set_str_bytes(__boff, 1, &__rhs); }
                }
                if ip1 >= 10 {
                    __label = 430;
                    continue 'dispatch;
                }
                { let __boff = ((1 - 1) * 4) + (((n+1) - 1)) * 1; let __rhs = (__eq_1.get_str_bytes(((1 - 1) * 4) + (((ip1) - 1)) * 1, 1)).as_ref().clone(); __eq_0.set_str_bytes(__boff, 1, &__rhs); }
                __label = 310;
                continue 'dispatch;
            }
            430 => {
                j = ip1/10;
                { let __boff = ((1 - 1) * 4) + (((n+1) - 1)) * 1; let __rhs = (__eq_1.get_str_bytes(((1 - 1) * 4) + (((j) - 1)) * 1, 1)).as_ref().clone(); __eq_0.set_str_bytes(__boff, 1, &__rhs); }
                j = etch_f77_rt::f_mod_i32(ip1, 10);
                if j == 0 {
                    j = 10;
                }
                { let __boff = ((1 - 1) * 4) + (((n+2) - 1)) * 1; let __rhs = (__eq_1.get_str_bytes(((1 - 1) * 4) + (((j) - 1)) * 1, 1)).as_ref().clone(); __eq_0.set_str_bytes(__boff, 1, &__rhs); }
                __label = 310;
                continue 'dispatch;
            }
            440 => {
                return 0;
            }
            _ => break,
        }
    }
    0
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_parens, clippy::all)]
/// Port of Fortran `SUBROUTINE INT2A8`.
pub fn int2a8(ctx: &mut crate::commons::Context, x: &[f32], a8: &mut [i32]) -> i32 {
    let mut _unused_k8: Vec<etch_f77_rt::FStr> = vec![etch_f77_rt::FStr::new(1); 1];
    int2a8_impl(0, ctx, x, a8, &mut _unused_k8)
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_parens, clippy::all)]
/// Port of Fortran `ENTRY INT2K8` (inside `INT2A8`).
pub fn int2k8(ctx: &mut crate::commons::Context, x: &[f32], k8: &mut [etch_f77_rt::FStr]) -> i32 {
    let mut _unused_a8: [i32; 1] = [0i32; 1];
    int2a8_impl(3000000, ctx, x, &mut _unused_a8, k8)
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_parens, clippy::all)]
/// Port of Fortran `ENTRY FP2A8` (inside `INT2A8`).
pub fn fp2a8(ctx: &mut crate::commons::Context, x: &[f32], a8: &mut [i32]) -> i32 {
    let mut _unused_k8: Vec<etch_f77_rt::FStr> = vec![etch_f77_rt::FStr::new(1); 1];
    int2a8_impl(3000001, ctx, x, a8, &mut _unused_k8)
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_parens, clippy::all)]
/// Port of Fortran `ENTRY FP2K8` (inside `INT2A8`).
pub fn fp2k8(ctx: &mut crate::commons::Context, x: &[f32], k8: &mut [etch_f77_rt::FStr]) -> i32 {
    let mut _unused_a8: [i32; 1] = [0i32; 1];
    int2a8_impl(3000002, ctx, x, &mut _unused_a8, k8)
}

#[cfg(test)]
#[allow(unused_mut)]
mod rusty_parity_tests {
    use super::*;

    #[test]
    fn int2a8_matches_gfortran_oracle_bit_exact() {
        let mut out = String::new();
        // ---- CASE 1 ----
        {
            let mut ctx = crate::commons::Context::new();
            ctx.machin = etch_f77_rt::WordBuf::new(2048);
            ctx.machin.set_i32(1, 2);
            ctx.machin.set_i32(2, 3);
            ctx.machin.set_i32(3, 4);
            ctx.machin.set_i32(4, 1);
            ctx.machin.set_i32(5, 2);
            ctx.machin.set_i32(6, 3);
            ctx.machin.set_i32(7, 4);
            ctx.machin.set_i32(8, 1);
            ctx.machin.set_i32(9, 2);
            ctx.machin.set_i32(10, 3);
            ctx.machin.set_i32(11, 4);
            ctx.machin.set_i32(12, 1);
            ctx.machin.set_i32(13, 2);
            ctx.machin.set_i32(14, 3);
            ctx.machin.set_i32(15, 4);
            ctx.machin.set_i32(16, 1);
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
            let mut a_x: Vec<f32> = vec![0.0f32; 2048];
            a_x[0] = 1.250000_f32;
            a_x[1] = -2.250000_f32;
            a_x[2] = -0.750000_f32;
            a_x[3] = -1.000000_f32;
            a_x[4] = 3.000000_f32;
            a_x[5] = -2.250000_f32;
            a_x[6] = 1.750000_f32;
            a_x[7] = 1.750000_f32;
            a_x[8] = 1.500000_f32;
            a_x[9] = 2.000000_f32;
            a_x[10] = -1.500000_f32;
            a_x[11] = -1.250000_f32;
            a_x[12] = 2.500000_f32;
            a_x[13] = -3.250000_f32;
            a_x[14] = -2.000000_f32;
            a_x[15] = -2.500000_f32;
            a_x[16] = -1.750000_f32;
            a_x[17] = -2.250000_f32;
            a_x[18] = -2.750000_f32;
            a_x[19] = -0.250000_f32;
            a_x[20] = 2.750000_f32;
            a_x[21] = 3.500000_f32;
            a_x[22] = 3.500000_f32;
            a_x[23] = -2.250000_f32;
            a_x[24] = 3.000000_f32;
            a_x[25] = -3.500000_f32;
            a_x[26] = -0.500000_f32;
            a_x[27] = 0.250000_f32;
            a_x[28] = 1.500000_f32;
            a_x[29] = 1.250000_f32;
            a_x[30] = -3.250000_f32;
            a_x[31] = -2.000000_f32;
            let mut a_a8: Vec<i32> = vec![0i32; 2048];
            a_a8[0] = 1i32;
            a_a8[1] = 2i32;
            a_a8[2] = 3i32;
            a_a8[3] = 4i32;
            a_a8[4] = 1i32;
            a_a8[5] = 2i32;
            a_a8[6] = 3i32;
            a_a8[7] = 4i32;
            a_a8[8] = 1i32;
            a_a8[9] = 2i32;
            a_a8[10] = 3i32;
            a_a8[11] = 4i32;
            a_a8[12] = 1i32;
            a_a8[13] = 2i32;
            a_a8[14] = 3i32;
            a_a8[15] = 4i32;
            a_a8[16] = 1i32;
            a_a8[17] = 2i32;
            a_a8[18] = 3i32;
            a_a8[19] = 4i32;
            a_a8[20] = 1i32;
            a_a8[21] = 2i32;
            a_a8[22] = 3i32;
            a_a8[23] = 4i32;
            a_a8[24] = 1i32;
            a_a8[25] = 2i32;
            a_a8[26] = 3i32;
            a_a8[27] = 4i32;
            a_a8[28] = 1i32;
            a_a8[29] = 2i32;
            a_a8[30] = 3i32;
            a_a8[31] = 4i32;
            let ret_alt = int2a8(&mut ctx, &a_x, &mut a_a8);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 1));
            out.push_str(&format!("  ALTRET({:4})={:08X}\n", 1, ret_alt as u32));
            for (idx0, &val) in a_a8.iter().enumerate() {
                if val == 0i32 { continue; }
                out.push_str(&format!("      A8({:4})={:08X}\n", idx0 + 1, val as u32));
            }
            for w in 1..=2048i32 {
                let v = ctx.machin.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  MACHIN({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.system.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  SYSTEM({:4})={:08X}\n", w, v as u32));
                }
            }
        }
        // ---- CASE 2 ----
        {
            let mut ctx = crate::commons::Context::new();
            ctx.machin = etch_f77_rt::WordBuf::new(2048);
            ctx.machin.set_i32(1, 1);
            ctx.machin.set_i32(2, 2);
            ctx.machin.set_i32(3, 3);
            ctx.machin.set_i32(4, 4);
            ctx.machin.set_i32(5, 1);
            ctx.machin.set_i32(6, 2);
            ctx.machin.set_i32(7, 3);
            ctx.machin.set_i32(8, 4);
            ctx.machin.set_i32(9, 1);
            ctx.machin.set_i32(10, 2);
            ctx.machin.set_i32(11, 3);
            ctx.machin.set_i32(12, 4);
            ctx.machin.set_i32(13, 1);
            ctx.machin.set_i32(14, 2);
            ctx.machin.set_i32(15, 3);
            ctx.machin.set_i32(16, 4);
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
            let mut a_x: Vec<f32> = vec![0.0f32; 2048];
            a_x[0] = 2.500000_f32;
            a_x[1] = -1.000000_f32;
            a_x[2] = -1.250000_f32;
            a_x[3] = 1.250000_f32;
            a_x[4] = 2.750000_f32;
            a_x[5] = 2.000000_f32;
            a_x[6] = 3.500000_f32;
            a_x[7] = 1.250000_f32;
            a_x[8] = 2.500000_f32;
            a_x[9] = 3.500000_f32;
            a_x[10] = -0.750000_f32;
            a_x[11] = -1.500000_f32;
            a_x[12] = 1.000000_f32;
            a_x[13] = -3.750000_f32;
            a_x[14] = -2.500000_f32;
            a_x[15] = -2.750000_f32;
            a_x[16] = -0.750000_f32;
            a_x[17] = 0.750000_f32;
            a_x[18] = 3.000000_f32;
            a_x[19] = 1.500000_f32;
            a_x[20] = -2.250000_f32;
            a_x[21] = -2.000000_f32;
            a_x[22] = 2.500000_f32;
            a_x[23] = 0.250000_f32;
            a_x[24] = -1.500000_f32;
            a_x[25] = -0.250000_f32;
            a_x[26] = -3.500000_f32;
            a_x[27] = -3.750000_f32;
            a_x[28] = -2.250000_f32;
            a_x[29] = 0.750000_f32;
            a_x[30] = -0.750000_f32;
            a_x[31] = -0.750000_f32;
            let mut a_a8: Vec<i32> = vec![0i32; 2048];
            a_a8[0] = 4i32;
            a_a8[1] = 1i32;
            a_a8[2] = 2i32;
            a_a8[3] = 3i32;
            a_a8[4] = 4i32;
            a_a8[5] = 1i32;
            a_a8[6] = 2i32;
            a_a8[7] = 3i32;
            a_a8[8] = 4i32;
            a_a8[9] = 1i32;
            a_a8[10] = 2i32;
            a_a8[11] = 3i32;
            a_a8[12] = 4i32;
            a_a8[13] = 1i32;
            a_a8[14] = 2i32;
            a_a8[15] = 3i32;
            a_a8[16] = 4i32;
            a_a8[17] = 1i32;
            a_a8[18] = 2i32;
            a_a8[19] = 3i32;
            a_a8[20] = 4i32;
            a_a8[21] = 1i32;
            a_a8[22] = 2i32;
            a_a8[23] = 3i32;
            a_a8[24] = 4i32;
            a_a8[25] = 1i32;
            a_a8[26] = 2i32;
            a_a8[27] = 3i32;
            a_a8[28] = 4i32;
            a_a8[29] = 1i32;
            a_a8[30] = 2i32;
            a_a8[31] = 3i32;
            let ret_alt = int2a8(&mut ctx, &a_x, &mut a_a8);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 2));
            out.push_str(&format!("  ALTRET({:4})={:08X}\n", 1, ret_alt as u32));
            for (idx0, &val) in a_a8.iter().enumerate() {
                if val == 0i32 { continue; }
                out.push_str(&format!("      A8({:4})={:08X}\n", idx0 + 1, val as u32));
            }
            for w in 1..=2048i32 {
                let v = ctx.machin.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  MACHIN({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.system.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  SYSTEM({:4})={:08X}\n", w, v as u32));
                }
            }
        }
        // ---- CASE 3 ----
        {
            let mut ctx = crate::commons::Context::new();
            ctx.machin = etch_f77_rt::WordBuf::new(2048);
            ctx.machin.set_i32(1, 4);
            ctx.machin.set_i32(2, 1);
            ctx.machin.set_i32(3, 2);
            ctx.machin.set_i32(4, 3);
            ctx.machin.set_i32(5, 4);
            ctx.machin.set_i32(6, 1);
            ctx.machin.set_i32(7, 2);
            ctx.machin.set_i32(8, 3);
            ctx.machin.set_i32(9, 4);
            ctx.machin.set_i32(10, 1);
            ctx.machin.set_i32(11, 2);
            ctx.machin.set_i32(12, 3);
            ctx.machin.set_i32(13, 4);
            ctx.machin.set_i32(14, 1);
            ctx.machin.set_i32(15, 2);
            ctx.machin.set_i32(16, 3);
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
            let mut a_x: Vec<f32> = vec![0.0f32; 2048];
            a_x[0] = -3.750000_f32;
            a_x[1] = -0.250000_f32;
            a_x[2] = 3.500000_f32;
            a_x[3] = 1.500000_f32;
            a_x[4] = 1.250000_f32;
            a_x[5] = -1.000000_f32;
            a_x[6] = 2.500000_f32;
            a_x[7] = 0.750000_f32;
            a_x[8] = -0.500000_f32;
            a_x[9] = -1.750000_f32;
            a_x[10] = -1.000000_f32;
            a_x[11] = -0.500000_f32;
            a_x[12] = 1.250000_f32;
            a_x[13] = -3.750000_f32;
            a_x[14] = 1.250000_f32;
            a_x[15] = 2.500000_f32;
            a_x[16] = -0.250000_f32;
            a_x[17] = -3.000000_f32;
            a_x[18] = -0.750000_f32;
            a_x[19] = 0.750000_f32;
            a_x[20] = -1.500000_f32;
            a_x[21] = -3.000000_f32;
            a_x[22] = -0.250000_f32;
            a_x[23] = 2.500000_f32;
            a_x[24] = 2.750000_f32;
            a_x[25] = -2.000000_f32;
            a_x[26] = 2.500000_f32;
            a_x[27] = 3.250000_f32;
            a_x[28] = 0.500000_f32;
            a_x[29] = 3.000000_f32;
            a_x[30] = 0.750000_f32;
            a_x[31] = -0.500000_f32;
            let mut a_a8: Vec<i32> = vec![0i32; 2048];
            a_a8[0] = 3i32;
            a_a8[1] = 4i32;
            a_a8[2] = 1i32;
            a_a8[3] = 2i32;
            a_a8[4] = 3i32;
            a_a8[5] = 4i32;
            a_a8[6] = 1i32;
            a_a8[7] = 2i32;
            a_a8[8] = 3i32;
            a_a8[9] = 4i32;
            a_a8[10] = 1i32;
            a_a8[11] = 2i32;
            a_a8[12] = 3i32;
            a_a8[13] = 4i32;
            a_a8[14] = 1i32;
            a_a8[15] = 2i32;
            a_a8[16] = 3i32;
            a_a8[17] = 4i32;
            a_a8[18] = 1i32;
            a_a8[19] = 2i32;
            a_a8[20] = 3i32;
            a_a8[21] = 4i32;
            a_a8[22] = 1i32;
            a_a8[23] = 2i32;
            a_a8[24] = 3i32;
            a_a8[25] = 4i32;
            a_a8[26] = 1i32;
            a_a8[27] = 2i32;
            a_a8[28] = 3i32;
            a_a8[29] = 4i32;
            a_a8[30] = 1i32;
            a_a8[31] = 2i32;
            let ret_alt = int2a8(&mut ctx, &a_x, &mut a_a8);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 3));
            out.push_str(&format!("  ALTRET({:4})={:08X}\n", 1, ret_alt as u32));
            for (idx0, &val) in a_a8.iter().enumerate() {
                if val == 0i32 { continue; }
                out.push_str(&format!("      A8({:4})={:08X}\n", idx0 + 1, val as u32));
            }
            for w in 1..=2048i32 {
                let v = ctx.machin.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  MACHIN({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.system.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  SYSTEM({:4})={:08X}\n", w, v as u32));
                }
            }
        }
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/int2a8.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
