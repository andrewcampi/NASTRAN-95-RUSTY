//! Port of `vendor/nastran95/mis/alg05.f` (`SUBROUTINE ALG05`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

#[allow(unused_mut, unused_variables, unused_assignments, unused_parens, clippy::all)]
/// Port of Fortran `SUBROUTINE ALG05`.
pub fn alg05(ctx: &mut crate::commons::Context) {
    let mut ii: i32 = 0i32;
    let mut iii: i32 = 0i32;
    let mut ik: i32 = 0i32;
    let mut il: i32 = 0i32;
    let mut iw: i32 = 0i32;
    let mut j: i32 = 0i32;
    let mut k: i32 = 0i32;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut x1: f32 = 0.0f32;
    let mut x2: f32 = 0.0f32;
    let mut xn: f32 = 0.0f32;
    let mut xx1: [f32; 21] = [0.0f32; 21];
    let mut xx2: [f32; 21] = [0.0f32; 21];
    let mut xx3: [f32; 21] = [0.0f32; 21];
    let mut xx4: [f32; 21] = [0.0f32; 21];
    let mut xx5: [f32; 21] = [0.0f32; 21];
    let mut __label: i32 = 0;
    'dispatch: loop {
        match __label {
            0 => {
                l1 = ctx.ud300c.get_i32(279 + (((ctx.ud300c.get_i32(17)) - 1)))+1;
                match l1 {
                    1 => { __label = 100; continue 'dispatch; }
                    2 => { __label = 120; continue 'dispatch; }
                    3 => { __label = 140; continue 'dispatch; }
                    4 => { __label = 160; continue 'dispatch; }
                    _ => {}
                }
                __label = 100;
            }
            100 => {
                j = 1;
                let __do_end_29 = ctx.ud300c.get_i32(2);
                let __do_step_29 = 1;
                while (__do_step_29 > 0 && j <= __do_end_29) || (__do_step_29 < 0 && j >= __do_end_29) {
                    xx5[etch_f77_rt::f_idx(j)] = ctx.ud300c.get_f32(897 + (((j) - 1) + ((ctx.ud300c.get_i32(17)) - 1) * (21)));
                    j = j + __do_step_29;
                }
                __label = 180;
                continue 'dispatch;
            }
            120 => {
                j = 1;
                let __do_end_32 = ctx.ud300c.get_i32(2);
                let __do_step_32 = 1;
                while (__do_step_32 > 0 && j <= __do_end_32) || (__do_step_32 < 0 && j >= __do_end_32) {
                    xx5[etch_f77_rt::f_idx(j)] = ctx.ud300c.get_f32(897 + (((j) - 1) + ((ctx.ud300c.get_i32(17)) - 1) * (21)))/ctx.ud300c.get_f32(897 + (((ctx.ud300c.get_i32(2)) - 1) + ((ctx.ud300c.get_i32(17)) - 1) * (21)));
                    j = j + __do_step_32;
                }
                __label = 180;
                continue 'dispatch;
            }
            140 => {
                j = 1;
                let __do_end_35 = ctx.ud300c.get_i32(2);
                let __do_step_35 = 1;
                while (__do_step_35 > 0 && j <= __do_end_35) || (__do_step_35 < 0 && j >= __do_end_35) {
                    xx5[etch_f77_rt::f_idx(j)] = ctx.ud300c.get_f32(1527 + (((j) - 1) + ((ctx.ud300c.get_i32(17)) - 1) * (21)));
                    j = j + __do_step_35;
                }
                __label = 180;
                continue 'dispatch;
            }
            160 => {
                j = 1;
                let __do_end_38 = ctx.ud300c.get_i32(2);
                let __do_step_38 = 1;
                while (__do_step_38 > 0 && j <= __do_end_38) || (__do_step_38 < 0 && j >= __do_end_38) {
                    xx5[etch_f77_rt::f_idx(j)] = ctx.ud300c.get_f32(1527 + (((j) - 1) + ((ctx.ud300c.get_i32(17)) - 1) * (21)))/ctx.ud300c.get_f32(1527 + (((ctx.ud300c.get_i32(2)) - 1) + ((ctx.ud300c.get_i32(17)) - 1) * (21)));
                    j = j + __do_step_38;
                }
                __label = 180;
            }
            180 => {
                l2 = ctx.ud300c.get_i32(339 + (((ctx.ud300c.get_i32(17)) - 1)));
                l3 = ctx.ud300c.get_i32(129 + (((ctx.ud300c.get_i32(17)) - 1)));
                l4 = ctx.ud300c.get_i32(159 + (((ctx.ud300c.get_i32(17)) - 1)));
                {
                    let __stg_w_0: i32 = 6187i32 + (((l2) - (1i32))) * 1i32;
                    let __stg_n_0: usize = (((6287i32 - __stg_w_0).max(1) as usize + 1 - 1) / 1).max(1);
                    let mut __stg_0: Vec<f32> = (0..__stg_n_0).map(|__j| ctx.ud300c.get_f32(__stg_w_0 + (__j as i32) * 1)).collect();
                    let __stg_w_1: i32 = 6287i32 + (((l2) - (1i32))) * 1i32;
                    let __stg_n_1: usize = (((6387i32 - __stg_w_1).max(1) as usize + 1 - 1) / 1).max(1);
                    let mut __stg_1: Vec<f32> = (0..__stg_n_1).map(|__j| ctx.ud300c.get_f32(__stg_w_1 + (__j as i32) * 1)).collect();
                    let __stg_w_4: i32 = 7995i32;
                    let __stg_n_4: usize = (((8016i32 - __stg_w_4).max(1) as usize + 1 - 1) / 1).max(1);
                    let mut __stg_4: Vec<f32> = (0..__stg_n_4).map(|__j| ctx.ud300c.get_f32(__stg_w_4 + (__j as i32) * 1)).collect();
                    crate::alg01::alg01(&__stg_0, &__stg_1, l3, &xx5, &mut __stg_4, std::slice::from_mut(&mut x1), ctx.ud300c.get_i32(2), l4, 0);
                    for (__j, __v) in __stg_4.into_iter().enumerate() { ctx.ud300c.set_f32(__stg_w_4 + (__j as i32) * 1, __v); }
                }
                {
                    let __stg_w_0: i32 = 6187i32 + (((l2) - (1i32))) * 1i32;
                    let __stg_n_0: usize = (((6287i32 - __stg_w_0).max(1) as usize + 1 - 1) / 1).max(1);
                    let mut __stg_0: Vec<f32> = (0..__stg_n_0).map(|__j| ctx.ud300c.get_f32(__stg_w_0 + (__j as i32) * 1)).collect();
                    let __stg_w_1: i32 = 6487i32 + (((l2) - (1i32))) * 1i32;
                    let __stg_n_1: usize = (((6587i32 - __stg_w_1).max(1) as usize + 1 - 1) / 1).max(1);
                    let mut __stg_1: Vec<f32> = (0..__stg_n_1).map(|__j| ctx.ud300c.get_f32(__stg_w_1 + (__j as i32) * 1)).collect();
                    let __stg_w_4: i32 = 8037i32;
                    let __stg_n_4: usize = (((8058i32 - __stg_w_4).max(1) as usize + 1 - 1) / 1).max(1);
                    let mut __stg_4: Vec<f32> = (0..__stg_n_4).map(|__j| ctx.ud300c.get_f32(__stg_w_4 + (__j as i32) * 1)).collect();
                    crate::alg01::alg01(&__stg_0, &__stg_1, l3, &xx5, &mut __stg_4, std::slice::from_mut(&mut x1), ctx.ud300c.get_i32(2), l4, 0);
                    for (__j, __v) in __stg_4.into_iter().enumerate() { ctx.ud300c.set_f32(__stg_w_4 + (__j as i32) * 1, __v); }
                }
                j = 1;
                let __do_end_45 = ctx.ud300c.get_i32(2);
                let __do_step_45 = 1;
                while (__do_step_45 > 0 && j <= __do_end_45) || (__do_step_45 < 0 && j >= __do_end_45) {
                    { let __idx = 8037 + (((j) - 1)); let __val = f32::tan(ctx.ud300c.get_f32(8037 + (((j) - 1)))/ctx.ud300c.get_f32(8426)); ctx.ud300c.set_f32(__idx, __val); }
                    j = j + __do_step_45;
                }
                iw = ctx.ud300c.get_i32(69 + (((ctx.ud300c.get_i32(17)) - 1)));
                il = ctx.ud300c.get_i32(99 + (((ctx.ud300c.get_i32(17)) - 1)));
                if iw == 7 || il <= 3 {
                    {
                        let __stg_w_0: i32 = 6187i32 + (((l2) - (1i32))) * 1i32;
                        let __stg_n_0: usize = (((6287i32 - __stg_w_0).max(1) as usize + 1 - 1) / 1).max(1);
                        let mut __stg_0: Vec<f32> = (0..__stg_n_0).map(|__j| ctx.ud300c.get_f32(__stg_w_0 + (__j as i32) * 1)).collect();
                        let __stg_w_1: i32 = 6387i32 + (((l2) - (1i32))) * 1i32;
                        let __stg_n_1: usize = (((6487i32 - __stg_w_1).max(1) as usize + 1 - 1) / 1).max(1);
                        let mut __stg_1: Vec<f32> = (0..__stg_n_1).map(|__j| ctx.ud300c.get_f32(__stg_w_1 + (__j as i32) * 1)).collect();
                        let __stg_w_4: i32 = 8016i32;
                        let __stg_n_4: usize = (((8037i32 - __stg_w_4).max(1) as usize + 1 - 1) / 1).max(1);
                        let mut __stg_4: Vec<f32> = (0..__stg_n_4).map(|__j| ctx.ud300c.get_f32(__stg_w_4 + (__j as i32) * 1)).collect();
                        crate::alg01::alg01(&__stg_0, &__stg_1, l3, &xx5, &mut __stg_4, std::slice::from_mut(&mut x1), ctx.ud300c.get_i32(2), l4, 0);
                        for (__j, __v) in __stg_4.into_iter().enumerate() { ctx.ud300c.set_f32(__stg_w_4 + (__j as i32) * 1, __v); }
                    }
                }
                if iw >= 5 {
                    {
                        let __stg_w_0: i32 = 6187i32 + (((l2) - (1i32))) * 1i32;
                        let __stg_n_0: usize = (((6287i32 - __stg_w_0).max(1) as usize + 1 - 1) / 1).max(1);
                        let mut __stg_0: Vec<f32> = (0..__stg_n_0).map(|__j| ctx.ud300c.get_f32(__stg_w_0 + (__j as i32) * 1)).collect();
                        let __stg_w_1: i32 = 6787i32 + (((l2) - (1i32))) * 1i32;
                        let __stg_n_1: usize = (((6887i32 - __stg_w_1).max(1) as usize + 1 - 1) / 1).max(1);
                        let mut __stg_1: Vec<f32> = (0..__stg_n_1).map(|__j| ctx.ud300c.get_f32(__stg_w_1 + (__j as i32) * 1)).collect();
                        crate::alg01::alg01(&__stg_0, &__stg_1, l3, &xx5, &mut xx1, std::slice::from_mut(&mut x1), ctx.ud300c.get_i32(2), l4, 0);
                    }
                }
                if il != 4 {
                    __label = 350;
                    continue 'dispatch;
                }
                ii = ctx.ud300c.get_i32(17);
                let __do_end_54 = ctx.ud300c.get_i32(1);
                let __do_step_54 = 1;
                while (__do_step_54 > 0 && ii <= __do_end_54) || (__do_step_54 < 0 && ii >= __do_end_54) {
                    if ctx.ud300c.get_i32(99 + (((ii) - 1))) == 1 {
                        __label = 210;
                        continue 'dispatch;
                    }
                    ii = ii + __do_step_54;
                }
                __label = 210;
            }
            210 => {
                l2 = ctx.ud300c.get_i32(339 + (((ii) - 1)));
                l3 = ctx.ud300c.get_i32(129 + (((ii) - 1)));
                l4 = ctx.ud300c.get_i32(159 + (((ii) - 1)));
                l1 = ctx.ud300c.get_i32(279 + (((ii) - 1)))+1;
                match l1 {
                    1 => { __label = 220; continue 'dispatch; }
                    2 => { __label = 240; continue 'dispatch; }
                    3 => { __label = 260; continue 'dispatch; }
                    4 => { __label = 280; continue 'dispatch; }
                    _ => {}
                }
                __label = 220;
            }
            220 => {
                j = 1;
                let __do_end_62 = ctx.ud300c.get_i32(2);
                let __do_step_62 = 1;
                while (__do_step_62 > 0 && j <= __do_end_62) || (__do_step_62 < 0 && j >= __do_end_62) {
                    xx5[etch_f77_rt::f_idx(j)] = ctx.ud300c.get_f32(897 + (((j) - 1) + ((ii) - 1) * (21)));
                    j = j + __do_step_62;
                }
                __label = 300;
                continue 'dispatch;
            }
            240 => {
                j = 1;
                let __do_end_65 = ctx.ud300c.get_i32(2);
                let __do_step_65 = 1;
                while (__do_step_65 > 0 && j <= __do_end_65) || (__do_step_65 < 0 && j >= __do_end_65) {
                    xx5[etch_f77_rt::f_idx(j)] = ctx.ud300c.get_f32(897 + (((j) - 1) + ((ii) - 1) * (21)))/ctx.ud300c.get_f32(897 + (((ctx.ud300c.get_i32(2)) - 1) + ((ii) - 1) * (21)));
                    j = j + __do_step_65;
                }
                __label = 300;
                continue 'dispatch;
            }
            260 => {
                j = 1;
                let __do_end_68 = ctx.ud300c.get_i32(2);
                let __do_step_68 = 1;
                while (__do_step_68 > 0 && j <= __do_end_68) || (__do_step_68 < 0 && j >= __do_end_68) {
                    xx5[etch_f77_rt::f_idx(j)] = ctx.ud300c.get_f32(1527 + (((j) - 1) + ((ii) - 1) * (21)));
                    j = j + __do_step_68;
                }
                __label = 300;
                continue 'dispatch;
            }
            280 => {
                j = 1;
                let __do_end_71 = ctx.ud300c.get_i32(2);
                let __do_step_71 = 1;
                while (__do_step_71 > 0 && j <= __do_end_71) || (__do_step_71 < 0 && j >= __do_end_71) {
                    xx5[etch_f77_rt::f_idx(j)] = ctx.ud300c.get_f32(1527 + (((j) - 1) + ((ii) - 1) * (21)))/ctx.ud300c.get_f32(1527 + (((ctx.ud300c.get_i32(2)) - 1) + ((ii) - 1) * (21)));
                    j = j + __do_step_71;
                }
                __label = 300;
            }
            300 => {
                {
                    let __stg_w_0: i32 = 6187i32 + (((l2) - (1i32))) * 1i32;
                    let __stg_n_0: usize = (((6287i32 - __stg_w_0).max(1) as usize + 1 - 1) / 1).max(1);
                    let mut __stg_0: Vec<f32> = (0..__stg_n_0).map(|__j| ctx.ud300c.get_f32(__stg_w_0 + (__j as i32) * 1)).collect();
                    let __stg_w_1: i32 = 6387i32 + (((l2) - (1i32))) * 1i32;
                    let __stg_n_1: usize = (((6487i32 - __stg_w_1).max(1) as usize + 1 - 1) / 1).max(1);
                    let mut __stg_1: Vec<f32> = (0..__stg_n_1).map(|__j| ctx.ud300c.get_f32(__stg_w_1 + (__j as i32) * 1)).collect();
                    let __stg_w_4: i32 = 8016i32;
                    let __stg_n_4: usize = (((8037i32 - __stg_w_4).max(1) as usize + 1 - 1) / 1).max(1);
                    let mut __stg_4: Vec<f32> = (0..__stg_n_4).map(|__j| ctx.ud300c.get_f32(__stg_w_4 + (__j as i32) * 1)).collect();
                    crate::alg01::alg01(&__stg_0, &__stg_1, l3, &xx5, &mut __stg_4, std::slice::from_mut(&mut x1), ctx.ud300c.get_i32(2), l4, 0);
                    for (__j, __v) in __stg_4.into_iter().enumerate() { ctx.ud300c.set_f32(__stg_w_4 + (__j as i32) * 1, __v); }
                }
                iii = ctx.ud300c.get_i32(17)+ctx.ud300c.get_i32(219 + (((ctx.ud300c.get_i32(17)) - 1)))+1;
                j = 1;
                let __do_end_75 = ctx.ud300c.get_i32(2);
                let __do_step_75 = 1;
                while (__do_step_75 > 0 && j <= __do_end_75) || (__do_step_75 < 0 && j >= __do_end_75) {
                    xx2[etch_f77_rt::f_idx(j)] = 0.0_f32;
                    ik = iii;
                    let __do_end_77 = ii;
                    let __do_step_77 = 1;
                    while (__do_step_77 > 0 && ik <= __do_end_77) || (__do_step_77 < 0 && ik >= __do_end_77) {
                        xx2[etch_f77_rt::f_idx(j)] = xx2[etch_f77_rt::f_idx(j)]+f32::sqrt((ctx.ud300c.get_f32(2157 + (((j) - 1) + ((ik) - 1) * (21)))-ctx.ud300c.get_f32(2157 + (((j) - 1) + ((ik-1) - 1) * (21)))).powi(2)+(ctx.ud300c.get_f32(897 + (((j) - 1) + ((ik) - 1) * (21)))-ctx.ud300c.get_f32(897 + (((j) - 1) + ((ik-1) - 1) * (21)))).powi(2));
                        if ik == ctx.ud300c.get_i32(17) {
                            xx3[etch_f77_rt::f_idx(j)] = xx2[etch_f77_rt::f_idx(j)];
                        }
                        ik = ik + __do_step_77;
                    }
                    xx3[etch_f77_rt::f_idx(j)] = xx3[etch_f77_rt::f_idx(j)]/xx2[etch_f77_rt::f_idx(j)];
                    j = j + __do_step_75;
                }
                l1 = ctx.ud300c.get_i32(497 + (((ctx.ud300c.get_i32(17)) - 1)));
                l2 = ctx.ud300c.get_i32(493 + (((l1) - 1)));
                l3 = ctx.ud300c.get_i32(495 + (((l1) - 1)));
                j = 1;
                let __do_end_85 = ctx.ud300c.get_i32(2);
                let __do_step_85 = 1;
                while (__do_step_85 > 0 && j <= __do_end_85) || (__do_step_85 < 0 && j >= __do_end_85) {
                    k = 1;
                    let __do_end_86 = l3;
                    let __do_step_86 = 1;
                    while (__do_step_86 > 0 && k <= __do_end_86) || (__do_step_86 < 0 && k >= __do_end_86) {
                        {
                            let __stg_w_0: i32 = 677i32 + (((1) - (1i32)) + (((k) - (1i32))) * (11i32) + (((l1) - (1i32))) * ((11i32) * (5i32))) * 1i32;
                            let __stg_n_0: usize = (((787i32 - __stg_w_0).max(1) as usize + 1 - 1) / 1).max(1);
                            let mut __stg_0: Vec<f32> = (0..__stg_n_0).map(|__j| ctx.ud300c.get_f32(__stg_w_0 + (__j as i32) * 1)).collect();
                            let __stg_w_1: i32 = 787i32 + (((1) - (1i32)) + (((k) - (1i32))) * (11i32) + (((l1) - (1i32))) * ((11i32) * (5i32))) * 1i32;
                            let __stg_n_1: usize = (((897i32 - __stg_w_1).max(1) as usize + 1 - 1) / 1).max(1);
                            let mut __stg_1: Vec<f32> = (0..__stg_n_1).map(|__j| ctx.ud300c.get_f32(__stg_w_1 + (__j as i32) * 1)).collect();
                            crate::alg01::alg01(&__stg_0, &__stg_1, l2, &xx3[etch_f77_rt::f_idx(j)..], &mut xx2[etch_f77_rt::f_idx(k)..], std::slice::from_mut(&mut x1), 1, 0, 0);
                        }
                        k = k + __do_step_86;
                    }
                    x2 = (ctx.ud300c.get_f32(897 + (((j) - 1) + ((ii) - 1) * (21)))-ctx.ud300c.get_f32(897 + (((1) - 1) + ((ii) - 1) * (21))))/(ctx.ud300c.get_f32(897 + (((ctx.ud300c.get_i32(2)) - 1) + ((ii) - 1) * (21)))-ctx.ud300c.get_f32(897 + (((1) - 1) + ((ii) - 1) * (21))));
                    {
                        let __stg_w_0: i32 = 6177i32 + (((1) - (1i32)) + (((l1) - (1i32))) * (5i32)) * 1i32;
                        let __stg_n_0: usize = (((6187i32 - __stg_w_0).max(1) as usize + 1 - 1) / 1).max(1);
                        let mut __stg_0: Vec<f32> = (0..__stg_n_0).map(|__j| ctx.ud300c.get_f32(__stg_w_0 + (__j as i32) * 1)).collect();
                        let __alias_pre_4: Vec<f32> = vec![x1];
                        let mut __alias_4: Vec<f32> = __alias_pre_4.clone();
                        let __alias_pre_5: Vec<f32> = vec![x1];
                        let mut __alias_5: Vec<f32> = __alias_pre_5.clone();
                        crate::alg01::alg01(&__stg_0, &xx2, l3, std::slice::from_ref(&x2), &mut __alias_4, &mut __alias_5, 1, 0, 0);
                        if __alias_4[0] != __alias_pre_4[0] { x1 = __alias_4[0]; }
                        if __alias_5[0] != __alias_pre_5[0] { x1 = __alias_5[0]; }
                    }
                    { let __idx = 8016 + (((j) - 1)); let __val = ctx.ud300c.get_f32(8016 + (((j) - 1)))*x1; ctx.ud300c.set_f32(__idx, __val); }
                    j = j + __do_step_85;
                }
                __label = 350;
            }
            350 => {
                if iw < 5 {
                    __label = 420;
                    continue 'dispatch;
                }
                if iw != 5 {
                    __label = 370;
                    continue 'dispatch;
                }
                j = 1;
                let __do_end_93 = ctx.ud300c.get_i32(2);
                let __do_step_93 = 1;
                while (__do_step_93 > 0 && j <= __do_end_93) || (__do_step_93 < 0 && j >= __do_end_93) {
                    { let __idx = 5307 + (((j) - 1) + ((ctx.ud300c.get_i32(17)) - 1) * (21)); let __val = f32::tan((ctx.ud300c.get_f32(7995 + (((j) - 1)))+xx1[etch_f77_rt::f_idx(j)])/ctx.ud300c.get_f32(8426)); ctx.ud300c.set_f32(__idx, __val); }
                    j = j + __do_step_93;
                }
                __label = 420;
                continue 'dispatch;
            }
            370 => {
                if iw == 7 {
                    __label = 400;
                    continue 'dispatch;
                }
                j = 1;
                let __do_end_97 = ctx.ud300c.get_i32(2);
                let __do_step_97 = 1;
                while (__do_step_97 > 0 && j <= __do_end_97) || (__do_step_97 < 0 && j >= __do_end_97) {
                    xx2[etch_f77_rt::f_idx(j)] = f32::tan((f32::atan((ctx.ud300c.get_f32(897 + (((j) - 1) + ((ctx.ud300c.get_i32(17)+1) - 1) * (21)))-ctx.ud300c.get_f32(897 + (((j) - 1) + ((ctx.ud300c.get_i32(17)) - 1) * (21))))/(ctx.ud300c.get_f32(2157 + (((j) - 1) + ((ctx.ud300c.get_i32(17)+1) - 1) * (21)))-ctx.ud300c.get_f32(2157 + (((j) - 1) + ((ctx.ud300c.get_i32(17)) - 1) * (21)))))+f32::atan((ctx.ud300c.get_f32(897 + (((j) - 1) + ((ctx.ud300c.get_i32(17)) - 1) * (21)))-ctx.ud300c.get_f32(897 + (((j) - 1) + ((ctx.ud300c.get_i32(17)-1) - 1) * (21))))/(ctx.ud300c.get_f32(2157 + (((j) - 1) + ((ctx.ud300c.get_i32(17)) - 1) * (21)))-ctx.ud300c.get_f32(2157 + (((j) - 1) + ((ctx.ud300c.get_i32(17)-1) - 1) * (21))))))/2.0_f32);
                    j = j + __do_step_97;
                }
                l1 = ctx.ud300c.get_i32(309 + (((ctx.ud300c.get_i32(17)) - 1)));
                {
                    let __stg_w_0: i32 = 7507i32 + (((l1) - (1i32))) * 1i32;
                    let __stg_n_0: usize = (((7657i32 - __stg_w_0).max(1) as usize + 1 - 1) / 1).max(1);
                    let mut __stg_0: Vec<f32> = (0..__stg_n_0).map(|__j| ctx.ud300c.get_f32(__stg_w_0 + (__j as i32) * 1)).collect();
                    let __stg_w_1: i32 = 7357i32 + (((l1) - (1i32))) * 1i32;
                    let __stg_n_1: usize = (((7507i32 - __stg_w_1).max(1) as usize + 1 - 1) / 1).max(1);
                    let mut __stg_1: Vec<f32> = (0..__stg_n_1).map(|__j| ctx.ud300c.get_f32(__stg_w_1 + (__j as i32) * 1)).collect();
                    let __stg_w_3: i32 = 897i32 + (((1) - (1i32)) + (((ctx.ud300c.get_i32(17)) - (1i32))) * (21i32)) * 1i32;
                    let __stg_n_3: usize = (((1527i32 - __stg_w_3).max(1) as usize + 1 - 1) / 1).max(1);
                    let mut __stg_3: Vec<f32> = (0..__stg_n_3).map(|__j| ctx.ud300c.get_f32(__stg_w_3 + (__j as i32) * 1)).collect();
                    crate::alg01::alg01(&__stg_0, &__stg_1, ctx.ud300c.get_i32(39 + (((ctx.ud300c.get_i32(17)) - 1))), &__stg_3, std::slice::from_mut(&mut x1), &mut xx3, ctx.ud300c.get_i32(2), 0, 1);
                }
                j = 1;
                let __do_end_102 = ctx.ud300c.get_i32(2);
                let __do_step_102 = 1;
                while (__do_step_102 > 0 && j <= __do_end_102) || (__do_step_102 < 0 && j >= __do_end_102) {
                    { let __idx = 5307 + (((j) - 1) + ((ctx.ud300c.get_i32(17)) - 1) * (21)); let __val = f32::tan(f32::atan((f32::tan(ctx.ud300c.get_f32(7995 + (((j) - 1)))/ctx.ud300c.get_f32(8426))*(1.0_f32-xx3[etch_f77_rt::f_idx(j)]*xx2[etch_f77_rt::f_idx(j)])-xx2[etch_f77_rt::f_idx(j)]*ctx.ud300c.get_f32(8037 + (((j) - 1)))*f32::sqrt(1.0_f32+(xx3[etch_f77_rt::f_idx(j)]).powi(2)))/f32::sqrt(1.0_f32+(xx2[etch_f77_rt::f_idx(j)]).powi(2)))+xx1[etch_f77_rt::f_idx(j)]/ctx.ud300c.get_f32(8426)); ctx.ud300c.set_f32(__idx, __val); }
                    j = j + __do_step_102;
                }
                __label = 420;
                continue 'dispatch;
            }
            400 => {
                xn = ctx.ud300c.get_f32(7197 + (((ctx.ud300c.get_i32(17)) - 1)))*ctx.ud300c.get_f32(7227 + (((ctx.ud300c.get_i32(14)) - 1)))*ctx.ud300c.get_f32(8427)/(30.0_f32*ctx.ud300c.get_f32(8414));
                {
                    let __stg_w_0: i32 = 6187i32 + (((l2) - (1i32))) * 1i32;
                    let __stg_n_0: usize = (((6287i32 - __stg_w_0).max(1) as usize + 1 - 1) / 1).max(1);
                    let mut __stg_0: Vec<f32> = (0..__stg_n_0).map(|__j| ctx.ud300c.get_f32(__stg_w_0 + (__j as i32) * 1)).collect();
                    let __stg_w_1: i32 = 6887i32 + (((l2) - (1i32))) * 1i32;
                    let __stg_n_1: usize = (((6987i32 - __stg_w_1).max(1) as usize + 1 - 1) / 1).max(1);
                    let mut __stg_1: Vec<f32> = (0..__stg_n_1).map(|__j| ctx.ud300c.get_f32(__stg_w_1 + (__j as i32) * 1)).collect();
                    crate::alg01::alg01(&__stg_0, &__stg_1, l3, &xx5, &mut xx2, std::slice::from_mut(&mut x1), ctx.ud300c.get_i32(2), l4, 0);
                }
                {
                    let __stg_w_0: i32 = 6187i32 + (((l2) - (1i32))) * 1i32;
                    let __stg_n_0: usize = (((6287i32 - __stg_w_0).max(1) as usize + 1 - 1) / 1).max(1);
                    let mut __stg_0: Vec<f32> = (0..__stg_n_0).map(|__j| ctx.ud300c.get_f32(__stg_w_0 + (__j as i32) * 1)).collect();
                    let __stg_w_1: i32 = 6987i32 + (((l2) - (1i32))) * 1i32;
                    let __stg_n_1: usize = (((7087i32 - __stg_w_1).max(1) as usize + 1 - 1) / 1).max(1);
                    let mut __stg_1: Vec<f32> = (0..__stg_n_1).map(|__j| ctx.ud300c.get_f32(__stg_w_1 + (__j as i32) * 1)).collect();
                    crate::alg01::alg01(&__stg_0, &__stg_1, l3, &xx5, &mut xx3, std::slice::from_mut(&mut x1), ctx.ud300c.get_i32(2), l4, 0);
                }
                {
                    let __stg_w_0: i32 = 6187i32 + (((l2) - (1i32))) * 1i32;
                    let __stg_n_0: usize = (((6287i32 - __stg_w_0).max(1) as usize + 1 - 1) / 1).max(1);
                    let mut __stg_0: Vec<f32> = (0..__stg_n_0).map(|__j| ctx.ud300c.get_f32(__stg_w_0 + (__j as i32) * 1)).collect();
                    let __stg_w_1: i32 = 7087i32 + (((l2) - (1i32))) * 1i32;
                    let __stg_n_1: usize = (((7187i32 - __stg_w_1).max(1) as usize + 1 - 1) / 1).max(1);
                    let mut __stg_1: Vec<f32> = (0..__stg_n_1).map(|__j| ctx.ud300c.get_f32(__stg_w_1 + (__j as i32) * 1)).collect();
                    crate::alg01::alg01(&__stg_0, &__stg_1, l3, &xx5, &mut xx4, std::slice::from_mut(&mut x1), ctx.ud300c.get_i32(2), l4, 0);
                }
                ii = ctx.ud300c.get_i32(17)+ctx.ud300c.get_i32(219 + (((ctx.ud300c.get_i32(17)) - 1)));
                j = 1;
                let __do_end_111 = ctx.ud300c.get_i32(2);
                let __do_step_111 = 1;
                while (__do_step_111 > 0 && j <= __do_end_111) || (__do_step_111 < 0 && j >= __do_end_111) {
                    x1 = ctx.ud300c.get_f32(8426)*f32::atan((ctx.ud300c.get_f32(4677 + (((j) - 1) + ((ii) - 1) * (21)))-xn*ctx.ud300c.get_f32(897 + (((j) - 1) + ((ii) - 1) * (21))))/ctx.ud300c.get_f32(4047 + (((j) - 1) + ((ii) - 1) * (21))));
                    x2 = xx3[etch_f77_rt::f_idx(j)];
                    if x1 < xx1[etch_f77_rt::f_idx(j)] {
                        x2 = xx4[etch_f77_rt::f_idx(j)];
                    }
                    { let __idx = 8016 + (((j) - 1)); let __val = ctx.ud300c.get_f32(8016 + (((j) - 1)))*(1.0_f32+((x1-xx1[etch_f77_rt::f_idx(j)])/(x2-xx1[etch_f77_rt::f_idx(j)])).powi(2)); ctx.ud300c.set_f32(__idx, __val); }
                    if ctx.ud300c.get_f32(8016 + (((j) - 1))) > 0.5 {
                        ctx.ud300c.set_f32(8016 + (((j) - 1)), 0.5_f32);
                    }
                    { let __idx = 5307 + (((j) - 1) + ((ctx.ud300c.get_i32(17)) - 1) * (21)); let __val = f32::tan((ctx.ud300c.get_f32(7995 + (((j) - 1)))+(x1-xx1[etch_f77_rt::f_idx(j)])*xx2[etch_f77_rt::f_idx(j)])/ctx.ud300c.get_f32(8426)); ctx.ud300c.set_f32(__idx, __val); }
                    j = j + __do_step_111;
                }
                __label = 420;
            }
            420 => {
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
    fn alg05_matches_gfortran_oracle_bit_exact() {
        let mut out = String::new();
        // ---- CASE 1 ----
        {
            let mut ctx = crate::commons::Context::new();
            ctx.ud300c = etch_f77_rt::WordBuf::new(2048);
            ctx.ud300c.set_i32(1, 2);
            ctx.ud300c.set_i32(2, 3);
            ctx.ud300c.set_i32(3, 4);
            ctx.ud300c.set_i32(4, 1);
            ctx.ud300c.set_i32(5, 2);
            ctx.ud300c.set_i32(6, 3);
            ctx.ud300c.set_i32(7, 4);
            ctx.ud300c.set_i32(8, 1);
            ctx.ud300c.set_i32(9, 2);
            ctx.ud300c.set_i32(10, 3);
            ctx.ud300c.set_i32(11, 4);
            ctx.ud300c.set_i32(12, 1);
            ctx.ud300c.set_i32(13, 2);
            ctx.ud300c.set_i32(14, 3);
            ctx.ud300c.set_i32(15, 4);
            ctx.ud300c.set_i32(16, 1);
            alg05(&mut ctx);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 1));
            for w in 1..=2048i32 {
                let v = ctx.ud300c.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  UD300C({:4})={:08X}\n", w, v as u32));
                }
            }
        }
        // ---- CASE 2 ----
        {
            let mut ctx = crate::commons::Context::new();
            ctx.ud300c = etch_f77_rt::WordBuf::new(2048);
            ctx.ud300c.set_i32(1, 1);
            ctx.ud300c.set_i32(2, 2);
            ctx.ud300c.set_i32(3, 3);
            ctx.ud300c.set_i32(4, 4);
            ctx.ud300c.set_i32(5, 1);
            ctx.ud300c.set_i32(6, 2);
            ctx.ud300c.set_i32(7, 3);
            ctx.ud300c.set_i32(8, 4);
            ctx.ud300c.set_i32(9, 1);
            ctx.ud300c.set_i32(10, 2);
            ctx.ud300c.set_i32(11, 3);
            ctx.ud300c.set_i32(12, 4);
            ctx.ud300c.set_i32(13, 1);
            ctx.ud300c.set_i32(14, 2);
            ctx.ud300c.set_i32(15, 3);
            ctx.ud300c.set_i32(16, 4);
            alg05(&mut ctx);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 2));
            for w in 1..=2048i32 {
                let v = ctx.ud300c.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  UD300C({:4})={:08X}\n", w, v as u32));
                }
            }
        }
        // ---- CASE 3 ----
        {
            let mut ctx = crate::commons::Context::new();
            ctx.ud300c = etch_f77_rt::WordBuf::new(2048);
            ctx.ud300c.set_i32(1, 4);
            ctx.ud300c.set_i32(2, 1);
            ctx.ud300c.set_i32(3, 2);
            ctx.ud300c.set_i32(4, 3);
            ctx.ud300c.set_i32(5, 4);
            ctx.ud300c.set_i32(6, 1);
            ctx.ud300c.set_i32(7, 2);
            ctx.ud300c.set_i32(8, 3);
            ctx.ud300c.set_i32(9, 4);
            ctx.ud300c.set_i32(10, 1);
            ctx.ud300c.set_i32(11, 2);
            ctx.ud300c.set_i32(12, 3);
            ctx.ud300c.set_i32(13, 4);
            ctx.ud300c.set_i32(14, 1);
            ctx.ud300c.set_i32(15, 2);
            ctx.ud300c.set_i32(16, 3);
            alg05(&mut ctx);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 3));
            for w in 1..=2048i32 {
                let v = ctx.ud300c.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  UD300C({:4})={:08X}\n", w, v as u32));
                }
            }
        }
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/alg05.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
