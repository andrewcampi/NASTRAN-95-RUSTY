//! Port of `vendor/nastran95/mis/alg06.f` (`SUBROUTINE ALG06`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

#[allow(unused_mut, unused_variables, unused_assignments, unused_parens, clippy::all)]
/// Port of Fortran `SUBROUTINE ALG06`.
pub fn alg06(ctx: &mut crate::commons::Context, r1: &[f32], r2: &mut [f32], x1: &[f32], x2: &[f32], h: &[f32], s: &[f32], vm: &[f32], tb1: &[f32], tb2: &[f32], w: &mut [f32], xk: f32, sclfac: f32, speed: f32, spdfac: f32, g: f32, ej: f32, hmin: f32, nstrms: &mut i32, pi: f32) {
    let mut __eq_0 = etch_f77_rt::WordBuf::new(150);
    let mut a: f32 = 0.0f32;
    let mut b: [f32; 150] = [0.0f32; 150];
    let mut dr: f32 = 0.0f32;
    let mut j: i32 = 0i32;
    let mut jj: i32 = 0i32;
    let mut jjj: i32 = 0i32;
    let mut l: i32 = 0i32;
    let mut ll: i32 = 0i32;
    let mut nkeep: i32 = 0i32;
    let mut ntub: i32 = 0i32;
    let mut q1: f32 = 0.0f32;
    let mut q2: f32 = 0.0f32;
    let mut r: [f32; 150] = [0.0f32; 150];
    let mut w2d: [f32; 150] = [0.0f32; 150];
    let mut w3d: [f32; 150] = [0.0f32; 150];
    let mut xx1: [f32; 150] = [0.0f32; 150];
    let mut xx3: [f32; 150] = [0.0f32; 150];
    let mut __do_end_31: i32 = 0;
    let mut __do_step_31: i32 = 1;
    let mut __do_end_75: i32 = 0;
    let mut __do_step_75: i32 = 1;
    let mut __do_end_76: i32 = 0;
    let mut __do_step_76: i32 = 1;
    let mut __label: i32 = 0;
    'dispatch: loop {
        match __label {
            0 => {
                ntub = (*nstrms)-1;
                j = 1;
                let __do_end_12 = (*nstrms);
                let __do_step_12 = 1;
                while (__do_step_12 > 0 && j <= __do_end_12) || (__do_step_12 < 0 && j >= __do_end_12) {
                    q1 = h[etch_f77_rt::f_idx(j)]-(vm[etch_f77_rt::f_idx(j)]).powi(2)*(1.0_f32+(tb2[etch_f77_rt::f_idx(j)]+r2[etch_f77_rt::f_idx(j)]*speed*spdfac*pi/(sclfac*30.0_f32*vm[etch_f77_rt::f_idx(j)])).powi(2))/(2.0_f32*g*ej);
                    if q1 < hmin {
                        q1 = hmin;
                    }
                    xx1[etch_f77_rt::f_idx(j)] = crate::alg4::alg4(ctx, q1, s[etch_f77_rt::f_idx(j)]);
                    __eq_0.set_f32(1 + (((j) - 1)), crate::alg5::alg5(ctx, q1, s[etch_f77_rt::f_idx(j)]));
                    j = j + __do_step_12;
                }
                crate::alg01::alg01(r2, &xx1, (*nstrms), r2, std::slice::from_mut(&mut q1), &mut xx3, (*nstrms), 0, 1);
                j = 1;
                let __do_end_19 = (*nstrms);
                let __do_step_19 = 1;
                while (__do_step_19 > 0 && j <= __do_end_19) || (__do_step_19 < 0 && j >= __do_end_19) {
                    xx1[etch_f77_rt::f_idx(j)] = xx3[etch_f77_rt::f_idx(j)]*g/__eq_0.get_f32(1 + (((j) - 1)));
                    j = j + __do_step_19;
                }
                q1 = (r2[etch_f77_rt::f_idx((*nstrms))]-r2[etch_f77_rt::f_idx(1)])/149.0_f32;
                r[etch_f77_rt::f_idx(1)] = r2[etch_f77_rt::f_idx(1)];
                j = 2;
                let __do_end_23 = 150;
                let __do_step_23 = 1;
                while (__do_step_23 > 0 && j <= __do_end_23) || (__do_step_23 < 0 && j >= __do_end_23) {
                    r[etch_f77_rt::f_idx(j)] = r[etch_f77_rt::f_idx(j-1)]+q1;
                    j = j + __do_step_23;
                }
                {
                    let __stg_w_4: i32 = 1i32;
                    let __stg_n_4: usize = (((151i32 - __stg_w_4).max(1) as usize + 1 - 1) / 1).max(1);
                    let mut __stg_4: Vec<f32> = (0..__stg_n_4).map(|__j| __eq_0.get_f32(__stg_w_4 + (__j as i32) * 1)).collect();
                    crate::alg01::alg01(r2, &xx1, (*nstrms), &r, &mut __stg_4, std::slice::from_mut(&mut q1), 150, 0, 0);
                    for (__j, __v) in __stg_4.into_iter().enumerate() { __eq_0.set_f32(__stg_w_4 + (__j as i32) * 1, __v); }
                }
                j = 1;
                let __do_end_26 = (*nstrms);
                let __do_step_26 = 1;
                while (__do_step_26 > 0 && j <= __do_end_26) || (__do_step_26 < 0 && j >= __do_end_26) {
                    xx3[etch_f77_rt::f_idx(j)] = ((r2[etch_f77_rt::f_idx(j)]-r1[etch_f77_rt::f_idx(j)]).powi(2)+(x2[etch_f77_rt::f_idx(j)]-x1[etch_f77_rt::f_idx(j)]).powi(2))*(1.0_f32+((tb1[etch_f77_rt::f_idx(j)]+tb2[etch_f77_rt::f_idx(j)])*0.5_f32).powi(2));
                    j = j + __do_step_26;
                }
                crate::alg01::alg01(r2, &xx3, (*nstrms), &r, &mut xx1, std::slice::from_mut(&mut q1), 150, 0, 0);
                j = 1;
                let __do_end_30 = (*nstrms);
                let __do_step_30 = 1;
                while (__do_step_30 > 0 && j <= __do_end_30) || (__do_step_30 < 0 && j >= __do_end_30) {
                    w2d[etch_f77_rt::f_idx(j)] = (vm[etch_f77_rt::f_idx(j)]).powi(2)*(1.0_f32+(tb2[etch_f77_rt::f_idx(j)]).powi(2));
                    j = j + __do_step_30;
                }
                crate::alg01::alg01(r2, &w2d, (*nstrms), &r, &mut xx3, std::slice::from_mut(&mut q1), 150, 0, 0);
                crate::alg01::alg01(r2, w, (*nstrms), &r, &mut w2d, std::slice::from_mut(&mut q1), 150, 0, 0);
                nkeep = (*nstrms);
                (*nstrms) = 150;
                ntub = 149;
                q2 = (speed*spdfac*pi/(30.0_f32*sclfac)).powi(2);
                j = 1;
                let __do_end_38 = (*nstrms);
                let __do_step_38 = 1;
                while (__do_step_38 > 0 && j <= __do_end_38) || (__do_step_38 < 0 && j >= __do_end_38) {
                    w3d[etch_f77_rt::f_idx(j)] = 0.0_f32;
                    j = j + __do_step_38;
                }
                b[etch_f77_rt::f_idx(1)] = (r[etch_f77_rt::f_idx(2)]-r[etch_f77_rt::f_idx(1)])/2.0_f32;
                b[etch_f77_rt::f_idx((*nstrms))] = (r[etch_f77_rt::f_idx((*nstrms))]-r[etch_f77_rt::f_idx(ntub)])/2.0_f32;
                j = 2;
                let __do_end_42 = ntub;
                let __do_step_42 = 1;
                while (__do_step_42 > 0 && j <= __do_end_42) || (__do_step_42 < 0 && j >= __do_end_42) {
                    b[etch_f77_rt::f_idx(j)] = (r[etch_f77_rt::f_idx(j+1)]-r[etch_f77_rt::f_idx(j-1)])/2.0_f32;
                    j = j + __do_step_42;
                }
                j = 1;
                __do_end_31 = (*nstrms);
                __do_step_31 = 1;
                if (__do_step_31 > 0 && j <= __do_end_31) || (__do_step_31 < 0 && j >= __do_end_31) {
                    __label = 1000031;
                } else {
                    __label = 2000031;
                }
            }
            1000031 => {
                dr = xk*xx1[etch_f77_rt::f_idx(j)]/xx3[etch_f77_rt::f_idx(j)]*(q2*r[etch_f77_rt::f_idx(j)]-__eq_0.get_f32(1 + (((j) - 1))));
                match etch_f77_rt::arith_cmp(dr) {
                    -1 => { __label = 130; }
                    0 => { __label = 120; }
                    _ => { __label = 200; }
                }
                continue 'dispatch;
            }
            120 => {
                w3d[etch_f77_rt::f_idx(j)] = w3d[etch_f77_rt::f_idx(j)]+w2d[etch_f77_rt::f_idx(j)];
                __label = 270;
                continue 'dispatch;
            }
            130 => {
                if j == 1 {
                    __label = 120;
                    continue 'dispatch;
                }
                if r[etch_f77_rt::f_idx(j)]+dr <= r[etch_f77_rt::f_idx(1)] {
                    __label = 180;
                    continue 'dispatch;
                }
                jj = 2;
                let __do_end_51 = j;
                let __do_step_51 = 1;
                while (__do_step_51 > 0 && jj <= __do_end_51) || (__do_step_51 < 0 && jj >= __do_end_51) {
                    jjj = j-jj+1;
                    if r[etch_f77_rt::f_idx(j)]+dr >= r[etch_f77_rt::f_idx(jjj)] {
                        __label = 150;
                        continue 'dispatch;
                    }
                    jj = jj + __do_step_51;
                }
                __label = 150;
            }
            150 => {
                jjj = jjj+1;
                q1 = w2d[etch_f77_rt::f_idx(j)]*b[etch_f77_rt::f_idx(j)]/(b[etch_f77_rt::f_idx(j)]-dr);
                jj = jjj;
                let __do_end_57 = j;
                let __do_step_57 = 1;
                while (__do_step_57 > 0 && jj <= __do_end_57) || (__do_step_57 < 0 && jj >= __do_end_57) {
                    w3d[etch_f77_rt::f_idx(jj)] = w3d[etch_f77_rt::f_idx(jj)]+q1;
                    jj = jj + __do_step_57;
                }
                __label = 270;
                continue 'dispatch;
            }
            180 => {
                a = b[etch_f77_rt::f_idx(j)]*w2d[etch_f77_rt::f_idx(j)]/(r[etch_f77_rt::f_idx((*nstrms))]-r[etch_f77_rt::f_idx(1)]);
                if j != (*nstrms) {
                    a = b[etch_f77_rt::f_idx(j)]*w2d[etch_f77_rt::f_idx(j)]/((r[etch_f77_rt::f_idx(j+1)]+r[etch_f77_rt::f_idx(j)])*0.5_f32-r[etch_f77_rt::f_idx(1)]);
                }
                jj = 1;
                let __do_end_62 = j;
                let __do_step_62 = 1;
                while (__do_step_62 > 0 && jj <= __do_end_62) || (__do_step_62 < 0 && jj >= __do_end_62) {
                    w3d[etch_f77_rt::f_idx(jj)] = w3d[etch_f77_rt::f_idx(jj)]+a;
                    jj = jj + __do_step_62;
                }
                __label = 270;
                continue 'dispatch;
            }
            200 => {
                if j == (*nstrms) {
                    __label = 120;
                    continue 'dispatch;
                }
                if r[etch_f77_rt::f_idx(j)]+dr >= r[etch_f77_rt::f_idx((*nstrms))] {
                    __label = 250;
                    continue 'dispatch;
                }
                jj = j;
                let __do_end_67 = (*nstrms);
                let __do_step_67 = 1;
                while (__do_step_67 > 0 && jj <= __do_end_67) || (__do_step_67 < 0 && jj >= __do_end_67) {
                    if r[etch_f77_rt::f_idx(j)]+dr < r[etch_f77_rt::f_idx(jj)] {
                        __label = 220;
                        continue 'dispatch;
                    }
                    jj = jj + __do_step_67;
                }
                __label = 220;
            }
            220 => {
                jj = jj-1;
                q1 = w2d[etch_f77_rt::f_idx(j)]*b[etch_f77_rt::f_idx(j)]/(b[etch_f77_rt::f_idx(j)]+dr);
                jjj = j;
                let __do_end_72 = jj;
                let __do_step_72 = 1;
                while (__do_step_72 > 0 && jjj <= __do_end_72) || (__do_step_72 < 0 && jjj >= __do_end_72) {
                    w3d[etch_f77_rt::f_idx(jjj)] = w3d[etch_f77_rt::f_idx(jjj)]+q1;
                    jjj = jjj + __do_step_72;
                }
                __label = 270;
                continue 'dispatch;
            }
            250 => {
                a = b[etch_f77_rt::f_idx(j)]*w2d[etch_f77_rt::f_idx(j)]/(r[etch_f77_rt::f_idx((*nstrms))]-r[etch_f77_rt::f_idx(1)]);
                if j != 1 {
                    a = b[etch_f77_rt::f_idx(j)]*w2d[etch_f77_rt::f_idx(j)]/(r[etch_f77_rt::f_idx((*nstrms))]-(r[etch_f77_rt::f_idx(j)]+r[etch_f77_rt::f_idx(j-1)])*0.5_f32);
                }
                jj = j;
                let __do_end_77 = (*nstrms);
                let __do_step_77 = 1;
                while (__do_step_77 > 0 && jj <= __do_end_77) || (__do_step_77 < 0 && jj >= __do_end_77) {
                    w3d[etch_f77_rt::f_idx(jj)] = w3d[etch_f77_rt::f_idx(jj)]+a;
                    jj = jj + __do_step_77;
                }
                __label = 270;
            }
            270 => {
                j = j + __do_step_31;
                if (__do_step_31 > 0 && j <= __do_end_31) || (__do_step_31 < 0 && j >= __do_end_31) {
                    __label = 1000031;
                    continue 'dispatch;
                }
                __label = 2000031;
            }
            2000031 => {
                (*nstrms) = nkeep;
                xx1[etch_f77_rt::f_idx(1)] = 0.0_f32;
                ll = 1;
                let __do_end_82 = 150;
                let __do_step_82 = 1;
                while (__do_step_82 > 0 && ll <= __do_end_82) || (__do_step_82 < 0 && ll >= __do_end_82) {
                    xx1[etch_f77_rt::f_idx(1)] = xx1[etch_f77_rt::f_idx(1)]+w3d[etch_f77_rt::f_idx(ll)];
                    ll = ll + __do_step_82;
                }
                l = 2;
                let __do_end_84 = 9;
                let __do_step_84 = 1;
                while (__do_step_84 > 0 && l <= __do_end_84) || (__do_step_84 < 0 && l >= __do_end_84) {
                    xx1[etch_f77_rt::f_idx(l)] = 0.0_f32;
                    ll = 1;
                    let __do_end_86 = 150;
                    let __do_step_86 = 1;
                    while (__do_step_86 > 0 && ll <= __do_end_86) || (__do_step_86 < 0 && ll >= __do_end_86) {
                        xx1[etch_f77_rt::f_idx(l)] = xx1[etch_f77_rt::f_idx(l)]+(r[etch_f77_rt::f_idx(ll)]).powi((l-1))*w3d[etch_f77_rt::f_idx(ll)];
                        ll = ll + __do_step_86;
                    }
                    l = l + __do_step_84;
                }
                l = 1;
                __do_end_75 = 9;
                __do_step_75 = 1;
                if (__do_step_75 > 0 && l <= __do_end_75) || (__do_step_75 < 0 && l >= __do_end_75) {
                    __label = 1000075;
                } else {
                    __label = 2000075;
                }
            }
            1000075 => {
                j = l;
                __do_end_76 = 9;
                __do_step_76 = 1;
                if (__do_step_76 > 0 && j <= __do_end_76) || (__do_step_76 < 0 && j >= __do_end_76) {
                    __label = 1000076;
                } else {
                    __label = 2000076;
                }
            }
            1000076 => {
                if j == 1 {
                    __label = 310;
                    continue 'dispatch;
                }
                __eq_0.set_f32(1 + (((l) - 1) + ((j) - 1) * (9)), 0.0_f32);
                ll = 1;
                let __do_end_92 = 150;
                let __do_step_92 = 1;
                while (__do_step_92 > 0 && ll <= __do_end_92) || (__do_step_92 < 0 && ll >= __do_end_92) {
                    { let __idx = 1 + (((l) - 1) + ((j) - 1) * (9)); let __val = __eq_0.get_f32(1 + (((l) - 1) + ((j) - 1) * (9)))+(r[etch_f77_rt::f_idx(ll)]).powi((l+j-2)); __eq_0.set_f32(__idx, __val); }
                    ll = ll + __do_step_92;
                }
                __label = 320;
                continue 'dispatch;
            }
            310 => {
                __eq_0.set_f32(1 + (((1) - 1) + ((1) - 1) * (9)), (150) as f32);
                __label = 320;
            }
            320 => {
                { let __idx = 1 + (((j) - 1) + ((l) - 1) * (9)); let __val = __eq_0.get_f32(1 + (((l) - 1) + ((j) - 1) * (9))); __eq_0.set_f32(__idx, __val); }
                j = j + __do_step_76;
                if (__do_step_76 > 0 && j <= __do_end_76) || (__do_step_76 < 0 && j >= __do_end_76) {
                    __label = 1000076;
                    continue 'dispatch;
                }
                __label = 2000076;
            }
            2000076 => {
                l = l + __do_step_75;
                if (__do_step_75 > 0 && l <= __do_end_75) || (__do_step_75 < 0 && l >= __do_end_75) {
                    __label = 1000075;
                    continue 'dispatch;
                }
                __label = 2000075;
            }
            2000075 => {
                {
                    let __stg_w_0: i32 = 1i32;
                    let __stg_n_0: usize = (((82i32 - __stg_w_0).max(1) as usize + 1 - 1) / 1).max(1);
                    let mut __stg_0: Vec<f32> = (0..__stg_n_0).map(|__j| __eq_0.get_f32(__stg_w_0 + (__j as i32) * 1)).collect();
                    crate::alg30::alg30(&mut __stg_0, &mut xx1);
                    for (__j, __v) in __stg_0.into_iter().enumerate() { __eq_0.set_f32(__stg_w_0 + (__j as i32) * 1, __v); }
                }
                j = 1;
                let __do_end_99 = (*nstrms);
                let __do_step_99 = 1;
                while (__do_step_99 > 0 && j <= __do_end_99) || (__do_step_99 < 0 && j >= __do_end_99) {
                    w[etch_f77_rt::f_idx(j)] = (((((((xx1[etch_f77_rt::f_idx(9)]*r2[etch_f77_rt::f_idx(j)]+xx1[etch_f77_rt::f_idx(8)])*r2[etch_f77_rt::f_idx(j)]+xx1[etch_f77_rt::f_idx(7)])*r2[etch_f77_rt::f_idx(j)]+xx1[etch_f77_rt::f_idx(6)])*r2[etch_f77_rt::f_idx(j)]+xx1[etch_f77_rt::f_idx(5)])*r2[etch_f77_rt::f_idx(j)]+xx1[etch_f77_rt::f_idx(4)])*r2[etch_f77_rt::f_idx(j)]+xx1[etch_f77_rt::f_idx(3)])*r2[etch_f77_rt::f_idx(j)]+xx1[etch_f77_rt::f_idx(2)])*r2[etch_f77_rt::f_idx(j)]+xx1[etch_f77_rt::f_idx(1)];
                    j = j + __do_step_99;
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
    fn alg06_matches_gfortran_oracle_bit_exact() {
        let mut out = String::new();
        // ---- CASE 1 ----
        {
            let mut ctx = crate::commons::Context::new();
            let mut a_r1: Vec<f32> = vec![0.0f32; 2048];
            a_r1[0] = -1.500000_f32;
            a_r1[1] = -3.250000_f32;
            a_r1[2] = 3.000000_f32;
            a_r1[3] = 1.250000_f32;
            a_r1[4] = 1.750000_f32;
            a_r1[5] = -2.750000_f32;
            a_r1[6] = -0.250000_f32;
            a_r1[7] = 3.750000_f32;
            a_r1[8] = 0.750000_f32;
            a_r1[9] = -2.500000_f32;
            a_r1[10] = -1.500000_f32;
            a_r1[11] = 1.000000_f32;
            a_r1[12] = -1.250000_f32;
            a_r1[13] = 1.750000_f32;
            a_r1[14] = 0.750000_f32;
            a_r1[15] = 1.750000_f32;
            a_r1[16] = -0.250000_f32;
            a_r1[17] = 3.750000_f32;
            a_r1[18] = 1.750000_f32;
            a_r1[19] = -0.500000_f32;
            a_r1[20] = 0.750000_f32;
            a_r1[21] = -0.750000_f32;
            a_r1[22] = -2.250000_f32;
            a_r1[23] = -3.500000_f32;
            a_r1[24] = 0.750000_f32;
            a_r1[25] = -3.750000_f32;
            a_r1[26] = -3.750000_f32;
            a_r1[27] = -1.000000_f32;
            a_r1[28] = 0.750000_f32;
            a_r1[29] = 0.750000_f32;
            a_r1[30] = 3.250000_f32;
            a_r1[31] = -1.000000_f32;
            let mut a_r2: Vec<f32> = vec![0.0f32; 2048];
            a_r2[0] = -0.750000_f32;
            a_r2[1] = -3.000000_f32;
            a_r2[2] = -0.500000_f32;
            a_r2[3] = -2.500000_f32;
            a_r2[4] = 0.750000_f32;
            a_r2[5] = 0.250000_f32;
            a_r2[6] = -1.000000_f32;
            a_r2[7] = -1.000000_f32;
            a_r2[8] = 0.750000_f32;
            a_r2[9] = 2.250000_f32;
            a_r2[10] = 3.750000_f32;
            a_r2[11] = -1.250000_f32;
            a_r2[12] = -2.750000_f32;
            a_r2[13] = -3.250000_f32;
            a_r2[14] = -2.750000_f32;
            a_r2[15] = -3.750000_f32;
            a_r2[16] = -0.250000_f32;
            a_r2[17] = 0.750000_f32;
            a_r2[18] = -1.000000_f32;
            a_r2[19] = -3.250000_f32;
            a_r2[20] = 1.250000_f32;
            a_r2[21] = -2.750000_f32;
            a_r2[22] = -2.250000_f32;
            a_r2[23] = -0.750000_f32;
            a_r2[24] = 3.000000_f32;
            a_r2[25] = 3.250000_f32;
            a_r2[26] = -0.250000_f32;
            a_r2[27] = -3.000000_f32;
            a_r2[28] = -3.750000_f32;
            a_r2[29] = 3.500000_f32;
            a_r2[30] = 2.250000_f32;
            a_r2[31] = -0.750000_f32;
            let mut a_x1: Vec<f32> = vec![0.0f32; 2048];
            a_x1[0] = 1.500000_f32;
            a_x1[1] = 1.000000_f32;
            a_x1[2] = -3.250000_f32;
            a_x1[3] = 0.750000_f32;
            a_x1[4] = 2.000000_f32;
            a_x1[5] = 1.000000_f32;
            a_x1[6] = 0.750000_f32;
            a_x1[7] = -3.500000_f32;
            a_x1[8] = -1.500000_f32;
            a_x1[9] = 1.000000_f32;
            a_x1[10] = 3.000000_f32;
            a_x1[11] = -1.250000_f32;
            a_x1[12] = 2.750000_f32;
            a_x1[13] = -0.750000_f32;
            a_x1[14] = 1.000000_f32;
            a_x1[15] = -2.750000_f32;
            a_x1[16] = 0.500000_f32;
            a_x1[17] = 0.750000_f32;
            a_x1[18] = -3.000000_f32;
            a_x1[19] = -0.250000_f32;
            a_x1[20] = -3.500000_f32;
            a_x1[21] = -3.500000_f32;
            a_x1[22] = 2.250000_f32;
            a_x1[23] = 2.500000_f32;
            a_x1[24] = -3.250000_f32;
            a_x1[25] = 2.000000_f32;
            a_x1[26] = -2.000000_f32;
            a_x1[27] = -1.750000_f32;
            a_x1[28] = -0.750000_f32;
            a_x1[29] = -3.000000_f32;
            a_x1[30] = -1.000000_f32;
            a_x1[31] = -2.500000_f32;
            let mut a_x2: Vec<f32> = vec![0.0f32; 2048];
            a_x2[0] = 2.000000_f32;
            a_x2[1] = 0.750000_f32;
            a_x2[2] = 1.250000_f32;
            a_x2[3] = 0.750000_f32;
            a_x2[4] = 0.250000_f32;
            a_x2[5] = 1.000000_f32;
            a_x2[6] = 3.500000_f32;
            a_x2[7] = 1.500000_f32;
            a_x2[8] = 0.750000_f32;
            a_x2[9] = -1.500000_f32;
            a_x2[10] = 3.500000_f32;
            a_x2[11] = 2.250000_f32;
            a_x2[12] = 0.250000_f32;
            a_x2[13] = 0.250000_f32;
            a_x2[14] = -0.500000_f32;
            a_x2[15] = -2.250000_f32;
            a_x2[16] = -2.250000_f32;
            a_x2[17] = -1.750000_f32;
            a_x2[18] = 2.750000_f32;
            a_x2[19] = 2.750000_f32;
            a_x2[20] = 3.250000_f32;
            a_x2[21] = -3.250000_f32;
            a_x2[22] = 2.250000_f32;
            a_x2[23] = 1.250000_f32;
            a_x2[24] = 0.750000_f32;
            a_x2[25] = 0.750000_f32;
            a_x2[26] = 0.750000_f32;
            a_x2[27] = 0.750000_f32;
            a_x2[28] = -2.500000_f32;
            a_x2[29] = -2.250000_f32;
            a_x2[30] = 1.500000_f32;
            a_x2[31] = 0.750000_f32;
            let mut a_h: Vec<f32> = vec![0.0f32; 2048];
            a_h[0] = 0.250000_f32;
            a_h[1] = 0.500000_f32;
            a_h[2] = 0.500000_f32;
            a_h[3] = -3.000000_f32;
            a_h[4] = -2.000000_f32;
            a_h[5] = -2.250000_f32;
            a_h[6] = -2.000000_f32;
            a_h[7] = 1.750000_f32;
            a_h[8] = 3.500000_f32;
            a_h[9] = 0.750000_f32;
            a_h[10] = -2.500000_f32;
            a_h[11] = 2.000000_f32;
            a_h[12] = 0.750000_f32;
            a_h[13] = 3.000000_f32;
            a_h[14] = 1.000000_f32;
            a_h[15] = -3.250000_f32;
            a_h[16] = -3.750000_f32;
            a_h[17] = -3.500000_f32;
            a_h[18] = 3.750000_f32;
            a_h[19] = -0.250000_f32;
            a_h[20] = -1.250000_f32;
            a_h[21] = 1.750000_f32;
            a_h[22] = 3.250000_f32;
            a_h[23] = 1.750000_f32;
            a_h[24] = 3.500000_f32;
            a_h[25] = 0.750000_f32;
            a_h[26] = 3.000000_f32;
            a_h[27] = 0.250000_f32;
            a_h[28] = -0.750000_f32;
            a_h[29] = 0.750000_f32;
            a_h[30] = 1.500000_f32;
            a_h[31] = -1.750000_f32;
            let mut a_s: Vec<f32> = vec![0.0f32; 2048];
            a_s[0] = 3.000000_f32;
            a_s[1] = -0.750000_f32;
            a_s[2] = 3.250000_f32;
            a_s[3] = -3.250000_f32;
            a_s[4] = 0.750000_f32;
            a_s[5] = -2.750000_f32;
            a_s[6] = -0.500000_f32;
            a_s[7] = 0.750000_f32;
            a_s[8] = 0.500000_f32;
            a_s[9] = -3.250000_f32;
            a_s[10] = 1.750000_f32;
            a_s[11] = 3.750000_f32;
            a_s[12] = 1.750000_f32;
            a_s[13] = 1.500000_f32;
            a_s[14] = 2.000000_f32;
            a_s[15] = -1.750000_f32;
            a_s[16] = 1.250000_f32;
            a_s[17] = -2.250000_f32;
            a_s[18] = -0.750000_f32;
            a_s[19] = 3.250000_f32;
            a_s[20] = -2.000000_f32;
            a_s[21] = 2.000000_f32;
            a_s[22] = -3.500000_f32;
            a_s[23] = 0.500000_f32;
            a_s[24] = 3.500000_f32;
            a_s[25] = -3.250000_f32;
            a_s[26] = 0.750000_f32;
            a_s[27] = 1.250000_f32;
            a_s[28] = 3.750000_f32;
            a_s[29] = -2.000000_f32;
            a_s[30] = -1.500000_f32;
            a_s[31] = -1.750000_f32;
            let mut a_vm: Vec<f32> = vec![0.0f32; 2048];
            a_vm[0] = 2.000000_f32;
            a_vm[1] = -2.250000_f32;
            a_vm[2] = 3.250000_f32;
            a_vm[3] = -2.000000_f32;
            a_vm[4] = -0.250000_f32;
            a_vm[5] = -1.250000_f32;
            a_vm[6] = 3.000000_f32;
            a_vm[7] = -1.000000_f32;
            a_vm[8] = 0.500000_f32;
            a_vm[9] = 3.000000_f32;
            a_vm[10] = 1.000000_f32;
            a_vm[11] = 1.750000_f32;
            a_vm[12] = 0.250000_f32;
            a_vm[13] = -0.500000_f32;
            a_vm[14] = 1.250000_f32;
            a_vm[15] = -3.000000_f32;
            a_vm[16] = 2.250000_f32;
            a_vm[17] = 3.250000_f32;
            a_vm[18] = -0.500000_f32;
            a_vm[19] = -1.250000_f32;
            a_vm[20] = 0.250000_f32;
            a_vm[21] = 3.750000_f32;
            a_vm[22] = 0.750000_f32;
            a_vm[23] = 0.750000_f32;
            a_vm[24] = -2.500000_f32;
            a_vm[25] = -1.250000_f32;
            a_vm[26] = 2.250000_f32;
            a_vm[27] = -3.250000_f32;
            a_vm[28] = 0.750000_f32;
            a_vm[29] = -1.500000_f32;
            a_vm[30] = 2.500000_f32;
            a_vm[31] = -3.750000_f32;
            let mut a_tb1: Vec<f32> = vec![0.0f32; 2048];
            a_tb1[0] = 2.000000_f32;
            a_tb1[1] = 2.500000_f32;
            a_tb1[2] = 1.000000_f32;
            a_tb1[3] = 3.000000_f32;
            a_tb1[4] = 1.750000_f32;
            a_tb1[5] = -2.000000_f32;
            a_tb1[6] = 0.750000_f32;
            a_tb1[7] = 3.750000_f32;
            a_tb1[8] = 1.500000_f32;
            a_tb1[9] = 2.500000_f32;
            a_tb1[10] = -1.500000_f32;
            a_tb1[11] = -3.500000_f32;
            a_tb1[12] = -0.250000_f32;
            a_tb1[13] = -2.000000_f32;
            a_tb1[14] = -3.000000_f32;
            a_tb1[15] = 0.750000_f32;
            a_tb1[16] = 1.500000_f32;
            a_tb1[17] = 0.500000_f32;
            a_tb1[18] = -3.000000_f32;
            a_tb1[19] = 2.750000_f32;
            a_tb1[20] = 2.750000_f32;
            a_tb1[21] = -0.750000_f32;
            a_tb1[22] = -1.500000_f32;
            a_tb1[23] = -3.250000_f32;
            a_tb1[24] = 0.500000_f32;
            a_tb1[25] = 2.500000_f32;
            a_tb1[26] = 3.750000_f32;
            a_tb1[27] = 2.750000_f32;
            a_tb1[28] = 0.500000_f32;
            a_tb1[29] = 1.250000_f32;
            a_tb1[30] = -3.000000_f32;
            a_tb1[31] = 3.250000_f32;
            let mut a_tb2: Vec<f32> = vec![0.0f32; 2048];
            a_tb2[0] = 2.250000_f32;
            a_tb2[1] = -3.750000_f32;
            a_tb2[2] = -1.250000_f32;
            a_tb2[3] = 2.500000_f32;
            a_tb2[4] = -3.250000_f32;
            a_tb2[5] = 2.500000_f32;
            a_tb2[6] = -1.250000_f32;
            a_tb2[7] = -2.500000_f32;
            a_tb2[8] = -1.000000_f32;
            a_tb2[9] = -3.250000_f32;
            a_tb2[10] = 0.500000_f32;
            a_tb2[11] = -3.750000_f32;
            a_tb2[12] = 1.750000_f32;
            a_tb2[13] = 0.750000_f32;
            a_tb2[14] = 0.250000_f32;
            a_tb2[15] = -3.250000_f32;
            a_tb2[16] = 0.750000_f32;
            a_tb2[17] = -3.500000_f32;
            a_tb2[18] = -2.500000_f32;
            a_tb2[19] = 1.000000_f32;
            a_tb2[20] = -3.250000_f32;
            a_tb2[21] = -3.250000_f32;
            a_tb2[22] = 0.750000_f32;
            a_tb2[23] = 3.000000_f32;
            a_tb2[24] = -1.500000_f32;
            a_tb2[25] = 2.750000_f32;
            a_tb2[26] = -3.250000_f32;
            a_tb2[27] = 2.500000_f32;
            a_tb2[28] = 1.500000_f32;
            a_tb2[29] = 2.250000_f32;
            a_tb2[30] = -1.500000_f32;
            a_tb2[31] = 3.250000_f32;
            let mut a_w: Vec<f32> = vec![0.0f32; 2048];
            a_w[0] = -3.750000_f32;
            a_w[1] = 2.500000_f32;
            a_w[2] = 3.250000_f32;
            a_w[3] = 1.250000_f32;
            a_w[4] = 2.000000_f32;
            a_w[5] = 1.250000_f32;
            a_w[6] = -3.500000_f32;
            a_w[7] = 0.750000_f32;
            a_w[8] = 3.500000_f32;
            a_w[9] = 3.750000_f32;
            a_w[10] = -2.750000_f32;
            a_w[11] = 1.750000_f32;
            a_w[12] = 3.750000_f32;
            a_w[13] = -3.500000_f32;
            a_w[14] = 0.750000_f32;
            a_w[15] = 0.750000_f32;
            a_w[16] = 3.500000_f32;
            a_w[17] = 2.750000_f32;
            a_w[18] = 1.750000_f32;
            a_w[19] = 1.500000_f32;
            a_w[20] = 1.000000_f32;
            a_w[21] = -0.250000_f32;
            a_w[22] = -2.500000_f32;
            a_w[23] = 1.750000_f32;
            a_w[24] = -1.000000_f32;
            a_w[25] = 0.750000_f32;
            a_w[26] = -1.250000_f32;
            a_w[27] = -3.500000_f32;
            a_w[28] = -0.750000_f32;
            a_w[29] = 0.750000_f32;
            a_w[30] = 0.750000_f32;
            a_w[31] = -3.500000_f32;
            let mut a_xk: f32 = -0.250000_f32;
            let mut a_sclfac: f32 = -3.500000_f32;
            let mut a_speed: f32 = 0.500000_f32;
            let mut a_spdfac: f32 = -2.250000_f32;
            let mut a_g: f32 = 0.500000_f32;
            let mut a_ej: f32 = -0.250000_f32;
            let mut a_hmin: f32 = -3.000000_f32;
            let mut a_nstrms: i32 = 2i32;
            let mut a_pi: f32 = -3.000000_f32;
            alg06(&mut ctx, &a_r1, &mut a_r2, &a_x1, &a_x2, &a_h, &a_s, &a_vm, &a_tb1, &a_tb2, &mut a_w, a_xk, a_sclfac, a_speed, a_spdfac, a_g, a_ej, a_hmin, &mut a_nstrms, a_pi);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 1));
            for (idx0, &val) in a_r2.iter().enumerate() {
                if val == 0.0_f32 { continue; }
                out.push_str(&format!("      R2({:4})={:08X}\n", idx0 + 1, val.to_bits()));
            }
            for (idx0, &val) in a_w.iter().enumerate() {
                if val == 0.0_f32 { continue; }
                out.push_str(&format!("       W({:4})={:08X}\n", idx0 + 1, val.to_bits()));
            }
            out.push_str(&format!("  NSTRMS({:4})={:08X}\n", 1, a_nstrms as u32));
        }
        // ---- CASE 2 ----
        {
            let mut ctx = crate::commons::Context::new();
            let mut a_r1: Vec<f32> = vec![0.0f32; 2048];
            a_r1[0] = -1.500000_f32;
            a_r1[1] = -2.500000_f32;
            a_r1[2] = -1.500000_f32;
            a_r1[3] = -2.500000_f32;
            a_r1[4] = -3.000000_f32;
            a_r1[5] = 2.750000_f32;
            a_r1[6] = -1.250000_f32;
            a_r1[7] = 2.500000_f32;
            a_r1[8] = -3.000000_f32;
            a_r1[9] = 0.500000_f32;
            a_r1[10] = -3.500000_f32;
            a_r1[11] = -1.000000_f32;
            a_r1[12] = -3.500000_f32;
            a_r1[13] = 1.250000_f32;
            a_r1[14] = 1.000000_f32;
            a_r1[15] = -1.750000_f32;
            a_r1[16] = 3.000000_f32;
            a_r1[17] = 0.250000_f32;
            a_r1[18] = -3.250000_f32;
            a_r1[19] = -1.500000_f32;
            a_r1[20] = -1.000000_f32;
            a_r1[21] = -2.750000_f32;
            a_r1[22] = 1.000000_f32;
            a_r1[23] = 3.000000_f32;
            a_r1[24] = 1.000000_f32;
            a_r1[25] = -0.750000_f32;
            a_r1[26] = -0.250000_f32;
            a_r1[27] = -3.250000_f32;
            a_r1[28] = 2.500000_f32;
            a_r1[29] = 1.250000_f32;
            a_r1[30] = -1.000000_f32;
            a_r1[31] = -3.000000_f32;
            let mut a_r2: Vec<f32> = vec![0.0f32; 2048];
            a_r2[0] = -3.000000_f32;
            a_r2[1] = 0.250000_f32;
            a_r2[2] = 0.750000_f32;
            a_r2[3] = -2.250000_f32;
            a_r2[4] = 0.750000_f32;
            a_r2[5] = 0.750000_f32;
            a_r2[6] = -3.750000_f32;
            a_r2[7] = 3.250000_f32;
            a_r2[8] = 2.250000_f32;
            a_r2[9] = 2.500000_f32;
            a_r2[10] = -0.750000_f32;
            a_r2[11] = 2.000000_f32;
            a_r2[12] = -1.000000_f32;
            a_r2[13] = 0.250000_f32;
            a_r2[14] = -1.750000_f32;
            a_r2[15] = -1.250000_f32;
            a_r2[16] = -1.250000_f32;
            a_r2[17] = 1.250000_f32;
            a_r2[18] = 0.750000_f32;
            a_r2[19] = -1.750000_f32;
            a_r2[20] = 2.500000_f32;
            a_r2[21] = 3.250000_f32;
            a_r2[22] = 2.250000_f32;
            a_r2[23] = -0.250000_f32;
            a_r2[24] = -1.250000_f32;
            a_r2[25] = -2.000000_f32;
            a_r2[26] = 1.250000_f32;
            a_r2[27] = 0.500000_f32;
            a_r2[28] = 1.500000_f32;
            a_r2[29] = 3.750000_f32;
            a_r2[30] = 3.250000_f32;
            a_r2[31] = -0.500000_f32;
            let mut a_x1: Vec<f32> = vec![0.0f32; 2048];
            a_x1[0] = -1.750000_f32;
            a_x1[1] = -3.250000_f32;
            a_x1[2] = -3.750000_f32;
            a_x1[3] = 1.000000_f32;
            a_x1[4] = -0.750000_f32;
            a_x1[5] = -3.750000_f32;
            a_x1[6] = -3.250000_f32;
            a_x1[7] = 0.250000_f32;
            a_x1[8] = -2.750000_f32;
            a_x1[9] = 0.500000_f32;
            a_x1[10] = 2.750000_f32;
            a_x1[11] = -3.750000_f32;
            a_x1[12] = 3.250000_f32;
            a_x1[13] = 0.500000_f32;
            a_x1[14] = -1.250000_f32;
            a_x1[15] = -1.750000_f32;
            a_x1[16] = -3.750000_f32;
            a_x1[17] = 0.250000_f32;
            a_x1[18] = 3.500000_f32;
            a_x1[19] = -2.000000_f32;
            a_x1[20] = -3.750000_f32;
            a_x1[21] = 3.250000_f32;
            a_x1[22] = -1.500000_f32;
            a_x1[23] = -1.500000_f32;
            a_x1[24] = -3.750000_f32;
            a_x1[25] = 1.000000_f32;
            a_x1[26] = -0.500000_f32;
            a_x1[27] = -0.250000_f32;
            a_x1[28] = -3.500000_f32;
            a_x1[29] = 1.250000_f32;
            a_x1[30] = -3.000000_f32;
            a_x1[31] = 0.500000_f32;
            let mut a_x2: Vec<f32> = vec![0.0f32; 2048];
            a_x2[0] = -2.250000_f32;
            a_x2[1] = 1.500000_f32;
            a_x2[2] = 0.750000_f32;
            a_x2[3] = 3.000000_f32;
            a_x2[4] = -0.500000_f32;
            a_x2[5] = 1.750000_f32;
            a_x2[6] = -2.000000_f32;
            a_x2[7] = -0.750000_f32;
            a_x2[8] = 0.750000_f32;
            a_x2[9] = 2.750000_f32;
            a_x2[10] = -2.250000_f32;
            a_x2[11] = 0.500000_f32;
            a_x2[12] = -3.000000_f32;
            a_x2[13] = 0.250000_f32;
            a_x2[14] = -1.000000_f32;
            a_x2[15] = -3.750000_f32;
            a_x2[16] = 2.000000_f32;
            a_x2[17] = -1.750000_f32;
            a_x2[18] = 3.250000_f32;
            a_x2[19] = -2.750000_f32;
            a_x2[20] = -3.250000_f32;
            a_x2[21] = 0.750000_f32;
            a_x2[22] = -1.250000_f32;
            a_x2[23] = 0.750000_f32;
            a_x2[24] = 0.250000_f32;
            a_x2[25] = -0.750000_f32;
            a_x2[26] = -3.500000_f32;
            a_x2[27] = 3.500000_f32;
            a_x2[28] = -2.250000_f32;
            a_x2[29] = -2.500000_f32;
            a_x2[30] = -1.250000_f32;
            a_x2[31] = 1.750000_f32;
            let mut a_h: Vec<f32> = vec![0.0f32; 2048];
            a_h[0] = 2.250000_f32;
            a_h[1] = 3.000000_f32;
            a_h[2] = -2.500000_f32;
            a_h[3] = 1.750000_f32;
            a_h[4] = -2.500000_f32;
            a_h[5] = -2.500000_f32;
            a_h[6] = -0.750000_f32;
            a_h[7] = -3.000000_f32;
            a_h[8] = -0.500000_f32;
            a_h[9] = -0.250000_f32;
            a_h[10] = 3.750000_f32;
            a_h[11] = 3.750000_f32;
            a_h[12] = -0.500000_f32;
            a_h[13] = 2.750000_f32;
            a_h[14] = 2.000000_f32;
            a_h[15] = -3.500000_f32;
            a_h[16] = 0.250000_f32;
            a_h[17] = 0.250000_f32;
            a_h[18] = -3.250000_f32;
            a_h[19] = -2.750000_f32;
            a_h[20] = -2.500000_f32;
            a_h[21] = 3.750000_f32;
            a_h[22] = -2.000000_f32;
            a_h[23] = 0.250000_f32;
            a_h[24] = -0.750000_f32;
            a_h[25] = -0.750000_f32;
            a_h[26] = 1.000000_f32;
            a_h[27] = -2.250000_f32;
            a_h[28] = -1.500000_f32;
            a_h[29] = 3.250000_f32;
            a_h[30] = -0.750000_f32;
            a_h[31] = -3.750000_f32;
            let mut a_s: Vec<f32> = vec![0.0f32; 2048];
            a_s[0] = 0.750000_f32;
            a_s[1] = 3.500000_f32;
            a_s[2] = -2.250000_f32;
            a_s[3] = 2.000000_f32;
            a_s[4] = 1.500000_f32;
            a_s[5] = -1.750000_f32;
            a_s[6] = 0.750000_f32;
            a_s[7] = 0.750000_f32;
            a_s[8] = -1.000000_f32;
            a_s[9] = -3.250000_f32;
            a_s[10] = 0.500000_f32;
            a_s[11] = 1.500000_f32;
            a_s[12] = -1.000000_f32;
            a_s[13] = -0.500000_f32;
            a_s[14] = -1.500000_f32;
            a_s[15] = -0.750000_f32;
            a_s[16] = -3.500000_f32;
            a_s[17] = -1.750000_f32;
            a_s[18] = -2.000000_f32;
            a_s[19] = 2.750000_f32;
            a_s[20] = 2.500000_f32;
            a_s[21] = -1.250000_f32;
            a_s[22] = -2.750000_f32;
            a_s[23] = 3.500000_f32;
            a_s[24] = -2.750000_f32;
            a_s[25] = 1.750000_f32;
            a_s[26] = 3.500000_f32;
            a_s[27] = -2.000000_f32;
            a_s[28] = -2.250000_f32;
            a_s[29] = -2.500000_f32;
            a_s[30] = 2.000000_f32;
            a_s[31] = 0.750000_f32;
            let mut a_vm: Vec<f32> = vec![0.0f32; 2048];
            a_vm[0] = -0.750000_f32;
            a_vm[1] = -3.500000_f32;
            a_vm[2] = 2.250000_f32;
            a_vm[3] = 2.750000_f32;
            a_vm[4] = 3.250000_f32;
            a_vm[5] = -3.750000_f32;
            a_vm[6] = 1.500000_f32;
            a_vm[7] = -1.500000_f32;
            a_vm[8] = 2.500000_f32;
            a_vm[9] = -1.000000_f32;
            a_vm[10] = 1.750000_f32;
            a_vm[11] = -3.500000_f32;
            a_vm[12] = -2.500000_f32;
            a_vm[13] = 1.750000_f32;
            a_vm[14] = -3.250000_f32;
            a_vm[15] = -2.750000_f32;
            a_vm[16] = 1.750000_f32;
            a_vm[17] = 1.250000_f32;
            a_vm[18] = 3.750000_f32;
            a_vm[19] = 3.500000_f32;
            a_vm[20] = 3.500000_f32;
            a_vm[21] = -2.500000_f32;
            a_vm[22] = -1.250000_f32;
            a_vm[23] = -2.500000_f32;
            a_vm[24] = 0.750000_f32;
            a_vm[25] = -3.750000_f32;
            a_vm[26] = -1.000000_f32;
            a_vm[27] = 1.250000_f32;
            a_vm[28] = -0.250000_f32;
            a_vm[29] = -3.250000_f32;
            a_vm[30] = 2.750000_f32;
            a_vm[31] = 1.250000_f32;
            let mut a_tb1: Vec<f32> = vec![0.0f32; 2048];
            a_tb1[0] = -2.250000_f32;
            a_tb1[1] = -1.500000_f32;
            a_tb1[2] = 3.250000_f32;
            a_tb1[3] = -1.250000_f32;
            a_tb1[4] = 0.500000_f32;
            a_tb1[5] = 0.500000_f32;
            a_tb1[6] = -2.500000_f32;
            a_tb1[7] = 3.750000_f32;
            a_tb1[8] = 1.250000_f32;
            a_tb1[9] = 0.250000_f32;
            a_tb1[10] = -1.250000_f32;
            a_tb1[11] = -2.500000_f32;
            a_tb1[12] = -2.750000_f32;
            a_tb1[13] = 1.250000_f32;
            a_tb1[14] = 0.500000_f32;
            a_tb1[15] = -0.250000_f32;
            a_tb1[16] = 1.250000_f32;
            a_tb1[17] = -1.750000_f32;
            a_tb1[18] = 1.750000_f32;
            a_tb1[19] = -1.500000_f32;
            a_tb1[20] = -2.500000_f32;
            a_tb1[21] = -3.000000_f32;
            a_tb1[22] = -1.250000_f32;
            a_tb1[23] = 1.750000_f32;
            a_tb1[24] = -2.500000_f32;
            a_tb1[25] = -3.750000_f32;
            a_tb1[26] = 3.750000_f32;
            a_tb1[27] = -3.750000_f32;
            a_tb1[28] = 0.500000_f32;
            a_tb1[29] = 3.250000_f32;
            a_tb1[30] = 2.250000_f32;
            a_tb1[31] = 0.750000_f32;
            let mut a_tb2: Vec<f32> = vec![0.0f32; 2048];
            a_tb2[0] = -0.250000_f32;
            a_tb2[1] = -0.500000_f32;
            a_tb2[2] = 0.250000_f32;
            a_tb2[3] = -1.250000_f32;
            a_tb2[4] = -3.250000_f32;
            a_tb2[5] = 2.750000_f32;
            a_tb2[6] = 3.500000_f32;
            a_tb2[7] = -3.750000_f32;
            a_tb2[8] = 3.500000_f32;
            a_tb2[9] = 0.750000_f32;
            a_tb2[10] = -1.500000_f32;
            a_tb2[11] = 3.250000_f32;
            a_tb2[12] = -2.500000_f32;
            a_tb2[13] = -3.750000_f32;
            a_tb2[14] = 3.500000_f32;
            a_tb2[15] = -3.250000_f32;
            a_tb2[16] = 2.750000_f32;
            a_tb2[17] = 1.500000_f32;
            a_tb2[18] = 2.750000_f32;
            a_tb2[19] = -3.000000_f32;
            a_tb2[20] = -1.250000_f32;
            a_tb2[21] = -2.000000_f32;
            a_tb2[22] = 1.500000_f32;
            a_tb2[23] = -2.500000_f32;
            a_tb2[24] = 3.000000_f32;
            a_tb2[25] = 0.500000_f32;
            a_tb2[26] = -2.500000_f32;
            a_tb2[27] = 3.000000_f32;
            a_tb2[28] = -0.750000_f32;
            a_tb2[29] = -0.250000_f32;
            a_tb2[30] = -2.500000_f32;
            a_tb2[31] = 0.250000_f32;
            let mut a_w: Vec<f32> = vec![0.0f32; 2048];
            a_w[0] = -1.000000_f32;
            a_w[1] = -1.750000_f32;
            a_w[2] = -2.750000_f32;
            a_w[3] = -3.250000_f32;
            a_w[4] = 3.250000_f32;
            a_w[5] = 0.750000_f32;
            a_w[6] = -2.000000_f32;
            a_w[7] = 0.750000_f32;
            a_w[8] = -1.250000_f32;
            a_w[9] = 0.250000_f32;
            a_w[10] = -1.750000_f32;
            a_w[11] = 1.750000_f32;
            a_w[12] = -3.000000_f32;
            a_w[13] = 0.750000_f32;
            a_w[14] = 2.250000_f32;
            a_w[15] = 3.000000_f32;
            a_w[16] = 0.750000_f32;
            a_w[17] = -2.750000_f32;
            a_w[18] = -2.000000_f32;
            a_w[19] = -2.000000_f32;
            a_w[20] = -1.750000_f32;
            a_w[21] = -3.000000_f32;
            a_w[22] = 0.750000_f32;
            a_w[23] = 1.250000_f32;
            a_w[24] = 1.500000_f32;
            a_w[25] = 1.500000_f32;
            a_w[26] = -0.500000_f32;
            a_w[27] = -1.250000_f32;
            a_w[28] = 2.000000_f32;
            a_w[29] = 1.750000_f32;
            a_w[30] = -1.500000_f32;
            a_w[31] = -3.500000_f32;
            let mut a_xk: f32 = -3.500000_f32;
            let mut a_sclfac: f32 = -2.000000_f32;
            let mut a_speed: f32 = 2.250000_f32;
            let mut a_spdfac: f32 = 0.250000_f32;
            let mut a_g: f32 = 1.000000_f32;
            let mut a_ej: f32 = 1.750000_f32;
            let mut a_hmin: f32 = 2.500000_f32;
            let mut a_nstrms: i32 = 1i32;
            let mut a_pi: f32 = -1.250000_f32;
            alg06(&mut ctx, &a_r1, &mut a_r2, &a_x1, &a_x2, &a_h, &a_s, &a_vm, &a_tb1, &a_tb2, &mut a_w, a_xk, a_sclfac, a_speed, a_spdfac, a_g, a_ej, a_hmin, &mut a_nstrms, a_pi);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 2));
            for (idx0, &val) in a_r2.iter().enumerate() {
                if val == 0.0_f32 { continue; }
                out.push_str(&format!("      R2({:4})={:08X}\n", idx0 + 1, val.to_bits()));
            }
            for (idx0, &val) in a_w.iter().enumerate() {
                if val == 0.0_f32 { continue; }
                out.push_str(&format!("       W({:4})={:08X}\n", idx0 + 1, val.to_bits()));
            }
            out.push_str(&format!("  NSTRMS({:4})={:08X}\n", 1, a_nstrms as u32));
        }
        // ---- CASE 3 ----
        {
            let mut ctx = crate::commons::Context::new();
            let mut a_r1: Vec<f32> = vec![0.0f32; 2048];
            a_r1[0] = -3.500000_f32;
            a_r1[1] = 2.750000_f32;
            a_r1[2] = 2.250000_f32;
            a_r1[3] = 0.250000_f32;
            a_r1[4] = 2.000000_f32;
            a_r1[5] = 1.500000_f32;
            a_r1[6] = 2.750000_f32;
            a_r1[7] = 1.250000_f32;
            a_r1[8] = -0.250000_f32;
            a_r1[9] = -0.250000_f32;
            a_r1[10] = 1.000000_f32;
            a_r1[11] = -3.250000_f32;
            a_r1[12] = 3.750000_f32;
            a_r1[13] = 2.250000_f32;
            a_r1[14] = 2.000000_f32;
            a_r1[15] = -3.000000_f32;
            a_r1[16] = 0.500000_f32;
            a_r1[17] = -3.750000_f32;
            a_r1[18] = 2.750000_f32;
            a_r1[19] = 1.500000_f32;
            a_r1[20] = 2.500000_f32;
            a_r1[21] = 1.000000_f32;
            a_r1[22] = -0.750000_f32;
            a_r1[23] = 0.750000_f32;
            a_r1[24] = -3.500000_f32;
            a_r1[25] = -1.750000_f32;
            a_r1[26] = -2.250000_f32;
            a_r1[27] = -3.000000_f32;
            a_r1[28] = 3.000000_f32;
            a_r1[29] = 2.750000_f32;
            a_r1[30] = 2.250000_f32;
            a_r1[31] = 1.000000_f32;
            let mut a_r2: Vec<f32> = vec![0.0f32; 2048];
            a_r2[0] = 0.750000_f32;
            a_r2[1] = -0.750000_f32;
            a_r2[2] = 0.750000_f32;
            a_r2[3] = -0.750000_f32;
            a_r2[4] = 2.250000_f32;
            a_r2[5] = 2.250000_f32;
            a_r2[6] = 0.750000_f32;
            a_r2[7] = -1.750000_f32;
            a_r2[8] = -3.000000_f32;
            a_r2[9] = 1.250000_f32;
            a_r2[10] = 3.000000_f32;
            a_r2[11] = 2.750000_f32;
            a_r2[12] = -1.250000_f32;
            a_r2[13] = 3.000000_f32;
            a_r2[14] = -1.750000_f32;
            a_r2[15] = -0.750000_f32;
            a_r2[16] = -2.250000_f32;
            a_r2[17] = -0.250000_f32;
            a_r2[18] = -0.500000_f32;
            a_r2[19] = 1.250000_f32;
            a_r2[20] = 3.500000_f32;
            a_r2[21] = 2.250000_f32;
            a_r2[22] = 0.250000_f32;
            a_r2[23] = -3.750000_f32;
            a_r2[24] = -0.250000_f32;
            a_r2[25] = 1.000000_f32;
            a_r2[26] = -3.750000_f32;
            a_r2[27] = 3.750000_f32;
            a_r2[28] = 2.000000_f32;
            a_r2[29] = -0.750000_f32;
            a_r2[30] = -0.750000_f32;
            a_r2[31] = 0.500000_f32;
            let mut a_x1: Vec<f32> = vec![0.0f32; 2048];
            a_x1[0] = 3.500000_f32;
            a_x1[1] = -3.500000_f32;
            a_x1[2] = 3.750000_f32;
            a_x1[3] = -0.250000_f32;
            a_x1[4] = -2.750000_f32;
            a_x1[5] = -3.500000_f32;
            a_x1[6] = 3.500000_f32;
            a_x1[7] = 0.500000_f32;
            a_x1[8] = 1.000000_f32;
            a_x1[9] = 1.000000_f32;
            a_x1[10] = 3.750000_f32;
            a_x1[11] = -1.250000_f32;
            a_x1[12] = -1.500000_f32;
            a_x1[13] = -3.250000_f32;
            a_x1[14] = 3.250000_f32;
            a_x1[15] = 1.500000_f32;
            a_x1[16] = 2.250000_f32;
            a_x1[17] = 3.250000_f32;
            a_x1[18] = -3.250000_f32;
            a_x1[19] = -2.750000_f32;
            a_x1[20] = -1.250000_f32;
            a_x1[21] = 1.500000_f32;
            a_x1[22] = 1.250000_f32;
            a_x1[23] = 2.250000_f32;
            a_x1[24] = 2.000000_f32;
            a_x1[25] = 1.750000_f32;
            a_x1[26] = 2.500000_f32;
            a_x1[27] = -1.750000_f32;
            a_x1[28] = 0.500000_f32;
            a_x1[29] = -3.000000_f32;
            a_x1[30] = 0.750000_f32;
            a_x1[31] = 0.750000_f32;
            let mut a_x2: Vec<f32> = vec![0.0f32; 2048];
            a_x2[0] = -1.000000_f32;
            a_x2[1] = -1.500000_f32;
            a_x2[2] = 2.250000_f32;
            a_x2[3] = -3.500000_f32;
            a_x2[4] = 3.250000_f32;
            a_x2[5] = 0.250000_f32;
            a_x2[6] = -1.500000_f32;
            a_x2[7] = 2.250000_f32;
            a_x2[8] = -1.750000_f32;
            a_x2[9] = 1.750000_f32;
            a_x2[10] = -2.500000_f32;
            a_x2[11] = 3.000000_f32;
            a_x2[12] = -3.250000_f32;
            a_x2[13] = -1.250000_f32;
            a_x2[14] = -0.250000_f32;
            a_x2[15] = -2.000000_f32;
            a_x2[16] = 0.750000_f32;
            a_x2[17] = -2.000000_f32;
            a_x2[18] = 2.500000_f32;
            a_x2[19] = -0.750000_f32;
            a_x2[20] = 2.500000_f32;
            a_x2[21] = 1.000000_f32;
            a_x2[22] = 1.750000_f32;
            a_x2[23] = 3.250000_f32;
            a_x2[24] = 2.500000_f32;
            a_x2[25] = -2.750000_f32;
            a_x2[26] = -2.000000_f32;
            a_x2[27] = 0.750000_f32;
            a_x2[28] = -3.000000_f32;
            a_x2[29] = 1.000000_f32;
            a_x2[30] = 3.750000_f32;
            a_x2[31] = -2.250000_f32;
            let mut a_h: Vec<f32> = vec![0.0f32; 2048];
            a_h[0] = -1.250000_f32;
            a_h[1] = -3.750000_f32;
            a_h[2] = -3.500000_f32;
            a_h[3] = -1.000000_f32;
            a_h[4] = -2.250000_f32;
            a_h[5] = -1.250000_f32;
            a_h[6] = 0.250000_f32;
            a_h[7] = -2.750000_f32;
            a_h[8] = -2.750000_f32;
            a_h[9] = -3.750000_f32;
            a_h[10] = -3.000000_f32;
            a_h[11] = -1.250000_f32;
            a_h[12] = -1.500000_f32;
            a_h[13] = 0.750000_f32;
            a_h[14] = -1.000000_f32;
            a_h[15] = 2.250000_f32;
            a_h[16] = -2.500000_f32;
            a_h[17] = -3.000000_f32;
            a_h[18] = 2.250000_f32;
            a_h[19] = 0.500000_f32;
            a_h[20] = -1.000000_f32;
            a_h[21] = -1.250000_f32;
            a_h[22] = -1.500000_f32;
            a_h[23] = 2.750000_f32;
            a_h[24] = 3.750000_f32;
            a_h[25] = -0.750000_f32;
            a_h[26] = -2.750000_f32;
            a_h[27] = -3.750000_f32;
            a_h[28] = -3.500000_f32;
            a_h[29] = 2.500000_f32;
            a_h[30] = -1.250000_f32;
            a_h[31] = -1.250000_f32;
            let mut a_s: Vec<f32> = vec![0.0f32; 2048];
            a_s[0] = -2.250000_f32;
            a_s[1] = -0.250000_f32;
            a_s[2] = -3.250000_f32;
            a_s[3] = 2.000000_f32;
            a_s[4] = -2.500000_f32;
            a_s[5] = 3.500000_f32;
            a_s[6] = 2.500000_f32;
            a_s[7] = -1.750000_f32;
            a_s[8] = 1.750000_f32;
            a_s[9] = -2.000000_f32;
            a_s[10] = -1.500000_f32;
            a_s[11] = 1.500000_f32;
            a_s[12] = -0.500000_f32;
            a_s[13] = 1.000000_f32;
            a_s[14] = -0.500000_f32;
            a_s[15] = 3.750000_f32;
            a_s[16] = -3.000000_f32;
            a_s[17] = -3.500000_f32;
            a_s[18] = -1.750000_f32;
            a_s[19] = -3.000000_f32;
            a_s[20] = -3.750000_f32;
            a_s[21] = 0.250000_f32;
            a_s[22] = -1.500000_f32;
            a_s[23] = 0.500000_f32;
            a_s[24] = -1.500000_f32;
            a_s[25] = 2.750000_f32;
            a_s[26] = -3.000000_f32;
            a_s[27] = 3.250000_f32;
            a_s[28] = 2.500000_f32;
            a_s[29] = 2.250000_f32;
            a_s[30] = -3.750000_f32;
            a_s[31] = -2.250000_f32;
            let mut a_vm: Vec<f32> = vec![0.0f32; 2048];
            a_vm[0] = 2.750000_f32;
            a_vm[1] = -1.250000_f32;
            a_vm[2] = 1.750000_f32;
            a_vm[3] = -1.750000_f32;
            a_vm[4] = -2.500000_f32;
            a_vm[5] = 3.000000_f32;
            a_vm[6] = 3.000000_f32;
            a_vm[7] = -3.500000_f32;
            a_vm[8] = 3.500000_f32;
            a_vm[9] = 2.000000_f32;
            a_vm[10] = -2.500000_f32;
            a_vm[11] = 0.500000_f32;
            a_vm[12] = 3.750000_f32;
            a_vm[13] = -2.750000_f32;
            a_vm[14] = -3.000000_f32;
            a_vm[15] = 1.250000_f32;
            a_vm[16] = -2.250000_f32;
            a_vm[17] = -0.250000_f32;
            a_vm[18] = 0.750000_f32;
            a_vm[19] = 0.750000_f32;
            a_vm[20] = 2.750000_f32;
            a_vm[21] = -1.500000_f32;
            a_vm[22] = -1.250000_f32;
            a_vm[23] = -0.250000_f32;
            a_vm[24] = 2.000000_f32;
            a_vm[25] = -2.750000_f32;
            a_vm[26] = -1.000000_f32;
            a_vm[27] = 3.500000_f32;
            a_vm[28] = -1.750000_f32;
            a_vm[29] = -0.500000_f32;
            a_vm[30] = -3.250000_f32;
            a_vm[31] = 3.500000_f32;
            let mut a_tb1: Vec<f32> = vec![0.0f32; 2048];
            a_tb1[0] = -0.250000_f32;
            a_tb1[1] = 3.000000_f32;
            a_tb1[2] = -3.250000_f32;
            a_tb1[3] = -2.250000_f32;
            a_tb1[4] = 2.250000_f32;
            a_tb1[5] = -1.000000_f32;
            a_tb1[6] = 2.500000_f32;
            a_tb1[7] = -0.250000_f32;
            a_tb1[8] = -3.750000_f32;
            a_tb1[9] = -1.250000_f32;
            a_tb1[10] = 3.250000_f32;
            a_tb1[11] = -2.000000_f32;
            a_tb1[12] = 1.000000_f32;
            a_tb1[13] = 3.750000_f32;
            a_tb1[14] = 3.000000_f32;
            a_tb1[15] = 0.250000_f32;
            a_tb1[16] = 1.750000_f32;
            a_tb1[17] = 2.500000_f32;
            a_tb1[18] = -3.750000_f32;
            a_tb1[19] = 2.000000_f32;
            a_tb1[20] = 2.750000_f32;
            a_tb1[21] = 2.500000_f32;
            a_tb1[22] = -1.250000_f32;
            a_tb1[23] = -0.500000_f32;
            a_tb1[24] = -1.500000_f32;
            a_tb1[25] = 2.250000_f32;
            a_tb1[26] = 0.500000_f32;
            a_tb1[27] = 1.750000_f32;
            a_tb1[28] = -2.750000_f32;
            a_tb1[29] = 1.750000_f32;
            a_tb1[30] = 2.500000_f32;
            a_tb1[31] = -3.000000_f32;
            let mut a_tb2: Vec<f32> = vec![0.0f32; 2048];
            a_tb2[0] = 2.000000_f32;
            a_tb2[1] = 2.500000_f32;
            a_tb2[2] = 1.250000_f32;
            a_tb2[3] = -2.000000_f32;
            a_tb2[4] = -2.500000_f32;
            a_tb2[5] = -2.250000_f32;
            a_tb2[6] = 0.500000_f32;
            a_tb2[7] = -0.250000_f32;
            a_tb2[8] = -0.750000_f32;
            a_tb2[9] = -3.750000_f32;
            a_tb2[10] = -2.250000_f32;
            a_tb2[11] = 0.250000_f32;
            a_tb2[12] = -2.750000_f32;
            a_tb2[13] = -1.500000_f32;
            a_tb2[14] = 1.000000_f32;
            a_tb2[15] = -3.000000_f32;
            a_tb2[16] = 3.000000_f32;
            a_tb2[17] = 0.250000_f32;
            a_tb2[18] = -0.750000_f32;
            a_tb2[19] = 3.000000_f32;
            a_tb2[20] = -1.250000_f32;
            a_tb2[21] = -0.500000_f32;
            a_tb2[22] = 2.250000_f32;
            a_tb2[23] = -3.500000_f32;
            a_tb2[24] = 2.000000_f32;
            a_tb2[25] = 2.750000_f32;
            a_tb2[26] = -3.750000_f32;
            a_tb2[27] = -0.250000_f32;
            a_tb2[28] = -1.250000_f32;
            a_tb2[29] = -3.750000_f32;
            a_tb2[30] = 2.250000_f32;
            a_tb2[31] = -1.500000_f32;
            let mut a_w: Vec<f32> = vec![0.0f32; 2048];
            a_w[0] = -2.750000_f32;
            a_w[1] = 0.500000_f32;
            a_w[2] = 2.250000_f32;
            a_w[3] = 1.000000_f32;
            a_w[4] = 2.000000_f32;
            a_w[5] = -0.250000_f32;
            a_w[6] = 1.250000_f32;
            a_w[7] = -2.500000_f32;
            a_w[8] = -3.500000_f32;
            a_w[9] = 3.000000_f32;
            a_w[10] = -2.500000_f32;
            a_w[11] = 2.000000_f32;
            a_w[12] = 1.000000_f32;
            a_w[13] = 0.500000_f32;
            a_w[14] = -1.750000_f32;
            a_w[15] = 0.250000_f32;
            a_w[16] = 1.500000_f32;
            a_w[17] = 1.250000_f32;
            a_w[18] = 2.000000_f32;
            a_w[19] = -2.500000_f32;
            a_w[20] = -1.000000_f32;
            a_w[21] = 0.750000_f32;
            a_w[22] = -2.750000_f32;
            a_w[23] = -1.750000_f32;
            a_w[24] = 2.750000_f32;
            a_w[25] = 1.750000_f32;
            a_w[26] = -1.750000_f32;
            a_w[27] = -1.500000_f32;
            a_w[28] = 0.750000_f32;
            a_w[29] = -1.250000_f32;
            a_w[30] = 2.250000_f32;
            a_w[31] = -1.000000_f32;
            let mut a_xk: f32 = 1.250000_f32;
            let mut a_sclfac: f32 = 1.250000_f32;
            let mut a_speed: f32 = 1.000000_f32;
            let mut a_spdfac: f32 = 3.500000_f32;
            let mut a_g: f32 = -3.500000_f32;
            let mut a_ej: f32 = 2.000000_f32;
            let mut a_hmin: f32 = -3.000000_f32;
            let mut a_nstrms: i32 = 3i32;
            let mut a_pi: f32 = -1.250000_f32;
            alg06(&mut ctx, &a_r1, &mut a_r2, &a_x1, &a_x2, &a_h, &a_s, &a_vm, &a_tb1, &a_tb2, &mut a_w, a_xk, a_sclfac, a_speed, a_spdfac, a_g, a_ej, a_hmin, &mut a_nstrms, a_pi);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 3));
            for (idx0, &val) in a_r2.iter().enumerate() {
                if val == 0.0_f32 { continue; }
                out.push_str(&format!("      R2({:4})={:08X}\n", idx0 + 1, val.to_bits()));
            }
            for (idx0, &val) in a_w.iter().enumerate() {
                if val == 0.0_f32 { continue; }
                out.push_str(&format!("       W({:4})={:08X}\n", idx0 + 1, val.to_bits()));
            }
            out.push_str(&format!("  NSTRMS({:4})={:08X}\n", 1, a_nstrms as u32));
        }
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/alg06.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
