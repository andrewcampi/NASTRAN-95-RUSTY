//! Port of `vendor/nastran95/mis/alg04.f` (`SUBROUTINE ALG04`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

#[allow(unused_mut, unused_variables, unused_assignments, unused_parens, clippy::all)]
/// Port of Fortran `SUBROUTINE ALG04`.
pub fn alg04(ctx: &mut crate::commons::Context, h: &mut [f32], s: &mut [f32], vw: &mut [f32], r1: &[f32], r2: &[f32], x1: &[f32], x2: &[f32], vm: &[f32], eps: f32, sclfac: f32, g: f32, ej: f32, hmin: f32, vmin: f32, psmid: f32, nstrms: &mut i32, log2: i32, lnct: &mut i32, ifail: &mut i32) {
    let mut delr: [f32; 20] = [0.0f32; 20];
    let mut delz: f32 = 0.0f32;
    let mut flow: f32 = 0.0f32;
    let mut hdn: [f32; 21] = [0.0f32; 21];
    let mut hsdn: [f32; 21] = [0.0f32; 21];
    let mut hsup: [f32; 21] = [0.0f32; 21];
    let mut hup: [f32; 21] = [0.0f32; 21];
    let mut imid: i32 = 0i32;
    let mut istep: i32 = 0i32;
    let mut itub: i32 = 0i32;
    let mut j: i32 = 0i32;
    let mut j1: i32 = 0i32;
    let mut j2: i32 = 0i32;
    let mut j21: i32 = 0i32;
    let mut jj: i32 = 0i32;
    let mut jstep: i32 = 0i32;
    let mut k: i32 = 0i32;
    let mut kk: i32 = 0i32;
    let mut kstep: i32 = 0i32;
    let mut psdn: [f32; 21] = [0.0f32; 21];
    let mut psup: [f32; 21] = [0.0f32; 21];
    let mut q1: f32 = 0.0f32;
    let mut q2: f32 = 0.0f32;
    let mut r: [f32; 21] = [0.0f32; 21];
    let mut rmid: [f32; 20] = [0.0f32; 20];
    let mut sdn: [f32; 21] = [0.0f32; 21];
    let mut sup: [f32; 21] = [0.0f32; 21];
    let mut vm2: f32 = 0.0f32;
    let mut vwdn: [f32; 21] = [0.0f32; 21];
    let mut vwfun: [f32; 21] = [0.0f32; 21];
    let mut vwup: [f32; 21] = [0.0f32; 21];
    let mut vzdn: [f32; 21] = [0.0f32; 21];
    let mut vzfun: [f32; 21] = [0.0f32; 21];
    let mut vzup: [f32; 21] = [0.0f32; 21];
    let mut x3: f32 = 0.0f32;
    let mut x4: f32 = 0.0f32;
    let mut xx1: [f32; 21] = [0.0f32; 21];
    let mut xx2: [f32; 21] = [0.0f32; 21];
    let mut __do_end_57: i32 = 0;
    let mut __do_step_57: i32 = 1;
    let mut __do_end_109: i32 = 0;
    let mut __do_step_109: i32 = 1;
    let mut __label: i32 = 0;
    'dispatch: loop {
        match __label {
            0 => {
                j = 1;
                let __do_end_9 = (*nstrms);
                let __do_step_9 = 1;
                while (__do_step_9 > 0 && j <= __do_end_9) || (__do_step_9 < 0 && j >= __do_end_9) {
                    r[etch_f77_rt::f_idx(j)] = (r1[etch_f77_rt::f_idx(j)]+r2[etch_f77_rt::f_idx(j)])*0.5_f32;
                    j = j + __do_step_9;
                }
                q1 = r[etch_f77_rt::f_idx((*nstrms))]-r[etch_f77_rt::f_idx(1)];
                q2 = vm[etch_f77_rt::f_idx(1)];
                j = 2;
                let __do_end_13 = (*nstrms);
                let __do_step_13 = 1;
                while (__do_step_13 > 0 && j <= __do_end_13) || (__do_step_13 < 0 && j >= __do_end_13) {
                    if r[etch_f77_rt::f_idx(j)]-r[etch_f77_rt::f_idx(j-1)] < q1 {
                        q1 = r[etch_f77_rt::f_idx(j)]-r[etch_f77_rt::f_idx(j-1)];
                    }
                    if vm[etch_f77_rt::f_idx(j)] < q2 {
                        q2 = vm[etch_f77_rt::f_idx(j)];
                    }
                    j = j + __do_step_13;
                }
                delz = q2*(q1).powi(2)/(eps*sclfac)*0.25_f32;
                q1 = (x2[etch_f77_rt::f_idx(1)]+x2[etch_f77_rt::f_idx((*nstrms))]-x1[etch_f77_rt::f_idx(1)]-x1[etch_f77_rt::f_idx((*nstrms))])*0.5_f32;
                istep = (q1/delz+1.0) as i32;
                delz = q1/((istep) as f32);
                vm2 = (vmin).powi(2);
                itub = (*nstrms)-1;
                imid = (*nstrms)/2+1;
                j = 1;
                let __do_end_24 = (*nstrms);
                let __do_step_24 = 1;
                while (__do_step_24 > 0 && j <= __do_end_24) || (__do_step_24 < 0 && j >= __do_end_24) {
                    psup[etch_f77_rt::f_idx(j)] = psmid;
                    hup[etch_f77_rt::f_idx(j)] = h[etch_f77_rt::f_idx(j)];
                    vwup[etch_f77_rt::f_idx(j)] = vw[etch_f77_rt::f_idx(j)];
                    sup[etch_f77_rt::f_idx(j)] = s[etch_f77_rt::f_idx(j)];
                    j = j + __do_step_24;
                }
                j = 1;
                let __do_end_29 = itub;
                let __do_step_29 = 1;
                while (__do_step_29 > 0 && j <= __do_end_29) || (__do_step_29 < 0 && j >= __do_end_29) {
                    rmid[etch_f77_rt::f_idx(j)] = (r[etch_f77_rt::f_idx(j)]+r[etch_f77_rt::f_idx(j+1)])*0.5_f32;
                    delr[etch_f77_rt::f_idx(j)] = r[etch_f77_rt::f_idx(j+1)]-r[etch_f77_rt::f_idx(j)];
                    j = j + __do_step_29;
                }
                (*ifail) = 0;
                kstep = 1;
                __label = 130;
            }
            130 => {
                crate::alg29::alg29(&vwup, &r, &mut xx2, (*nstrms));
                j = 1;
                let __do_end_35 = (*nstrms);
                let __do_step_35 = 1;
                while (__do_step_35 > 0 && j <= __do_end_35) || (__do_step_35 < 0 && j >= __do_end_35) {
                    vwfun[etch_f77_rt::f_idx(j)] = eps/r[etch_f77_rt::f_idx(j)]*(xx2[etch_f77_rt::f_idx(j)]-vwup[etch_f77_rt::f_idx(j)]/r[etch_f77_rt::f_idx(j)])*sclfac;
                    j = j + __do_step_35;
                }
                if kstep > 1 {
                    __label = 280;
                    continue 'dispatch;
                }
                jstep = 1;
                j1 = imid;
                __label = 190;
            }
            190 => {
                j2 = j1+jstep;
                jj = j1;
                if jstep == -1 {
                    jj = j2;
                }
                q1 = ((vwup[etch_f77_rt::f_idx(j1)]+vwup[etch_f77_rt::f_idx(j2)])*0.5_f32).powi(2)/rmid[etch_f77_rt::f_idx(jj)];
                q1 = delr[etch_f77_rt::f_idx(jj)]*q1*((jstep) as f32);
                x3 = (sup[etch_f77_rt::f_idx(j1)]+sup[etch_f77_rt::f_idx(j2)])*0.5_f32;
                k = 1;
                __label = 200;
            }
            200 => {
                q2 = crate::alg2::alg2(ctx, x3, (psup[etch_f77_rt::f_idx(j1)]+psup[etch_f77_rt::f_idx(j2)])*0.5_f32);
                if q2 >= hmin {
                    __label = 210;
                    continue 'dispatch;
                }
                (*ifail) = 1;
                __label = 600;
                continue 'dispatch;
            }
            210 => {
                q2 = crate::alg5::alg5(ctx, q2, x3)/g;
                x4 = psup[etch_f77_rt::f_idx(j2)];
                psup[etch_f77_rt::f_idx(j2)] = psup[etch_f77_rt::f_idx(j1)]+q1*q2;
                if f32::abs(x4/psup[etch_f77_rt::f_idx(j2)]-1.0_f32) <= 1.0e-5_f32 {
                    __label = 220;
                    continue 'dispatch;
                }
                k = k+1;
                if k <= 10 {
                    __label = 200;
                    continue 'dispatch;
                }
                (*ifail) = 2;
                __label = 600;
                continue 'dispatch;
            }
            220 => {
                if j2 == 1 {
                    __label = 240;
                    continue 'dispatch;
                }
                if j2 == (*nstrms) {
                    __label = 230;
                    continue 'dispatch;
                }
                j1 = j2;
                __label = 190;
                continue 'dispatch;
            }
            230 => {
                jstep = -1;
                j1 = imid;
                __label = 190;
                continue 'dispatch;
            }
            240 => {
                j = 1;
                __do_end_57 = (*nstrms);
                __do_step_57 = 1;
                if (__do_step_57 > 0 && j <= __do_end_57) || (__do_step_57 < 0 && j >= __do_end_57) {
                    __label = 1000057;
                } else {
                    __label = 2000057;
                }
            }
            1000057 => {
                hsup[etch_f77_rt::f_idx(j)] = crate::alg2::alg2(ctx, sup[etch_f77_rt::f_idx(j)], psup[etch_f77_rt::f_idx(j)]);
                if hsup[etch_f77_rt::f_idx(j)] >= hmin {
                    __label = 250;
                    continue 'dispatch;
                }
                (*ifail) = 3;
                __label = 600;
                continue 'dispatch;
            }
            250 => {
                q1 = 2.0_f32*g*ej*(hup[etch_f77_rt::f_idx(j)]-hsup[etch_f77_rt::f_idx(j)])-(vwup[etch_f77_rt::f_idx(j)]).powi(2);
                if q1 >= vm2 {
                    __label = 260;
                    continue 'dispatch;
                }
                (*ifail) = 4;
                __label = 600;
                continue 'dispatch;
            }
            260 => {
                vzup[etch_f77_rt::f_idx(j)] = f32::sqrt(q1);
                j = j + __do_step_57;
                if (__do_step_57 > 0 && j <= __do_end_57) || (__do_step_57 < 0 && j >= __do_end_57) {
                    __label = 1000057;
                    continue 'dispatch;
                }
                __label = 2000057;
            }
            2000057 => {
                flow = 0.0_f32;
                j = 1;
                let __do_end_77 = itub;
                let __do_step_77 = 1;
                while (__do_step_77 > 0 && j <= __do_end_77) || (__do_step_77 < 0 && j >= __do_end_77) {
                    flow = flow+((r[etch_f77_rt::f_idx(j+1)]).powi(2)-(r[etch_f77_rt::f_idx(j)]).powi(2))*(vzup[etch_f77_rt::f_idx(j)]+vzup[etch_f77_rt::f_idx(j+1)])*crate::alg5::alg5(ctx, (hsup[etch_f77_rt::f_idx(j)]+hsup[etch_f77_rt::f_idx(j+1)])*0.5_f32, (sup[etch_f77_rt::f_idx(j)]+sup[etch_f77_rt::f_idx(j+1)])*0.5_f32);
                    j = j + __do_step_77;
                }
                __label = 280;
            }
            280 => {
                crate::alg29::alg29(&hsup, &r, &mut xx2, (*nstrms));
                j = 1;
                let __do_end_81 = (*nstrms);
                let __do_step_81 = 1;
                while (__do_step_81 > 0 && j <= __do_end_81) || (__do_step_81 < 0 && j >= __do_end_81) {
                    hdn[etch_f77_rt::f_idx(j)] = hup[etch_f77_rt::f_idx(j)]+delz/vzup[etch_f77_rt::f_idx(j)]*eps/r[etch_f77_rt::f_idx(j)]*xx2[etch_f77_rt::f_idx(j)]*sclfac;
                    j = j + __do_step_81;
                }
                j = 1;
                let __do_end_83 = (*nstrms);
                let __do_step_83 = 1;
                while (__do_step_83 > 0 && j <= __do_end_83) || (__do_step_83 < 0 && j >= __do_end_83) {
                    vwdn[etch_f77_rt::f_idx(j)] = vwup[etch_f77_rt::f_idx(j)]+delz/vzup[etch_f77_rt::f_idx(j)]*vwfun[etch_f77_rt::f_idx(j)];
                    j = j + __do_step_83;
                }
                crate::alg29::alg29(&vzup, &r, &mut vzfun, (*nstrms));
                j = 1;
                let __do_end_86 = (*nstrms);
                let __do_step_86 = 1;
                while (__do_step_86 > 0 && j <= __do_end_86) || (__do_step_86 < 0 && j >= __do_end_86) {
                    vzfun[etch_f77_rt::f_idx(j)] = delz*eps*sclfac*vzfun[etch_f77_rt::f_idx(j)]/r[etch_f77_rt::f_idx(j)];
                    sdn[etch_f77_rt::f_idx(j)] = sup[etch_f77_rt::f_idx(j)];
                    psdn[etch_f77_rt::f_idx(j)] = psup[etch_f77_rt::f_idx(j)];
                    j = j + __do_step_86;
                }
                kk = 1;
                __label = 340;
            }
            340 => {
                j1 = imid;
                jstep = 1;
                __label = 350;
            }
            350 => {
                j2 = j1+jstep;
                jj = j1;
                if jstep == -1 {
                    jj = j2;
                }
                q1 = ((vwdn[etch_f77_rt::f_idx(j1)]+vwdn[etch_f77_rt::f_idx(j2)])*0.5_f32).powi(2)/rmid[etch_f77_rt::f_idx(jj)];
                q1 = delr[etch_f77_rt::f_idx(jj)]*q1*((jstep) as f32);
                x3 = (sdn[etch_f77_rt::f_idx(j1)]+sdn[etch_f77_rt::f_idx(j2)])*0.5_f32;
                k = 1;
                __label = 360;
            }
            360 => {
                q2 = crate::alg2::alg2(ctx, x3, (psdn[etch_f77_rt::f_idx(j1)]+psdn[etch_f77_rt::f_idx(j2)])*0.5_f32);
                if q2 >= hmin {
                    __label = 370;
                    continue 'dispatch;
                }
                (*ifail) = 5;
                __label = 600;
                continue 'dispatch;
            }
            370 => {
                q2 = crate::alg5::alg5(ctx, q2, x3)/g;
                x4 = psdn[etch_f77_rt::f_idx(j2)];
                psdn[etch_f77_rt::f_idx(j2)] = psdn[etch_f77_rt::f_idx(j1)]+q1*q2;
                if f32::abs(x4/psdn[etch_f77_rt::f_idx(j2)]-1.0_f32) <= 1.0e-5_f32 {
                    __label = 380;
                    continue 'dispatch;
                }
                k = k+1;
                if k <= 10 {
                    __label = 360;
                    continue 'dispatch;
                }
                (*ifail) = 6;
                __label = 600;
                continue 'dispatch;
            }
            380 => {
                if j2 == 1 {
                    __label = 400;
                    continue 'dispatch;
                }
                if j2 == (*nstrms) {
                    __label = 390;
                    continue 'dispatch;
                }
                j1 = j2;
                __label = 350;
                continue 'dispatch;
            }
            390 => {
                j1 = imid;
                jstep = -1;
                __label = 350;
                continue 'dispatch;
            }
            400 => {
                j = 1;
                __do_end_109 = (*nstrms);
                __do_step_109 = 1;
                if (__do_step_109 > 0 && j <= __do_end_109) || (__do_step_109 < 0 && j >= __do_end_109) {
                    __label = 1000109;
                } else {
                    __label = 2000109;
                }
            }
            1000109 => {
                vzdn[etch_f77_rt::f_idx(j)] = vzup[etch_f77_rt::f_idx(j)]+(vzfun[etch_f77_rt::f_idx(j)]-(psdn[etch_f77_rt::f_idx(j)]-psup[etch_f77_rt::f_idx(j)])/crate::alg5::alg5(ctx, hsup[etch_f77_rt::f_idx(j)], sup[etch_f77_rt::f_idx(j)])*g)/vzup[etch_f77_rt::f_idx(j)];
                hsdn[etch_f77_rt::f_idx(j)] = hdn[etch_f77_rt::f_idx(j)]-((vzdn[etch_f77_rt::f_idx(j)]).powi(2)+(vwdn[etch_f77_rt::f_idx(j)]).powi(2))/(2.0_f32*g*ej);
                if hsdn[etch_f77_rt::f_idx(j)] >= hmin {
                    __label = 410;
                    continue 'dispatch;
                }
                (*ifail) = 7;
                __label = 600;
                continue 'dispatch;
            }
            410 => {
                sdn[etch_f77_rt::f_idx(j)] = crate::alg3::alg3(ctx, psdn[etch_f77_rt::f_idx(j)], hsdn[etch_f77_rt::f_idx(j)]);
                j = j + __do_step_109;
                if (__do_step_109 > 0 && j <= __do_end_109) || (__do_step_109 < 0 && j >= __do_end_109) {
                    __label = 1000109;
                    continue 'dispatch;
                }
                __label = 2000109;
            }
            2000109 => {
                xx1[etch_f77_rt::f_idx(1)] = 0.0_f32;
                j = 1;
                let __do_end_128 = itub;
                let __do_step_128 = 1;
                while (__do_step_128 > 0 && j <= __do_end_128) || (__do_step_128 < 0 && j >= __do_end_128) {
                    xx1[etch_f77_rt::f_idx(j+1)] = xx1[etch_f77_rt::f_idx(j)]+((r[etch_f77_rt::f_idx(j+1)]).powi(2)-(r[etch_f77_rt::f_idx(j)]).powi(2))*(vzdn[etch_f77_rt::f_idx(j+1)]+vzdn[etch_f77_rt::f_idx(j)])*crate::alg5::alg5(ctx, (hsdn[etch_f77_rt::f_idx(j)]+hsdn[etch_f77_rt::f_idx(j+1)])*0.5_f32, (sdn[etch_f77_rt::f_idx(j)]+sdn[etch_f77_rt::f_idx(j+1)])*0.5_f32);
                    j = j + __do_step_128;
                }
                q1 = xx1[etch_f77_rt::f_idx((*nstrms))];
                if f32::abs(q1/flow-1.0_f32) <= 1.0e-5_f32 && kk > 1 {
                    __label = 450;
                    continue 'dispatch;
                }
                if kk <= 15 {
                    __label = 430;
                    continue 'dispatch;
                }
                (*ifail) = 8;
                __label = 600;
                continue 'dispatch;
            }
            430 => {
                q2 = crate::alg9::alg9(ctx, hsdn[etch_f77_rt::f_idx(imid)], sdn[etch_f77_rt::f_idx(imid)], (vzdn[etch_f77_rt::f_idx(imid)]).powi(2));
                q1 = (q1-flow)*psdn[etch_f77_rt::f_idx(imid)]*q2/(flow*(1.0_f32-q2));
                j = 1;
                let __do_end_138 = (*nstrms);
                let __do_step_138 = 1;
                while (__do_step_138 > 0 && j <= __do_end_138) || (__do_step_138 < 0 && j >= __do_end_138) {
                    psdn[etch_f77_rt::f_idx(j)] = psdn[etch_f77_rt::f_idx(j)]+q1;
                    j = j + __do_step_138;
                }
                kk = kk+1;
                __label = 340;
                continue 'dispatch;
            }
            450 => {
                if kstep == istep {
                    __label = 510;
                    continue 'dispatch;
                }
                j = 1;
                let __do_end_143 = (*nstrms);
                let __do_step_143 = 1;
                while (__do_step_143 > 0 && j <= __do_end_143) || (__do_step_143 < 0 && j >= __do_end_143) {
                    psup[etch_f77_rt::f_idx(j)] = psdn[etch_f77_rt::f_idx(j)];
                    hsup[etch_f77_rt::f_idx(j)] = hsdn[etch_f77_rt::f_idx(j)];
                    vzup[etch_f77_rt::f_idx(j)] = vzdn[etch_f77_rt::f_idx(j)];
                    vwup[etch_f77_rt::f_idx(j)] = vwdn[etch_f77_rt::f_idx(j)];
                    hup[etch_f77_rt::f_idx(j)] = hdn[etch_f77_rt::f_idx(j)];
                    sup[etch_f77_rt::f_idx(j)] = sdn[etch_f77_rt::f_idx(j)];
                    j = j + __do_step_143;
                }
                kstep = kstep+1;
                __label = 130;
                continue 'dispatch;
            }
            510 => {
                j = 1;
                let __do_end_152 = (*nstrms);
                let __do_step_152 = 1;
                while (__do_step_152 > 0 && j <= __do_end_152) || (__do_step_152 < 0 && j >= __do_end_152) {
                    h[etch_f77_rt::f_idx(j)] = hdn[etch_f77_rt::f_idx(j)];
                    s[etch_f77_rt::f_idx(j)] = sdn[etch_f77_rt::f_idx(j)];
                    vw[etch_f77_rt::f_idx(j)] = vwdn[etch_f77_rt::f_idx(j)];
                    j = j + __do_step_152;
                }
                return;
            }
            600 => {
                crate::alg03::alg03(ctx, lnct, 1);
                {
                    let mut __io_args: Vec<etch_f77_rt::FmtArg> = Vec::new();
                    etch_f77_rt::push_fmt_arg(&mut __io_args, &((*ifail)));
                    let __unit: i32 = log2;
                    ctx.io.write_formatted(__unit, "5X,30HMIXING CALCULATION FAILURE NO.,I2", &__io_args);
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
    fn alg04_matches_gfortran_oracle_bit_exact() {
        let mut out = String::new();
        // ---- CASE 1 ----
        {
            let mut ctx = crate::commons::Context::new();
            let mut a_h: Vec<f32> = vec![0.0f32; 2048];
            a_h[0] = 3.750000_f32;
            a_h[1] = 3.250000_f32;
            a_h[2] = -3.250000_f32;
            a_h[3] = 0.250000_f32;
            a_h[4] = -2.000000_f32;
            a_h[5] = 0.750000_f32;
            a_h[6] = -0.250000_f32;
            a_h[7] = 3.500000_f32;
            a_h[8] = -2.250000_f32;
            a_h[9] = 3.500000_f32;
            a_h[10] = -0.500000_f32;
            a_h[11] = -0.250000_f32;
            a_h[12] = -0.750000_f32;
            a_h[13] = -1.500000_f32;
            a_h[14] = -3.000000_f32;
            a_h[15] = -1.750000_f32;
            a_h[16] = -2.250000_f32;
            a_h[17] = 2.000000_f32;
            a_h[18] = 2.500000_f32;
            a_h[19] = 0.500000_f32;
            a_h[20] = 2.500000_f32;
            a_h[21] = -1.250000_f32;
            a_h[22] = 2.500000_f32;
            a_h[23] = 1.750000_f32;
            a_h[24] = 1.500000_f32;
            a_h[25] = -2.250000_f32;
            a_h[26] = -2.000000_f32;
            a_h[27] = 2.750000_f32;
            a_h[28] = 3.250000_f32;
            a_h[29] = -2.000000_f32;
            a_h[30] = 0.750000_f32;
            a_h[31] = 0.500000_f32;
            let mut a_s: Vec<f32> = vec![0.0f32; 2048];
            a_s[0] = 3.250000_f32;
            a_s[1] = -2.750000_f32;
            a_s[2] = 0.750000_f32;
            a_s[3] = 1.000000_f32;
            a_s[4] = 0.500000_f32;
            a_s[5] = -2.000000_f32;
            a_s[6] = -3.000000_f32;
            a_s[7] = -0.750000_f32;
            a_s[8] = 0.750000_f32;
            a_s[9] = -0.500000_f32;
            a_s[10] = 0.750000_f32;
            a_s[11] = -0.250000_f32;
            a_s[12] = -1.750000_f32;
            a_s[13] = -3.750000_f32;
            a_s[14] = -0.500000_f32;
            a_s[15] = -1.500000_f32;
            a_s[16] = -3.500000_f32;
            a_s[17] = 1.250000_f32;
            a_s[18] = -3.500000_f32;
            a_s[19] = 0.250000_f32;
            a_s[20] = 2.750000_f32;
            a_s[21] = 3.500000_f32;
            a_s[22] = -0.500000_f32;
            a_s[23] = 3.000000_f32;
            a_s[24] = 1.750000_f32;
            a_s[25] = 0.250000_f32;
            a_s[26] = 2.750000_f32;
            a_s[27] = -2.500000_f32;
            a_s[28] = -0.250000_f32;
            a_s[29] = -1.250000_f32;
            a_s[30] = 2.250000_f32;
            a_s[31] = 1.000000_f32;
            let mut a_vw: Vec<f32> = vec![0.0f32; 2048];
            a_vw[0] = 2.500000_f32;
            a_vw[1] = -0.750000_f32;
            a_vw[2] = -3.250000_f32;
            a_vw[3] = 1.750000_f32;
            a_vw[4] = 3.250000_f32;
            a_vw[5] = -3.500000_f32;
            a_vw[6] = 3.750000_f32;
            a_vw[7] = 0.750000_f32;
            a_vw[8] = 2.750000_f32;
            a_vw[9] = -3.000000_f32;
            a_vw[10] = 1.250000_f32;
            a_vw[11] = 2.250000_f32;
            a_vw[12] = 1.750000_f32;
            a_vw[13] = 0.750000_f32;
            a_vw[14] = 1.750000_f32;
            a_vw[15] = 2.500000_f32;
            a_vw[16] = -2.250000_f32;
            a_vw[17] = -2.250000_f32;
            a_vw[18] = -2.500000_f32;
            a_vw[19] = 1.750000_f32;
            a_vw[20] = -3.250000_f32;
            a_vw[21] = 1.500000_f32;
            a_vw[22] = 0.750000_f32;
            a_vw[23] = -3.000000_f32;
            a_vw[24] = 3.500000_f32;
            a_vw[25] = 2.750000_f32;
            a_vw[26] = -1.000000_f32;
            a_vw[27] = -3.250000_f32;
            a_vw[28] = 2.250000_f32;
            a_vw[29] = 2.500000_f32;
            a_vw[30] = -0.250000_f32;
            a_vw[31] = 1.750000_f32;
            let mut a_r1: Vec<f32> = vec![0.0f32; 2048];
            a_r1[0] = 3.000000_f32;
            a_r1[1] = -3.250000_f32;
            a_r1[2] = 0.250000_f32;
            a_r1[3] = 0.250000_f32;
            a_r1[4] = -1.000000_f32;
            a_r1[5] = -3.500000_f32;
            a_r1[6] = -2.500000_f32;
            a_r1[7] = -1.750000_f32;
            a_r1[8] = -0.250000_f32;
            a_r1[9] = -1.250000_f32;
            a_r1[10] = -3.250000_f32;
            a_r1[11] = -2.500000_f32;
            a_r1[12] = 1.750000_f32;
            a_r1[13] = 3.500000_f32;
            a_r1[14] = -0.250000_f32;
            a_r1[15] = -1.000000_f32;
            a_r1[16] = 3.000000_f32;
            a_r1[17] = 3.500000_f32;
            a_r1[18] = 1.250000_f32;
            a_r1[19] = 0.750000_f32;
            a_r1[20] = 2.250000_f32;
            a_r1[21] = -3.500000_f32;
            a_r1[22] = 2.500000_f32;
            a_r1[23] = 2.750000_f32;
            a_r1[24] = 2.750000_f32;
            a_r1[25] = 2.000000_f32;
            a_r1[26] = -3.500000_f32;
            a_r1[27] = -3.000000_f32;
            a_r1[28] = -1.500000_f32;
            a_r1[29] = 2.750000_f32;
            a_r1[30] = -1.750000_f32;
            a_r1[31] = -1.000000_f32;
            let mut a_r2: Vec<f32> = vec![0.0f32; 2048];
            a_r2[0] = -1.500000_f32;
            a_r2[1] = -0.250000_f32;
            a_r2[2] = -0.500000_f32;
            a_r2[3] = -2.750000_f32;
            a_r2[4] = -1.000000_f32;
            a_r2[5] = -1.250000_f32;
            a_r2[6] = -1.750000_f32;
            a_r2[7] = 1.250000_f32;
            a_r2[8] = 2.000000_f32;
            a_r2[9] = -2.000000_f32;
            a_r2[10] = -1.250000_f32;
            a_r2[11] = -1.250000_f32;
            a_r2[12] = -2.500000_f32;
            a_r2[13] = 2.250000_f32;
            a_r2[14] = -3.000000_f32;
            a_r2[15] = -1.250000_f32;
            a_r2[16] = -2.000000_f32;
            a_r2[17] = -3.750000_f32;
            a_r2[18] = 2.750000_f32;
            a_r2[19] = -3.000000_f32;
            a_r2[20] = -2.000000_f32;
            a_r2[21] = 0.750000_f32;
            a_r2[22] = -3.250000_f32;
            a_r2[23] = 0.750000_f32;
            a_r2[24] = 2.250000_f32;
            a_r2[25] = 2.250000_f32;
            a_r2[26] = -2.000000_f32;
            a_r2[27] = 1.000000_f32;
            a_r2[28] = 1.750000_f32;
            a_r2[29] = -1.500000_f32;
            a_r2[30] = -2.000000_f32;
            a_r2[31] = -2.250000_f32;
            let mut a_x1: Vec<f32> = vec![0.0f32; 2048];
            a_x1[0] = -1.500000_f32;
            a_x1[1] = -1.000000_f32;
            a_x1[2] = 0.250000_f32;
            a_x1[3] = -3.500000_f32;
            a_x1[4] = 1.500000_f32;
            a_x1[5] = -3.750000_f32;
            a_x1[6] = -3.000000_f32;
            a_x1[7] = 0.250000_f32;
            a_x1[8] = 0.750000_f32;
            a_x1[9] = 2.750000_f32;
            a_x1[10] = 1.500000_f32;
            a_x1[11] = -3.250000_f32;
            a_x1[12] = 3.250000_f32;
            a_x1[13] = -2.000000_f32;
            a_x1[14] = 2.750000_f32;
            a_x1[15] = -1.500000_f32;
            a_x1[16] = 3.500000_f32;
            a_x1[17] = 2.750000_f32;
            a_x1[18] = 3.500000_f32;
            a_x1[19] = -3.000000_f32;
            a_x1[20] = 1.750000_f32;
            a_x1[21] = 0.750000_f32;
            a_x1[22] = 1.500000_f32;
            a_x1[23] = 0.250000_f32;
            a_x1[24] = 0.750000_f32;
            a_x1[25] = 3.000000_f32;
            a_x1[26] = -3.000000_f32;
            a_x1[27] = -2.750000_f32;
            a_x1[28] = 2.000000_f32;
            a_x1[29] = 1.250000_f32;
            a_x1[30] = -2.500000_f32;
            a_x1[31] = 0.750000_f32;
            let mut a_x2: Vec<f32> = vec![0.0f32; 2048];
            a_x2[0] = -0.750000_f32;
            a_x2[1] = -2.250000_f32;
            a_x2[2] = 3.500000_f32;
            a_x2[3] = -2.750000_f32;
            a_x2[4] = -0.500000_f32;
            a_x2[5] = -1.750000_f32;
            a_x2[6] = 1.000000_f32;
            a_x2[7] = -0.250000_f32;
            a_x2[8] = 0.250000_f32;
            a_x2[9] = -3.500000_f32;
            a_x2[10] = 1.750000_f32;
            a_x2[11] = 0.750000_f32;
            a_x2[12] = 2.250000_f32;
            a_x2[13] = -1.500000_f32;
            a_x2[14] = -3.250000_f32;
            a_x2[15] = 3.000000_f32;
            a_x2[16] = 0.750000_f32;
            a_x2[17] = 0.500000_f32;
            a_x2[18] = -3.250000_f32;
            a_x2[19] = 1.750000_f32;
            a_x2[20] = 0.750000_f32;
            a_x2[21] = -3.500000_f32;
            a_x2[22] = 1.250000_f32;
            a_x2[23] = -3.250000_f32;
            a_x2[24] = -3.500000_f32;
            a_x2[25] = 0.750000_f32;
            a_x2[26] = -1.750000_f32;
            a_x2[27] = -2.250000_f32;
            a_x2[28] = -2.500000_f32;
            a_x2[29] = -2.000000_f32;
            a_x2[30] = 1.750000_f32;
            a_x2[31] = 2.500000_f32;
            let mut a_vm: Vec<f32> = vec![0.0f32; 2048];
            a_vm[0] = 3.250000_f32;
            a_vm[1] = -0.500000_f32;
            a_vm[2] = 1.250000_f32;
            a_vm[3] = -2.750000_f32;
            a_vm[4] = 2.500000_f32;
            a_vm[5] = -1.750000_f32;
            a_vm[6] = -2.500000_f32;
            a_vm[7] = -1.500000_f32;
            a_vm[8] = 3.250000_f32;
            a_vm[9] = 1.000000_f32;
            a_vm[10] = -1.000000_f32;
            a_vm[11] = -2.250000_f32;
            a_vm[12] = 1.750000_f32;
            a_vm[13] = -1.500000_f32;
            a_vm[14] = -1.250000_f32;
            a_vm[15] = 1.250000_f32;
            a_vm[16] = 0.250000_f32;
            a_vm[17] = -3.250000_f32;
            a_vm[18] = 3.000000_f32;
            a_vm[19] = 2.750000_f32;
            a_vm[20] = 0.500000_f32;
            a_vm[21] = 3.000000_f32;
            a_vm[22] = -2.000000_f32;
            a_vm[23] = -0.750000_f32;
            a_vm[24] = 0.750000_f32;
            a_vm[25] = -0.750000_f32;
            a_vm[26] = 2.500000_f32;
            a_vm[27] = 0.250000_f32;
            a_vm[28] = 0.500000_f32;
            a_vm[29] = -2.250000_f32;
            a_vm[30] = 2.250000_f32;
            a_vm[31] = 2.250000_f32;
            let mut a_eps: f32 = -0.250000_f32;
            let mut a_sclfac: f32 = -1.750000_f32;
            let mut a_g: f32 = -1.750000_f32;
            let mut a_ej: f32 = 1.250000_f32;
            let mut a_hmin: f32 = 1.500000_f32;
            let mut a_vmin: f32 = 1.750000_f32;
            let mut a_psmid: f32 = -2.500000_f32;
            let mut a_nstrms: i32 = 4i32;
            let mut a_log2: i32 = 3i32;
            let mut a_lnct: i32 = 1i32;
            let mut a_ifail: i32 = 1i32;
            alg04(&mut ctx, &mut a_h, &mut a_s, &mut a_vw, &a_r1, &a_r2, &a_x1, &a_x2, &a_vm, a_eps, a_sclfac, a_g, a_ej, a_hmin, a_vmin, a_psmid, &mut a_nstrms, a_log2, &mut a_lnct, &mut a_ifail);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 1));
            for (idx0, &val) in a_h.iter().enumerate() {
                if val == 0.0_f32 { continue; }
                out.push_str(&format!("       H({:4})={:08X}\n", idx0 + 1, val.to_bits()));
            }
            for (idx0, &val) in a_s.iter().enumerate() {
                if val == 0.0_f32 { continue; }
                out.push_str(&format!("       S({:4})={:08X}\n", idx0 + 1, val.to_bits()));
            }
            for (idx0, &val) in a_vw.iter().enumerate() {
                if val == 0.0_f32 { continue; }
                out.push_str(&format!("      VW({:4})={:08X}\n", idx0 + 1, val.to_bits()));
            }
            out.push_str(&format!("  NSTRMS({:4})={:08X}\n", 1, a_nstrms as u32));
            out.push_str(&format!("    LNCT({:4})={:08X}\n", 1, a_lnct as u32));
            out.push_str(&format!("   IFAIL({:4})={:08X}\n", 1, a_ifail as u32));
        }
        // ---- CASE 2 ----
        {
            let mut ctx = crate::commons::Context::new();
            let mut a_h: Vec<f32> = vec![0.0f32; 2048];
            a_h[0] = 1.250000_f32;
            a_h[1] = 1.500000_f32;
            a_h[2] = 0.750000_f32;
            a_h[3] = -2.000000_f32;
            a_h[4] = -2.000000_f32;
            a_h[5] = 2.250000_f32;
            a_h[6] = 0.750000_f32;
            a_h[7] = -2.750000_f32;
            a_h[8] = 1.750000_f32;
            a_h[9] = 1.750000_f32;
            a_h[10] = 1.500000_f32;
            a_h[11] = -1.500000_f32;
            a_h[12] = 3.750000_f32;
            a_h[13] = 3.250000_f32;
            a_h[14] = 3.750000_f32;
            a_h[15] = 1.500000_f32;
            a_h[16] = 0.250000_f32;
            a_h[17] = 1.750000_f32;
            a_h[18] = -2.500000_f32;
            a_h[19] = 1.500000_f32;
            a_h[20] = 3.000000_f32;
            a_h[21] = 2.250000_f32;
            a_h[22] = 3.750000_f32;
            a_h[23] = -2.750000_f32;
            a_h[24] = -0.250000_f32;
            a_h[25] = 3.000000_f32;
            a_h[26] = -1.750000_f32;
            a_h[27] = -2.500000_f32;
            a_h[28] = -0.750000_f32;
            a_h[29] = 3.500000_f32;
            a_h[30] = 0.750000_f32;
            a_h[31] = -1.250000_f32;
            let mut a_s: Vec<f32> = vec![0.0f32; 2048];
            a_s[0] = 1.250000_f32;
            a_s[1] = -0.500000_f32;
            a_s[2] = 1.250000_f32;
            a_s[3] = -0.250000_f32;
            a_s[4] = 2.000000_f32;
            a_s[5] = -3.250000_f32;
            a_s[6] = -0.250000_f32;
            a_s[7] = -2.250000_f32;
            a_s[8] = -2.250000_f32;
            a_s[9] = 2.500000_f32;
            a_s[10] = -3.500000_f32;
            a_s[11] = -1.250000_f32;
            a_s[12] = 2.750000_f32;
            a_s[13] = 1.250000_f32;
            a_s[14] = 1.000000_f32;
            a_s[15] = -0.500000_f32;
            a_s[16] = -2.250000_f32;
            a_s[17] = -2.750000_f32;
            a_s[18] = -0.250000_f32;
            a_s[19] = -1.500000_f32;
            a_s[20] = -1.500000_f32;
            a_s[21] = -2.750000_f32;
            a_s[22] = -2.500000_f32;
            a_s[23] = -1.750000_f32;
            a_s[24] = 3.000000_f32;
            a_s[25] = -3.250000_f32;
            a_s[26] = -2.250000_f32;
            a_s[27] = 1.750000_f32;
            a_s[28] = 2.750000_f32;
            a_s[29] = 1.750000_f32;
            a_s[30] = -3.250000_f32;
            a_s[31] = 1.750000_f32;
            let mut a_vw: Vec<f32> = vec![0.0f32; 2048];
            a_vw[0] = 2.750000_f32;
            a_vw[1] = -0.500000_f32;
            a_vw[2] = -1.500000_f32;
            a_vw[3] = 2.250000_f32;
            a_vw[4] = -3.750000_f32;
            a_vw[5] = 3.750000_f32;
            a_vw[6] = -0.750000_f32;
            a_vw[7] = 3.000000_f32;
            a_vw[8] = -2.000000_f32;
            a_vw[9] = -2.750000_f32;
            a_vw[10] = 2.750000_f32;
            a_vw[11] = -2.000000_f32;
            a_vw[12] = -2.000000_f32;
            a_vw[13] = -1.250000_f32;
            a_vw[14] = 0.750000_f32;
            a_vw[15] = 2.250000_f32;
            a_vw[16] = -2.000000_f32;
            a_vw[17] = 0.250000_f32;
            a_vw[18] = 0.500000_f32;
            a_vw[19] = 3.000000_f32;
            a_vw[20] = 1.750000_f32;
            a_vw[21] = -2.750000_f32;
            a_vw[22] = 3.250000_f32;
            a_vw[23] = 0.250000_f32;
            a_vw[24] = -0.250000_f32;
            a_vw[25] = -2.750000_f32;
            a_vw[26] = -1.250000_f32;
            a_vw[27] = -2.500000_f32;
            a_vw[28] = -2.500000_f32;
            a_vw[29] = -3.750000_f32;
            a_vw[30] = 2.000000_f32;
            a_vw[31] = -1.750000_f32;
            let mut a_r1: Vec<f32> = vec![0.0f32; 2048];
            a_r1[0] = -2.250000_f32;
            a_r1[1] = 3.000000_f32;
            a_r1[2] = 0.250000_f32;
            a_r1[3] = -0.500000_f32;
            a_r1[4] = 0.750000_f32;
            a_r1[5] = 0.750000_f32;
            a_r1[6] = 2.500000_f32;
            a_r1[7] = 2.500000_f32;
            a_r1[8] = 3.500000_f32;
            a_r1[9] = -3.000000_f32;
            a_r1[10] = -1.500000_f32;
            a_r1[11] = -1.250000_f32;
            a_r1[12] = 2.500000_f32;
            a_r1[13] = -1.750000_f32;
            a_r1[14] = -2.500000_f32;
            a_r1[15] = 0.750000_f32;
            a_r1[16] = -3.750000_f32;
            a_r1[17] = 3.250000_f32;
            a_r1[18] = 0.250000_f32;
            a_r1[19] = 3.000000_f32;
            a_r1[20] = -1.500000_f32;
            a_r1[21] = -1.250000_f32;
            a_r1[22] = -0.500000_f32;
            a_r1[23] = 3.000000_f32;
            a_r1[24] = -1.750000_f32;
            a_r1[25] = 2.250000_f32;
            a_r1[26] = 3.000000_f32;
            a_r1[27] = -3.000000_f32;
            a_r1[28] = 0.750000_f32;
            a_r1[29] = 0.500000_f32;
            a_r1[30] = -3.500000_f32;
            a_r1[31] = 0.500000_f32;
            let mut a_r2: Vec<f32> = vec![0.0f32; 2048];
            a_r2[0] = 3.250000_f32;
            a_r2[1] = 1.000000_f32;
            a_r2[2] = 2.500000_f32;
            a_r2[3] = 1.250000_f32;
            a_r2[4] = -3.500000_f32;
            a_r2[5] = 2.500000_f32;
            a_r2[6] = 1.500000_f32;
            a_r2[7] = -0.250000_f32;
            a_r2[8] = 3.750000_f32;
            a_r2[9] = 3.000000_f32;
            a_r2[10] = -0.750000_f32;
            a_r2[11] = -3.000000_f32;
            a_r2[12] = -2.000000_f32;
            a_r2[13] = -3.500000_f32;
            a_r2[14] = -1.250000_f32;
            a_r2[15] = 2.750000_f32;
            a_r2[16] = 3.750000_f32;
            a_r2[17] = -3.750000_f32;
            a_r2[18] = -2.000000_f32;
            a_r2[19] = 2.000000_f32;
            a_r2[20] = -1.750000_f32;
            a_r2[21] = -2.250000_f32;
            a_r2[22] = 2.500000_f32;
            a_r2[23] = -0.250000_f32;
            a_r2[24] = -0.750000_f32;
            a_r2[25] = -1.250000_f32;
            a_r2[26] = 2.250000_f32;
            a_r2[27] = 0.250000_f32;
            a_r2[28] = -3.750000_f32;
            a_r2[29] = -1.000000_f32;
            a_r2[30] = -1.750000_f32;
            a_r2[31] = -1.000000_f32;
            let mut a_x1: Vec<f32> = vec![0.0f32; 2048];
            a_x1[0] = 1.000000_f32;
            a_x1[1] = 0.750000_f32;
            a_x1[2] = -1.750000_f32;
            a_x1[3] = -1.250000_f32;
            a_x1[4] = 0.500000_f32;
            a_x1[5] = 0.750000_f32;
            a_x1[6] = 1.750000_f32;
            a_x1[7] = -3.750000_f32;
            a_x1[8] = 1.250000_f32;
            a_x1[9] = -0.750000_f32;
            a_x1[10] = -1.000000_f32;
            a_x1[11] = -1.500000_f32;
            a_x1[12] = -0.500000_f32;
            a_x1[13] = 0.500000_f32;
            a_x1[14] = 1.500000_f32;
            a_x1[15] = -0.500000_f32;
            a_x1[16] = -0.250000_f32;
            a_x1[17] = 0.500000_f32;
            a_x1[18] = 0.250000_f32;
            a_x1[19] = -3.500000_f32;
            a_x1[20] = 1.000000_f32;
            a_x1[21] = 2.250000_f32;
            a_x1[22] = -3.000000_f32;
            a_x1[23] = -0.250000_f32;
            a_x1[24] = -0.250000_f32;
            a_x1[25] = 0.500000_f32;
            a_x1[26] = -1.000000_f32;
            a_x1[27] = -3.250000_f32;
            a_x1[28] = -1.250000_f32;
            a_x1[29] = -1.500000_f32;
            a_x1[30] = 0.750000_f32;
            a_x1[31] = -1.250000_f32;
            let mut a_x2: Vec<f32> = vec![0.0f32; 2048];
            a_x2[0] = 2.500000_f32;
            a_x2[1] = 0.250000_f32;
            a_x2[2] = -2.250000_f32;
            a_x2[3] = -0.250000_f32;
            a_x2[4] = 0.500000_f32;
            a_x2[5] = -0.750000_f32;
            a_x2[6] = 3.000000_f32;
            a_x2[7] = -1.500000_f32;
            a_x2[8] = 3.250000_f32;
            a_x2[9] = 1.500000_f32;
            a_x2[10] = -1.000000_f32;
            a_x2[11] = 1.750000_f32;
            a_x2[12] = -1.500000_f32;
            a_x2[13] = -2.250000_f32;
            a_x2[14] = -2.000000_f32;
            a_x2[15] = 1.250000_f32;
            a_x2[16] = -3.500000_f32;
            a_x2[17] = -0.500000_f32;
            a_x2[18] = 1.250000_f32;
            a_x2[19] = 3.000000_f32;
            a_x2[20] = -2.000000_f32;
            a_x2[21] = 0.750000_f32;
            a_x2[22] = -0.750000_f32;
            a_x2[23] = 3.250000_f32;
            a_x2[24] = -3.500000_f32;
            a_x2[25] = 1.750000_f32;
            a_x2[26] = -3.000000_f32;
            a_x2[27] = -2.250000_f32;
            a_x2[28] = 0.750000_f32;
            a_x2[29] = 1.000000_f32;
            a_x2[30] = -1.000000_f32;
            a_x2[31] = -3.500000_f32;
            let mut a_vm: Vec<f32> = vec![0.0f32; 2048];
            a_vm[0] = -1.250000_f32;
            a_vm[1] = -2.750000_f32;
            a_vm[2] = 0.750000_f32;
            a_vm[3] = -1.250000_f32;
            a_vm[4] = -1.000000_f32;
            a_vm[5] = -1.750000_f32;
            a_vm[6] = -3.750000_f32;
            a_vm[7] = 0.750000_f32;
            a_vm[8] = -2.250000_f32;
            a_vm[9] = -1.250000_f32;
            a_vm[10] = 3.000000_f32;
            a_vm[11] = -1.500000_f32;
            a_vm[12] = 3.500000_f32;
            a_vm[13] = 3.750000_f32;
            a_vm[14] = -3.000000_f32;
            a_vm[15] = 0.250000_f32;
            a_vm[16] = 0.500000_f32;
            a_vm[17] = 3.750000_f32;
            a_vm[18] = -3.000000_f32;
            a_vm[19] = 1.000000_f32;
            a_vm[20] = -2.250000_f32;
            a_vm[21] = -2.750000_f32;
            a_vm[22] = -0.250000_f32;
            a_vm[23] = 2.000000_f32;
            a_vm[24] = 1.500000_f32;
            a_vm[25] = 1.000000_f32;
            a_vm[26] = 1.000000_f32;
            a_vm[27] = 2.750000_f32;
            a_vm[28] = -2.500000_f32;
            a_vm[29] = -1.500000_f32;
            a_vm[30] = 0.500000_f32;
            a_vm[31] = 3.500000_f32;
            let mut a_eps: f32 = -1.500000_f32;
            let mut a_sclfac: f32 = -2.250000_f32;
            let mut a_g: f32 = 0.750000_f32;
            let mut a_ej: f32 = -3.750000_f32;
            let mut a_hmin: f32 = 3.500000_f32;
            let mut a_vmin: f32 = 1.750000_f32;
            let mut a_psmid: f32 = 3.750000_f32;
            let mut a_nstrms: i32 = 1i32;
            let mut a_log2: i32 = 1i32;
            let mut a_lnct: i32 = 1i32;
            let mut a_ifail: i32 = 1i32;
            alg04(&mut ctx, &mut a_h, &mut a_s, &mut a_vw, &a_r1, &a_r2, &a_x1, &a_x2, &a_vm, a_eps, a_sclfac, a_g, a_ej, a_hmin, a_vmin, a_psmid, &mut a_nstrms, a_log2, &mut a_lnct, &mut a_ifail);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 2));
            for (idx0, &val) in a_h.iter().enumerate() {
                if val == 0.0_f32 { continue; }
                out.push_str(&format!("       H({:4})={:08X}\n", idx0 + 1, val.to_bits()));
            }
            for (idx0, &val) in a_s.iter().enumerate() {
                if val == 0.0_f32 { continue; }
                out.push_str(&format!("       S({:4})={:08X}\n", idx0 + 1, val.to_bits()));
            }
            for (idx0, &val) in a_vw.iter().enumerate() {
                if val == 0.0_f32 { continue; }
                out.push_str(&format!("      VW({:4})={:08X}\n", idx0 + 1, val.to_bits()));
            }
            out.push_str(&format!("  NSTRMS({:4})={:08X}\n", 1, a_nstrms as u32));
            out.push_str(&format!("    LNCT({:4})={:08X}\n", 1, a_lnct as u32));
            out.push_str(&format!("   IFAIL({:4})={:08X}\n", 1, a_ifail as u32));
        }
        // ---- CASE 3 ----
        {
            let mut ctx = crate::commons::Context::new();
            let mut a_h: Vec<f32> = vec![0.0f32; 2048];
            a_h[0] = -3.750000_f32;
            a_h[1] = 2.000000_f32;
            a_h[2] = -2.250000_f32;
            a_h[3] = -2.750000_f32;
            a_h[4] = 1.250000_f32;
            a_h[5] = 3.000000_f32;
            a_h[6] = -3.750000_f32;
            a_h[7] = 3.500000_f32;
            a_h[8] = 3.000000_f32;
            a_h[9] = -1.000000_f32;
            a_h[10] = 0.750000_f32;
            a_h[11] = 1.250000_f32;
            a_h[12] = 0.250000_f32;
            a_h[13] = -2.750000_f32;
            a_h[14] = 1.000000_f32;
            a_h[15] = 3.500000_f32;
            a_h[16] = -0.500000_f32;
            a_h[17] = 3.250000_f32;
            a_h[18] = -0.750000_f32;
            a_h[19] = 3.000000_f32;
            a_h[20] = -3.000000_f32;
            a_h[21] = -1.500000_f32;
            a_h[22] = -0.250000_f32;
            a_h[23] = 3.500000_f32;
            a_h[24] = -1.750000_f32;
            a_h[25] = 1.250000_f32;
            a_h[26] = -3.750000_f32;
            a_h[27] = -1.000000_f32;
            a_h[28] = 2.000000_f32;
            a_h[29] = 2.750000_f32;
            a_h[30] = -1.000000_f32;
            a_h[31] = 1.250000_f32;
            let mut a_s: Vec<f32> = vec![0.0f32; 2048];
            a_s[0] = 3.250000_f32;
            a_s[1] = -1.500000_f32;
            a_s[2] = 1.750000_f32;
            a_s[3] = -0.250000_f32;
            a_s[4] = 3.750000_f32;
            a_s[5] = 2.000000_f32;
            a_s[6] = -2.000000_f32;
            a_s[7] = 3.500000_f32;
            a_s[8] = -2.750000_f32;
            a_s[9] = 1.750000_f32;
            a_s[10] = 2.250000_f32;
            a_s[11] = 3.250000_f32;
            a_s[12] = 1.500000_f32;
            a_s[13] = 0.750000_f32;
            a_s[14] = 3.500000_f32;
            a_s[15] = -2.750000_f32;
            a_s[16] = 2.000000_f32;
            a_s[17] = 2.750000_f32;
            a_s[18] = 1.500000_f32;
            a_s[19] = -2.750000_f32;
            a_s[20] = 0.500000_f32;
            a_s[21] = 3.250000_f32;
            a_s[22] = 2.500000_f32;
            a_s[23] = 2.750000_f32;
            a_s[24] = 0.500000_f32;
            a_s[25] = -0.500000_f32;
            a_s[26] = 0.750000_f32;
            a_s[27] = -3.250000_f32;
            a_s[28] = 2.500000_f32;
            a_s[29] = 3.750000_f32;
            a_s[30] = 2.000000_f32;
            a_s[31] = 2.750000_f32;
            let mut a_vw: Vec<f32> = vec![0.0f32; 2048];
            a_vw[0] = 0.750000_f32;
            a_vw[1] = 3.250000_f32;
            a_vw[2] = -1.250000_f32;
            a_vw[3] = -1.000000_f32;
            a_vw[4] = 1.000000_f32;
            a_vw[5] = -3.750000_f32;
            a_vw[6] = -1.500000_f32;
            a_vw[7] = -0.750000_f32;
            a_vw[8] = -1.750000_f32;
            a_vw[9] = -3.250000_f32;
            a_vw[10] = 3.000000_f32;
            a_vw[11] = -3.250000_f32;
            a_vw[12] = 0.250000_f32;
            a_vw[13] = -3.500000_f32;
            a_vw[14] = 3.000000_f32;
            a_vw[15] = 0.250000_f32;
            a_vw[16] = -0.750000_f32;
            a_vw[17] = -0.500000_f32;
            a_vw[18] = 0.750000_f32;
            a_vw[19] = -3.250000_f32;
            a_vw[20] = 0.250000_f32;
            a_vw[21] = 0.750000_f32;
            a_vw[22] = -2.500000_f32;
            a_vw[23] = -0.500000_f32;
            a_vw[24] = -3.750000_f32;
            a_vw[25] = 1.250000_f32;
            a_vw[26] = -2.000000_f32;
            a_vw[27] = 1.000000_f32;
            a_vw[28] = -1.000000_f32;
            a_vw[29] = 3.500000_f32;
            a_vw[30] = 1.500000_f32;
            a_vw[31] = 0.500000_f32;
            let mut a_r1: Vec<f32> = vec![0.0f32; 2048];
            a_r1[0] = 0.500000_f32;
            a_r1[1] = -2.500000_f32;
            a_r1[2] = -3.000000_f32;
            a_r1[3] = -1.750000_f32;
            a_r1[4] = -0.500000_f32;
            a_r1[5] = -1.750000_f32;
            a_r1[6] = 3.000000_f32;
            a_r1[7] = 3.500000_f32;
            a_r1[8] = -3.750000_f32;
            a_r1[9] = -1.000000_f32;
            a_r1[10] = 3.500000_f32;
            a_r1[11] = -1.250000_f32;
            a_r1[12] = -2.250000_f32;
            a_r1[13] = 3.000000_f32;
            a_r1[14] = 0.500000_f32;
            a_r1[15] = -2.250000_f32;
            a_r1[16] = -2.000000_f32;
            a_r1[17] = -2.250000_f32;
            a_r1[18] = 3.500000_f32;
            a_r1[19] = 1.750000_f32;
            a_r1[20] = -2.500000_f32;
            a_r1[21] = -2.500000_f32;
            a_r1[22] = 1.000000_f32;
            a_r1[23] = -1.000000_f32;
            a_r1[24] = 2.500000_f32;
            a_r1[25] = 1.500000_f32;
            a_r1[26] = 2.500000_f32;
            a_r1[27] = -3.500000_f32;
            a_r1[28] = -3.500000_f32;
            a_r1[29] = -1.250000_f32;
            a_r1[30] = 1.000000_f32;
            a_r1[31] = -3.500000_f32;
            let mut a_r2: Vec<f32> = vec![0.0f32; 2048];
            a_r2[0] = 0.500000_f32;
            a_r2[1] = 3.000000_f32;
            a_r2[2] = -1.250000_f32;
            a_r2[3] = 2.500000_f32;
            a_r2[4] = -0.750000_f32;
            a_r2[5] = 0.250000_f32;
            a_r2[6] = -3.250000_f32;
            a_r2[7] = 2.250000_f32;
            a_r2[8] = -3.750000_f32;
            a_r2[9] = 3.500000_f32;
            a_r2[10] = -3.000000_f32;
            a_r2[11] = 3.250000_f32;
            a_r2[12] = 3.750000_f32;
            a_r2[13] = -2.000000_f32;
            a_r2[14] = 0.750000_f32;
            a_r2[15] = -1.500000_f32;
            a_r2[16] = -2.500000_f32;
            a_r2[17] = 2.750000_f32;
            a_r2[18] = 3.500000_f32;
            a_r2[19] = -3.000000_f32;
            a_r2[20] = 2.500000_f32;
            a_r2[21] = 0.250000_f32;
            a_r2[22] = 3.000000_f32;
            a_r2[23] = -0.750000_f32;
            a_r2[24] = 1.500000_f32;
            a_r2[25] = -3.750000_f32;
            a_r2[26] = -0.750000_f32;
            a_r2[27] = 1.500000_f32;
            a_r2[28] = 3.000000_f32;
            a_r2[29] = -3.750000_f32;
            a_r2[30] = -2.750000_f32;
            a_r2[31] = 0.250000_f32;
            let mut a_x1: Vec<f32> = vec![0.0f32; 2048];
            a_x1[0] = 2.000000_f32;
            a_x1[1] = 0.750000_f32;
            a_x1[2] = 0.500000_f32;
            a_x1[3] = 0.750000_f32;
            a_x1[4] = 2.500000_f32;
            a_x1[5] = 2.250000_f32;
            a_x1[6] = -1.500000_f32;
            a_x1[7] = -3.000000_f32;
            a_x1[8] = 0.750000_f32;
            a_x1[9] = 2.750000_f32;
            a_x1[10] = 3.250000_f32;
            a_x1[11] = 1.500000_f32;
            a_x1[12] = -2.750000_f32;
            a_x1[13] = -3.250000_f32;
            a_x1[14] = 0.750000_f32;
            a_x1[15] = -3.500000_f32;
            a_x1[16] = 2.750000_f32;
            a_x1[17] = -3.750000_f32;
            a_x1[18] = 2.000000_f32;
            a_x1[19] = 3.750000_f32;
            a_x1[20] = 2.750000_f32;
            a_x1[21] = -3.500000_f32;
            a_x1[22] = -3.000000_f32;
            a_x1[23] = -0.750000_f32;
            a_x1[24] = 3.500000_f32;
            a_x1[25] = 0.750000_f32;
            a_x1[26] = 2.500000_f32;
            a_x1[27] = 1.500000_f32;
            a_x1[28] = -2.000000_f32;
            a_x1[29] = 3.500000_f32;
            a_x1[30] = -0.750000_f32;
            a_x1[31] = -1.750000_f32;
            let mut a_x2: Vec<f32> = vec![0.0f32; 2048];
            a_x2[0] = 0.750000_f32;
            a_x2[1] = 3.750000_f32;
            a_x2[2] = -0.250000_f32;
            a_x2[3] = 3.250000_f32;
            a_x2[4] = 2.750000_f32;
            a_x2[5] = 2.250000_f32;
            a_x2[6] = -0.500000_f32;
            a_x2[7] = 2.000000_f32;
            a_x2[8] = 3.500000_f32;
            a_x2[9] = 3.250000_f32;
            a_x2[10] = 3.500000_f32;
            a_x2[11] = -2.500000_f32;
            a_x2[12] = -1.250000_f32;
            a_x2[13] = -3.500000_f32;
            a_x2[14] = 3.500000_f32;
            a_x2[15] = -2.250000_f32;
            a_x2[16] = -2.750000_f32;
            a_x2[17] = -3.500000_f32;
            a_x2[18] = 1.250000_f32;
            a_x2[19] = -0.750000_f32;
            a_x2[20] = 1.750000_f32;
            a_x2[21] = -3.000000_f32;
            a_x2[22] = 0.500000_f32;
            a_x2[23] = 0.250000_f32;
            a_x2[24] = -3.250000_f32;
            a_x2[25] = 0.250000_f32;
            a_x2[26] = -1.000000_f32;
            a_x2[27] = 2.000000_f32;
            a_x2[28] = -2.250000_f32;
            a_x2[29] = 3.750000_f32;
            a_x2[30] = 3.750000_f32;
            a_x2[31] = -0.500000_f32;
            let mut a_vm: Vec<f32> = vec![0.0f32; 2048];
            a_vm[0] = 2.000000_f32;
            a_vm[1] = 3.000000_f32;
            a_vm[2] = -1.250000_f32;
            a_vm[3] = -0.750000_f32;
            a_vm[4] = -1.750000_f32;
            a_vm[5] = -3.500000_f32;
            a_vm[6] = 2.750000_f32;
            a_vm[7] = 0.750000_f32;
            a_vm[8] = -2.500000_f32;
            a_vm[9] = -2.750000_f32;
            a_vm[10] = 2.750000_f32;
            a_vm[11] = 1.000000_f32;
            a_vm[12] = 2.750000_f32;
            a_vm[13] = -2.000000_f32;
            a_vm[14] = 2.500000_f32;
            a_vm[15] = 1.500000_f32;
            a_vm[16] = 0.250000_f32;
            a_vm[17] = 0.750000_f32;
            a_vm[18] = -0.750000_f32;
            a_vm[19] = -3.500000_f32;
            a_vm[20] = -2.750000_f32;
            a_vm[21] = 0.750000_f32;
            a_vm[22] = 1.750000_f32;
            a_vm[23] = 1.250000_f32;
            a_vm[24] = -2.000000_f32;
            a_vm[25] = -3.500000_f32;
            a_vm[26] = -3.000000_f32;
            a_vm[27] = 0.750000_f32;
            a_vm[28] = -1.250000_f32;
            a_vm[29] = 1.250000_f32;
            a_vm[30] = -0.500000_f32;
            a_vm[31] = -3.250000_f32;
            let mut a_eps: f32 = 2.250000_f32;
            let mut a_sclfac: f32 = 1.250000_f32;
            let mut a_g: f32 = 3.250000_f32;
            let mut a_ej: f32 = 3.500000_f32;
            let mut a_hmin: f32 = -1.250000_f32;
            let mut a_vmin: f32 = -2.500000_f32;
            let mut a_psmid: f32 = 1.750000_f32;
            let mut a_nstrms: i32 = 4i32;
            let mut a_log2: i32 = 3i32;
            let mut a_lnct: i32 = 1i32;
            let mut a_ifail: i32 = 3i32;
            alg04(&mut ctx, &mut a_h, &mut a_s, &mut a_vw, &a_r1, &a_r2, &a_x1, &a_x2, &a_vm, a_eps, a_sclfac, a_g, a_ej, a_hmin, a_vmin, a_psmid, &mut a_nstrms, a_log2, &mut a_lnct, &mut a_ifail);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 3));
            for (idx0, &val) in a_h.iter().enumerate() {
                if val == 0.0_f32 { continue; }
                out.push_str(&format!("       H({:4})={:08X}\n", idx0 + 1, val.to_bits()));
            }
            for (idx0, &val) in a_s.iter().enumerate() {
                if val == 0.0_f32 { continue; }
                out.push_str(&format!("       S({:4})={:08X}\n", idx0 + 1, val.to_bits()));
            }
            for (idx0, &val) in a_vw.iter().enumerate() {
                if val == 0.0_f32 { continue; }
                out.push_str(&format!("      VW({:4})={:08X}\n", idx0 + 1, val.to_bits()));
            }
            out.push_str(&format!("  NSTRMS({:4})={:08X}\n", 1, a_nstrms as u32));
            out.push_str(&format!("    LNCT({:4})={:08X}\n", 1, a_lnct as u32));
            out.push_str(&format!("   IFAIL({:4})={:08X}\n", 1, a_ifail as u32));
        }
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/alg04.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
