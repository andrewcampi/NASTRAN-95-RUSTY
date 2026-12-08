//! Port of `vendor/nastran95/mis/sort.f` (`SUBROUTINE SORT`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

#[allow(unused_mut, unused_variables, unused_assignments, unused_parens, clippy::all)]
fn sort_impl(__entry: i32, ctx: &mut crate::commons::Context, idum: i32, jdum: i32, nr: i32, keywd: i32, z: &mut [i32], nwds: i32) {
    let mut __eq_0 = etch_f77_rt::WordBuf::new(16);
    let mut __eq_1 = etch_f77_rt::WordBuf::new(16);
    let mut i: i32 = 0i32;
    let mut ii: i32 = 0i32;
    let mut isort: i32 = 0i32;
    let mut j: i32 = 0i32;
    let mut jj: i32 = 0i32;
    let mut k: i32 = 0i32;
    let mut key: i32 = 0i32;
    let mut kk: i32 = 0i32;
    let mut l: i32 = 0i32;
    let mut limit: i32 = 0i32;
    let mut m: i32 = 0i32;
    let mut n: i32 = 0i32;
    let mut nc: i32 = 0i32;
    let mut rvsbcd: bool = false;
    let mut subr: [i32; 6] = [etch_f77_rt::a4(b"    "), etch_f77_rt::a4(b"F   "), etch_f77_rt::a4(b"A   "), etch_f77_rt::a4(b"A8  "), etch_f77_rt::a4(b"A7  "), etch_f77_rt::a4(b"2K  ")];
    let mut temp: i32 = 0i32;
    let mut two31: i32 = 0i32;
    let mut zero: f32 = 0.0f32;
    let mut __do_end_78: i32 = 0;
    let mut __do_step_78: i32 = 1;
    let mut __label: i32 = __entry;
    'dispatch: loop {
        match __label {
            0 => {
                // CHECK ERROR, CHECK DATA TYPE, AND PREPARE FOR SORT
                isort = 1;
                __label = 10;
                continue 'dispatch;
            }
            3000000 => {
                // =======================================
                isort = 2;
                __label = 10;
                continue 'dispatch;
            }
            3000001 => {
                // =======================================
                isort = 3;
                __label = 10;
                continue 'dispatch;
            }
            3000002 => {
                // ========================================
                isort = 4;
                __label = 10;
                continue 'dispatch;
            }
            3000003 => {
                // ========================================
                isort = 5;
                __label = 10;
                continue 'dispatch;
            }
            3000004 => {
                // ========================================
                isort = 6;
                __label = 10;
            }
            10 => {
                if nwds == 0 {
                    __label = 330;
                    continue 'dispatch;
                }
                if idum != 0 || jdum != 0 {
                    __label = 300;
                    continue 'dispatch;
                }
                rvsbcd = etch_f77_rt::f_mod_i32(ctx.machin.get_i32(4), 10) == 1;
                key = i32::abs(keywd);
                if key > nr {
                    __label = 280;
                    continue 'dispatch;
                }
                nc = nwds/nr;
                if nc*nr != nwds {
                    __label = 280;
                    continue 'dispatch;
                }
                m = nc;
                if isort != 1 || keywd >= 0 {
                    __label = 30;
                    continue 'dispatch;
                }
                // - INTEGER SORT ONLY -
                // IF ORIGINAL ORDER IS TO BE MAINTAINED WHERE DUPLICATE KEYWORDS MAY
                // OCCUR, ADD INDICES TO THE KEYWORDS (GOOD FOR BOTH POSITIVE AND
                // NEGATIVE RANGES, AND BE SURE THAT KEYWORDS ARE NOT OVERFLOWED),
                // SORT THE DATA, AND REMOVE THE INDICES LATER
                // IF KEYWORD OVERFLOWS, SWITCH TO SHUTTLE EXCHANGE METHOD
                if nc >= ctx.two.get_i32(1 + (((16) - 1))) && ctx.system.get_i32(40) <= 32 {
                    __label = 200;
                    continue 'dispatch;
                }
                j = 30;
                if ctx.system.get_i32(40) >= 60 {
                    j = 62;
                }
                two31 = etch_f77_rt::pow_i32(2, j);
                limit = (two31-nc)/nc;
                i = 1;
                let __do_end_116 = nc;
                let __do_step_116 = 1;
                while (__do_step_116 > 0 && i <= __do_end_116) || (__do_step_116 < 0 && i >= __do_end_116) {
                    j = z[etch_f77_rt::f_idx2(key, i, nr)];
                    if i32::abs(j) > limit {
                        __label = 200;
                        continue 'dispatch;
                    }
                    j = j*nc + i;
                    k = -1;
                    if j < 0 {
                        k = -nc;
                    }
                    z[etch_f77_rt::f_idx2(key, i, nr)] = j + k;
                    i = i + __do_step_116;
                }
                __label = 30;
            }
            30 => {
                // SORT BY
                // MODIFIED SHELL METHOD, A SUPER FAST SORTER
                m = m/2;
                if m == 0 {
                    __label = 180;
                    continue 'dispatch;
                }
                j = 1;
                k = nc - m;
                __label = 40;
            }
            40 => {
                i = j;
                __label = 50;
            }
            50 => {
                n = i + m;
                __eq_0.set_i32(1, z[etch_f77_rt::f_idx2(key, i, nr)]);
                __eq_1.set_i32(1, z[etch_f77_rt::f_idx2(key, n, nr)]);
                match isort {
                    1 => { __label = 60; continue 'dispatch; }
                    2 => { __label = 80; continue 'dispatch; }
                    3 => { __label = 90; continue 'dispatch; }
                    4 => { __label = 90; continue 'dispatch; }
                    5 => { __label = 90; continue 'dispatch; }
                    6 => { __label = 60; continue 'dispatch; }
                    _ => {}
                }
                __label = 60;
            }
            60 => {
                // INT FP A4 A8 A7 2K
                match etch_f77_rt::arith_cmp(__eq_0.get_i32(1)-__eq_1.get_i32(1)) {
                    -1 => { __label = 170; }
                    0 => { __label = 70; }
                    _ => { __label = 150; }
                }
                continue 'dispatch;
            }
            70 => {
                if isort == 1 {
                    __label = 170;
                    continue 'dispatch;
                }
                if etch_f77_rt::arith_cmp(z[etch_f77_rt::f_idx2(key+1, i, nr)]-z[etch_f77_rt::f_idx2(key+1, n, nr)]) <= 0 {
                    __label = 170;
                } else {
                    __label = 150;
                }
                continue 'dispatch;
            }
            80 => {
                if etch_f77_rt::arith_cmp(__eq_0.get_f32(1)-__eq_1.get_f32(1)) <= 0 {
                    __label = 170;
                } else {
                    __label = 150;
                }
                continue 'dispatch;
            }
            90 => {
                kk = 1;
                if isort == 5 {
                    __label = 110;
                    continue 'dispatch;
                }
                __label = 100;
            }
            100 => {
                // COMPARE 1ST BYTE, THEN COMPARE 2ND, 3RD, AND 4TH BYTES TOGETHER
                // IF MACHINE DOES NOT USE REVERSED BCD ORDER. THOSE MACHINES WITH
                // REVERSED BCD ORDER (VAX, ULTRIX, S/G) MUST COMPARE EACH BYTE
                // SEPERATELY BECAUSE OF THE SIGN BIT
                match etch_f77_rt::arith_cmp({ let mut __pun_0: Vec<i32> = vec![(zero).to_bits() as i32]; let __stg_w_2: i32 = 1i32; let __stg_n_2: usize = (__eq_0.len().saturating_sub((__stg_w_2).max(0) as usize) / 1).max(1); let mut __stg_2: Vec<i32> = (0..__stg_n_2).map(|__j| __eq_0.get_i32(__stg_w_2 + (__j as i32) * 1)).collect(); let __fn_ret = crate::khrfn1::khrfn1(&__pun_0, 4, &__stg_2, 1); zero = f32::from_bits(__pun_0[0] as u32); __fn_ret } - { let mut __pun_0: Vec<i32> = vec![(zero).to_bits() as i32]; let __stg_w_2: i32 = 1i32; let __stg_n_2: usize = (__eq_1.len().saturating_sub((__stg_w_2).max(0) as usize) / 1).max(1); let mut __stg_2: Vec<i32> = (0..__stg_n_2).map(|__j| __eq_1.get_i32(__stg_w_2 + (__j as i32) * 1)).collect(); let __fn_ret = crate::khrfn1::khrfn1(&__pun_0, 4, &__stg_2, 1); zero = f32::from_bits(__pun_0[0] as u32); __fn_ret }) {
                    -1 => { __label = 170; }
                    0 => { __label = 110; }
                    _ => { __label = 150; }
                }
                continue 'dispatch;
            }
            110 => {
                if ! rvsbcd {
                    match etch_f77_rt::arith_cmp({ let __stg_w_0: i32 = 1i32; let __stg_n_0: usize = (__eq_0.len().saturating_sub((__stg_w_0).max(0) as usize) / 1).max(1); let mut __stg_0: Vec<i32> = (0..__stg_n_0).map(|__j| __eq_0.get_i32(__stg_w_0 + (__j as i32) * 1)).collect(); let mut __pun_2: Vec<i32> = vec![(zero).to_bits() as i32]; let __fn_ret = crate::khrfn1::khrfn1(&__stg_0, 1, &__pun_2, 4); zero = f32::from_bits(__pun_2[0] as u32); __fn_ret }-{ let __stg_w_0: i32 = 1i32; let __stg_n_0: usize = (__eq_1.len().saturating_sub((__stg_w_0).max(0) as usize) / 1).max(1); let mut __stg_0: Vec<i32> = (0..__stg_n_0).map(|__j| __eq_1.get_i32(__stg_w_0 + (__j as i32) * 1)).collect(); let mut __pun_2: Vec<i32> = vec![(zero).to_bits() as i32]; let __fn_ret = crate::khrfn1::khrfn1(&__stg_0, 1, &__pun_2, 4); zero = f32::from_bits(__pun_2[0] as u32); __fn_ret }) {
                        -1 => { __label = 170; }
                        0 => { __label = 140; }
                        _ => { __label = 150; }
                    }
                    continue 'dispatch;
                }
                match etch_f77_rt::arith_cmp({ let mut __pun_0: Vec<i32> = vec![(zero).to_bits() as i32]; let __stg_w_2: i32 = 1i32; let __stg_n_2: usize = (__eq_0.len().saturating_sub((__stg_w_2).max(0) as usize) / 1).max(1); let mut __stg_2: Vec<i32> = (0..__stg_n_2).map(|__j| __eq_0.get_i32(__stg_w_2 + (__j as i32) * 1)).collect(); let __fn_ret = crate::khrfn1::khrfn1(&__pun_0, 4, &__stg_2, 2); zero = f32::from_bits(__pun_0[0] as u32); __fn_ret } - { let mut __pun_0: Vec<i32> = vec![(zero).to_bits() as i32]; let __stg_w_2: i32 = 1i32; let __stg_n_2: usize = (__eq_1.len().saturating_sub((__stg_w_2).max(0) as usize) / 1).max(1); let mut __stg_2: Vec<i32> = (0..__stg_n_2).map(|__j| __eq_1.get_i32(__stg_w_2 + (__j as i32) * 1)).collect(); let __fn_ret = crate::khrfn1::khrfn1(&__pun_0, 4, &__stg_2, 2); zero = f32::from_bits(__pun_0[0] as u32); __fn_ret }) {
                    -1 => { __label = 170; }
                    0 => { __label = 120; }
                    _ => { __label = 150; }
                }
                continue 'dispatch;
            }
            120 => {
                match etch_f77_rt::arith_cmp({ let mut __pun_0: Vec<i32> = vec![(zero).to_bits() as i32]; let __stg_w_2: i32 = 1i32; let __stg_n_2: usize = (__eq_0.len().saturating_sub((__stg_w_2).max(0) as usize) / 1).max(1); let mut __stg_2: Vec<i32> = (0..__stg_n_2).map(|__j| __eq_0.get_i32(__stg_w_2 + (__j as i32) * 1)).collect(); let __fn_ret = crate::khrfn1::khrfn1(&__pun_0, 4, &__stg_2, 3); zero = f32::from_bits(__pun_0[0] as u32); __fn_ret } - { let mut __pun_0: Vec<i32> = vec![(zero).to_bits() as i32]; let __stg_w_2: i32 = 1i32; let __stg_n_2: usize = (__eq_1.len().saturating_sub((__stg_w_2).max(0) as usize) / 1).max(1); let mut __stg_2: Vec<i32> = (0..__stg_n_2).map(|__j| __eq_1.get_i32(__stg_w_2 + (__j as i32) * 1)).collect(); let __fn_ret = crate::khrfn1::khrfn1(&__pun_0, 4, &__stg_2, 3); zero = f32::from_bits(__pun_0[0] as u32); __fn_ret }) {
                    -1 => { __label = 170; }
                    0 => { __label = 130; }
                    _ => { __label = 150; }
                }
                continue 'dispatch;
            }
            130 => {
                match etch_f77_rt::arith_cmp({ let mut __pun_0: Vec<i32> = vec![(zero).to_bits() as i32]; let __stg_w_2: i32 = 1i32; let __stg_n_2: usize = (__eq_0.len().saturating_sub((__stg_w_2).max(0) as usize) / 1).max(1); let mut __stg_2: Vec<i32> = (0..__stg_n_2).map(|__j| __eq_0.get_i32(__stg_w_2 + (__j as i32) * 1)).collect(); let __fn_ret = crate::khrfn1::khrfn1(&__pun_0, 4, &__stg_2, 4); zero = f32::from_bits(__pun_0[0] as u32); __fn_ret } - { let mut __pun_0: Vec<i32> = vec![(zero).to_bits() as i32]; let __stg_w_2: i32 = 1i32; let __stg_n_2: usize = (__eq_1.len().saturating_sub((__stg_w_2).max(0) as usize) / 1).max(1); let mut __stg_2: Vec<i32> = (0..__stg_n_2).map(|__j| __eq_1.get_i32(__stg_w_2 + (__j as i32) * 1)).collect(); let __fn_ret = crate::khrfn1::khrfn1(&__pun_0, 4, &__stg_2, 4); zero = f32::from_bits(__pun_0[0] as u32); __fn_ret }) {
                    -1 => { __label = 170; }
                    0 => { __label = 140; }
                    _ => { __label = 150; }
                }
                continue 'dispatch;
            }
            140 => {
                if isort <= 3 || kk == 2 {
                    __label = 170;
                    continue 'dispatch;
                }
                __eq_0.set_i32(1, z[etch_f77_rt::f_idx2(key+1, i, nr)]);
                __eq_1.set_i32(1, z[etch_f77_rt::f_idx2(key+1, n, nr)]);
                kk = 2;
                __label = 100;
                continue 'dispatch;
            }
            150 => {
                l = 1;
                let __do_end_161 = nr;
                let __do_step_161 = 1;
                while (__do_step_161 > 0 && l <= __do_end_161) || (__do_step_161 < 0 && l >= __do_end_161) {
                    temp = z[etch_f77_rt::f_idx2(l, i, nr)];
                    z[etch_f77_rt::f_idx2(l, i, nr)] = z[etch_f77_rt::f_idx2(l, n, nr)];
                    z[etch_f77_rt::f_idx2(l, n, nr)] = temp;
                    l = l + __do_step_161;
                }
                i = i - m;
                if i >= 1 {
                    __label = 50;
                    continue 'dispatch;
                }
                __label = 170;
            }
            170 => {
                j = j + 1;
                if etch_f77_rt::arith_cmp(j-k) <= 0 {
                    __label = 40;
                } else {
                    __label = 30;
                }
                continue 'dispatch;
            }
            180 => {
                if isort != 1 || keywd >= 0 {
                    __label = 330;
                    continue 'dispatch;
                }
                i = 1;
                let __do_end_170 = nc;
                let __do_step_170 = 1;
                while (__do_step_170 > 0 && i <= __do_end_170) || (__do_step_170 < 0 && i >= __do_end_170) {
                    z[etch_f77_rt::f_idx2(key, i, nr)] = z[etch_f77_rt::f_idx2(key, i, nr)]/nc;
                    i = i + __do_step_170;
                }
                __label = 330;
                continue 'dispatch;
            }
            200 => {
                // SORT BY
                // SHUTTLE EXCHANGE THETHOD, A SLOW SORTER
                // (THIS WAS NASTRAN ORIGINAL SORTER, MODIFIED FOR 2-D ARRAY OPERATIO
                // WITH 20-COLUMN LIMITATION REMOVED)
                if i <= 1 {
                    __label = 220;
                    continue 'dispatch;
                }
                j = i - 1;
                i = 1;
                let __do_end_181 = j;
                let __do_step_181 = 1;
                while (__do_step_181 > 0 && i <= __do_end_181) || (__do_step_181 < 0 && i >= __do_end_181) {
                    z[etch_f77_rt::f_idx2(key, i, nr)] = z[etch_f77_rt::f_idx2(key, i, nr)]/nc;
                    i = i + __do_step_181;
                }
                __label = 220;
            }
            220 => {
                ii = 2;
                __do_end_78 = nc;
                __do_step_78 = 1;
                if (__do_step_78 > 0 && ii <= __do_end_78) || (__do_step_78 < 0 && ii >= __do_end_78) {
                    __label = 1000078;
                } else {
                    __label = 2000078;
                }
            }
            1000078 => {
                __eq_0.set_i32(1, z[etch_f77_rt::f_idx2(key, ii, nr)]);
                jj = ii - 1;
                if __eq_0.get_i32(1) >= z[etch_f77_rt::f_idx2(key, jj, nr)] {
                    __label = 270;
                    continue 'dispatch;
                }
                __label = 230;
            }
            230 => {
                jj = jj - 1;
                if jj > 0 {
                    if etch_f77_rt::arith_cmp(__eq_0.get_i32(1)-z[etch_f77_rt::f_idx2(key, jj, nr)]) < 0 {
                        __label = 230;
                    } else {
                        __label = 240;
                    }
                    continue 'dispatch;
                }
                __label = 240;
            }
            240 => {
                jj = jj + 2;
                i = 1;
                let __do_end_191 = nr;
                let __do_step_191 = 1;
                while (__do_step_191 > 0 && i <= __do_end_191) || (__do_step_191 < 0 && i >= __do_end_191) {
                    temp = z[etch_f77_rt::f_idx2(i, ii, nr)];
                    m = ii;
                    j = jj;
                    let __do_end_194 = ii;
                    let __do_step_194 = 1;
                    while (__do_step_194 > 0 && j <= __do_end_194) || (__do_step_194 < 0 && j >= __do_end_194) {
                        z[etch_f77_rt::f_idx2(i, m, nr)] = z[etch_f77_rt::f_idx2(i, m-1, nr)];
                        m = m - 1;
                        j = j + __do_step_194;
                    }
                    z[etch_f77_rt::f_idx2(i, jj-1, nr)] = temp;
                    i = i + __do_step_191;
                }
                __label = 270;
            }
            270 => {
                ii = ii + __do_step_78;
                if (__do_step_78 > 0 && ii <= __do_end_78) || (__do_step_78 < 0 && ii >= __do_end_78) {
                    __label = 1000078;
                    continue 'dispatch;
                }
                __label = 2000078;
            }
            2000078 => {
                __label = 330;
                continue 'dispatch;
            }
            280 => {
                // ERROR. FORCING A WALK BACK
                {
                    let mut __io_args: Vec<etch_f77_rt::FmtArg> = Vec::new();
                    etch_f77_rt::push_fmt_arg(&mut __io_args, &(subr[etch_f77_rt::f_idx(isort)]));
                    etch_f77_rt::push_fmt_arg(&mut __io_args, &(nr));
                    etch_f77_rt::push_fmt_arg(&mut __io_args, &(key));
                    etch_f77_rt::push_fmt_arg(&mut __io_args, &(nwds));
                    etch_f77_rt::push_fmt_arg(&mut __io_args, &(nc));
                    let __unit: i32 = ctx.system.get_i32(2);
                    ctx.io.write_formatted(__unit, "'0*** ERROR IN SORT',A2,4I8", &__io_args);
                }
                __label = 320;
                continue 'dispatch;
            }
            300 => {
                {
                    let mut __io_args: Vec<etch_f77_rt::FmtArg> = Vec::new();
                    let __unit: i32 = ctx.system.get_i32(2);
                    ctx.io.write_formatted(__unit, "'0*** CALLING ROUTINE SHOULD CALL SORTI'", &__io_args);
                }
                __label = 320;
            }
            320 => {
                // WKBR  320 CALL ERRTRC ('SORT    ',320)
                __label = 330;
            }
            330 => {
                return;
            }
            _ => break,
        }
    }
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_parens, clippy::all)]
/// Port of Fortran `SUBROUTINE SORT`.
pub fn sort(ctx: &mut crate::commons::Context, idum: i32, jdum: i32, nr: i32, keywd: i32, z: &mut [i32], nwds: i32) {
    sort_impl(0, ctx, idum, jdum, nr, keywd, z, nwds)
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_parens, clippy::all)]
/// Port of Fortran `ENTRY SORTF` (inside `SORT`).
pub fn sortf(ctx: &mut crate::commons::Context, idum: i32, jdum: i32, nr: i32, keywd: i32, z: &mut [i32], nwds: i32) {
    sort_impl(3000000, ctx, idum, jdum, nr, keywd, z, nwds)
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_parens, clippy::all)]
/// Port of Fortran `ENTRY SORTA` (inside `SORT`).
pub fn sorta(ctx: &mut crate::commons::Context, idum: i32, jdum: i32, nr: i32, keywd: i32, z: &mut [i32], nwds: i32) {
    sort_impl(3000001, ctx, idum, jdum, nr, keywd, z, nwds)
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_parens, clippy::all)]
/// Port of Fortran `ENTRY SORTA8` (inside `SORT`).
pub fn sorta8(ctx: &mut crate::commons::Context, idum: i32, jdum: i32, nr: i32, keywd: i32, z: &mut [i32], nwds: i32) {
    sort_impl(3000002, ctx, idum, jdum, nr, keywd, z, nwds)
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_parens, clippy::all)]
/// Port of Fortran `ENTRY SORTA7` (inside `SORT`).
pub fn sorta7(ctx: &mut crate::commons::Context, idum: i32, jdum: i32, nr: i32, keywd: i32, z: &mut [i32], nwds: i32) {
    sort_impl(3000003, ctx, idum, jdum, nr, keywd, z, nwds)
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_parens, clippy::all)]
/// Port of Fortran `ENTRY SORT2K` (inside `SORT`).
pub fn sort2k(ctx: &mut crate::commons::Context, idum: i32, jdum: i32, nr: i32, keywd: i32, z: &mut [i32], nwds: i32) {
    sort_impl(3000004, ctx, idum, jdum, nr, keywd, z, nwds)
}

#[cfg(test)]
#[allow(unused_mut)]
mod rusty_parity_tests {
    use super::*;

    #[test]
    fn sort_matches_gfortran_oracle_bit_exact() {
        let mut out = String::new();
        // ---- CASE 1 ----
        {
            let mut ctx = crate::commons::Context::new();
            ctx.machin = etch_f77_rt::WordBuf::new_filled(2048, 1);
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
            ctx.system = etch_f77_rt::WordBuf::new_filled(2048, 1);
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
            ctx.two = etch_f77_rt::WordBuf::new_filled(2048, 1);
            ctx.two.set_i32(1, 2);
            ctx.two.set_i32(2, 3);
            ctx.two.set_i32(3, 4);
            ctx.two.set_i32(4, 1);
            ctx.two.set_i32(5, 2);
            ctx.two.set_i32(6, 3);
            ctx.two.set_i32(7, 4);
            ctx.two.set_i32(8, 1);
            ctx.two.set_i32(9, 2);
            ctx.two.set_i32(10, 3);
            ctx.two.set_i32(11, 4);
            ctx.two.set_i32(12, 1);
            ctx.two.set_i32(13, 2);
            ctx.two.set_i32(14, 3);
            ctx.two.set_i32(15, 4);
            ctx.two.set_i32(16, 1);
            let mut a_idum: i32 = 3i32;
            let mut a_jdum: i32 = 2i32;
            let mut a_nr: i32 = 1i32;
            let mut a_keywd: i32 = 2i32;
            let mut a_z: Vec<i32> = vec![1i32; 2048];
            a_z[0] = 1i32;
            a_z[1] = 2i32;
            a_z[2] = 3i32;
            a_z[3] = 4i32;
            a_z[4] = 1i32;
            a_z[5] = 2i32;
            a_z[6] = 3i32;
            a_z[7] = 4i32;
            a_z[8] = 1i32;
            a_z[9] = 2i32;
            a_z[10] = 3i32;
            a_z[11] = 4i32;
            a_z[12] = 1i32;
            a_z[13] = 2i32;
            a_z[14] = 3i32;
            a_z[15] = 4i32;
            a_z[16] = 1i32;
            a_z[17] = 2i32;
            a_z[18] = 3i32;
            a_z[19] = 4i32;
            a_z[20] = 1i32;
            a_z[21] = 2i32;
            a_z[22] = 3i32;
            a_z[23] = 4i32;
            a_z[24] = 1i32;
            a_z[25] = 2i32;
            a_z[26] = 3i32;
            a_z[27] = 4i32;
            a_z[28] = 1i32;
            a_z[29] = 2i32;
            a_z[30] = 3i32;
            a_z[31] = 4i32;
            let mut a_nwds: i32 = 2i32;
            sort(&mut ctx, a_idum, a_jdum, a_nr, a_keywd, &mut a_z, a_nwds);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 1));
            for (idx0, &val) in a_z.iter().enumerate() {
                if val == 0i32 { continue; }
                out.push_str(&format!("       Z({:4})={:08X}\n", idx0 + 1, val as u32));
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
            for w in 1..=2048i32 {
                let v = ctx.two.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("     TWO({:4})={:08X}\n", w, v as u32));
                }
            }
        }
        // ---- CASE 2 ----
        {
            let mut ctx = crate::commons::Context::new();
            ctx.machin = etch_f77_rt::WordBuf::new_filled(2048, 1);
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
            ctx.system = etch_f77_rt::WordBuf::new_filled(2048, 1);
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
            ctx.two = etch_f77_rt::WordBuf::new_filled(2048, 1);
            ctx.two.set_i32(1, 1);
            ctx.two.set_i32(2, 2);
            ctx.two.set_i32(3, 3);
            ctx.two.set_i32(4, 4);
            ctx.two.set_i32(5, 1);
            ctx.two.set_i32(6, 2);
            ctx.two.set_i32(7, 3);
            ctx.two.set_i32(8, 4);
            ctx.two.set_i32(9, 1);
            ctx.two.set_i32(10, 2);
            ctx.two.set_i32(11, 3);
            ctx.two.set_i32(12, 4);
            ctx.two.set_i32(13, 1);
            ctx.two.set_i32(14, 2);
            ctx.two.set_i32(15, 3);
            ctx.two.set_i32(16, 4);
            let mut a_idum: i32 = 1i32;
            let mut a_jdum: i32 = 1i32;
            let mut a_nr: i32 = 1i32;
            let mut a_keywd: i32 = 1i32;
            let mut a_z: Vec<i32> = vec![1i32; 2048];
            a_z[0] = 4i32;
            a_z[1] = 1i32;
            a_z[2] = 2i32;
            a_z[3] = 3i32;
            a_z[4] = 4i32;
            a_z[5] = 1i32;
            a_z[6] = 2i32;
            a_z[7] = 3i32;
            a_z[8] = 4i32;
            a_z[9] = 1i32;
            a_z[10] = 2i32;
            a_z[11] = 3i32;
            a_z[12] = 4i32;
            a_z[13] = 1i32;
            a_z[14] = 2i32;
            a_z[15] = 3i32;
            a_z[16] = 4i32;
            a_z[17] = 1i32;
            a_z[18] = 2i32;
            a_z[19] = 3i32;
            a_z[20] = 4i32;
            a_z[21] = 1i32;
            a_z[22] = 2i32;
            a_z[23] = 3i32;
            a_z[24] = 4i32;
            a_z[25] = 1i32;
            a_z[26] = 2i32;
            a_z[27] = 3i32;
            a_z[28] = 4i32;
            a_z[29] = 1i32;
            a_z[30] = 2i32;
            a_z[31] = 3i32;
            let mut a_nwds: i32 = 1i32;
            sort(&mut ctx, a_idum, a_jdum, a_nr, a_keywd, &mut a_z, a_nwds);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 2));
            for (idx0, &val) in a_z.iter().enumerate() {
                if val == 0i32 { continue; }
                out.push_str(&format!("       Z({:4})={:08X}\n", idx0 + 1, val as u32));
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
            for w in 1..=2048i32 {
                let v = ctx.two.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("     TWO({:4})={:08X}\n", w, v as u32));
                }
            }
        }
        // ---- CASE 3 ----
        {
            let mut ctx = crate::commons::Context::new();
            ctx.machin = etch_f77_rt::WordBuf::new_filled(2048, 1);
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
            ctx.system = etch_f77_rt::WordBuf::new_filled(2048, 1);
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
            ctx.two = etch_f77_rt::WordBuf::new_filled(2048, 1);
            ctx.two.set_i32(1, 4);
            ctx.two.set_i32(2, 1);
            ctx.two.set_i32(3, 2);
            ctx.two.set_i32(4, 3);
            ctx.two.set_i32(5, 4);
            ctx.two.set_i32(6, 1);
            ctx.two.set_i32(7, 2);
            ctx.two.set_i32(8, 3);
            ctx.two.set_i32(9, 4);
            ctx.two.set_i32(10, 1);
            ctx.two.set_i32(11, 2);
            ctx.two.set_i32(12, 3);
            ctx.two.set_i32(13, 4);
            ctx.two.set_i32(14, 1);
            ctx.two.set_i32(15, 2);
            ctx.two.set_i32(16, 3);
            let mut a_idum: i32 = 4i32;
            let mut a_jdum: i32 = 4i32;
            let mut a_nr: i32 = 4i32;
            let mut a_keywd: i32 = 1i32;
            let mut a_z: Vec<i32> = vec![1i32; 2048];
            a_z[0] = 3i32;
            a_z[1] = 4i32;
            a_z[2] = 1i32;
            a_z[3] = 2i32;
            a_z[4] = 3i32;
            a_z[5] = 4i32;
            a_z[6] = 1i32;
            a_z[7] = 2i32;
            a_z[8] = 3i32;
            a_z[9] = 4i32;
            a_z[10] = 1i32;
            a_z[11] = 2i32;
            a_z[12] = 3i32;
            a_z[13] = 4i32;
            a_z[14] = 1i32;
            a_z[15] = 2i32;
            a_z[16] = 3i32;
            a_z[17] = 4i32;
            a_z[18] = 1i32;
            a_z[19] = 2i32;
            a_z[20] = 3i32;
            a_z[21] = 4i32;
            a_z[22] = 1i32;
            a_z[23] = 2i32;
            a_z[24] = 3i32;
            a_z[25] = 4i32;
            a_z[26] = 1i32;
            a_z[27] = 2i32;
            a_z[28] = 3i32;
            a_z[29] = 4i32;
            a_z[30] = 1i32;
            a_z[31] = 2i32;
            let mut a_nwds: i32 = 1i32;
            sort(&mut ctx, a_idum, a_jdum, a_nr, a_keywd, &mut a_z, a_nwds);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 3));
            for (idx0, &val) in a_z.iter().enumerate() {
                if val == 0i32 { continue; }
                out.push_str(&format!("       Z({:4})={:08X}\n", idx0 + 1, val as u32));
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
            for w in 1..=2048i32 {
                let v = ctx.two.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("     TWO({:4})={:08X}\n", w, v as u32));
                }
            }
        }
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/sort.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
