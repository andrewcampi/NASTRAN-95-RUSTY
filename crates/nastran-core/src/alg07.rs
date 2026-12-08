//! Port of `vendor/nastran95/mis/alg07.f` (`SUBROUTINE ALG07`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

#[allow(unused_mut, unused_variables, unused_assignments, clippy::all)]
/// Port of Fortran `SUBROUTINE ALG07`.
pub fn alg07(ctx: &mut crate::commons::Context) {
    let mut il: i32 = 0i32;
    let mut iw: i32 = 0i32;
    let mut j: i32 = 0i32;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut x1: f32 = 0.0f32;
    let mut x2: f32 = 0.0f32;
    let mut x3: f32 = 0.0f32;
    let mut x4: f32 = 0.0f32;
    let mut xn: f32 = 0.0f32;
    let mut __do_end_8: i32 = 0;
    let mut __do_step_8: i32 = 1;
    let mut __do_end_21: i32 = 0;
    let mut __do_step_21: i32 = 1;
    let mut __do_end_58: i32 = 0;
    let mut __do_step_58: i32 = 1;
    let mut __do_end_70: i32 = 0;
    let mut __do_step_70: i32 = 1;
    let mut __do_end_93: i32 = 0;
    let mut __do_step_93: i32 = 1;
    let mut __do_end_105: i32 = 0;
    let mut __do_step_105: i32 = 1;
    let mut __label: i32 = 0;
    'dispatch: loop {
        match __label {
            0 => {
                l1 = ctx.ud300c.get_i32(17)+ctx.ud300c.get_i32(219 + (((ctx.ud300c.get_i32(17)) - 1)));
                l2 = ctx.ud300c.get_i32(17)+ctx.ud300c.get_i32(249 + (((ctx.ud300c.get_i32(17)) - 1)));
                iw = ctx.ud300c.get_i32(69 + (((ctx.ud300c.get_i32(17)) - 1)));
                il = ctx.ud300c.get_i32(99 + (((ctx.ud300c.get_i32(17)) - 1)));
                xn = ctx.ud300c.get_f32(7197 + (((ctx.ud300c.get_i32(17)) - 1)))*ctx.ud300c.get_f32(7227 + (((ctx.ud300c.get_i32(14)) - 1)))*ctx.ud300c.get_f32(8427)/(30.0_f32*ctx.ud300c.get_f32(8414));
                match iw {
                    1 => { __label = 100; continue 'dispatch; }
                    2 => { __label = 250; continue 'dispatch; }
                    3 => { __label = 270; continue 'dispatch; }
                    4 => { __label = 290; continue 'dispatch; }
                    5 => { __label = 440; continue 'dispatch; }
                    6 => { __label = 440; continue 'dispatch; }
                    7 => { __label = 440; continue 'dispatch; }
                    _ => {}
                }
                __label = 100;
            }
            100 => {
                match il {
                    1 => { __label = 110; continue 'dispatch; }
                    2 => { __label = 190; continue 'dispatch; }
                    3 => { __label = 210; continue 'dispatch; }
                    4 => { __label = 110; continue 'dispatch; }
                    _ => {}
                }
                __label = 110;
            }
            110 => {
                if l2 != ctx.ud300c.get_i32(17) {
                    __label = 150;
                    continue 'dispatch;
                }
                j = 1;
                __do_end_8 = ctx.ud300c.get_i32(2);
                __do_step_8 = 1;
                if (__do_step_8 > 0 && j <= __do_end_8) || (__do_step_8 < 0 && j >= __do_end_8) {
                    __label = 1000008;
                } else {
                    __label = 2000008;
                }
            }
            1000008 => {
                if ctx.ud300c.get_i32(16) == 1 && ctx.ud300c.get_i32(28) == 0 {
                    __label = 120;
                    continue 'dispatch;
                }
                if ctx.ud300c.get_i32(28) == 0 {
                    { let __idx = 8079 + (((j) - 1)); let __val = ctx.ud300c.get_f32(4047 + (((j) - 1) + ((ctx.ud300c.get_i32(17)) - 1) * (21))); ctx.ud300c.set_f32(__idx, __val); }
                }
                x1 = ctx.ud300c.get_f32(2787 + (((j) - 1) + ((ctx.ud300c.get_i32(17)) - 1) * (21)))-((ctx.ud300c.get_f32(8079 + (((j) - 1)))).powi(2)+(ctx.ud300c.get_f32(4677 + (((j) - 1) + ((ctx.ud300c.get_i32(17)) - 1) * (21)))).powi(2))/(2.0_f32*ctx.ud300c.get_f32(8416)*ctx.ud300c.get_f32(8415));
                x2 = ctx.ud300c.get_f32(2787 + (((j) - 1) + ((ctx.ud300c.get_i32(17)) - 1) * (21)))-((ctx.ud300c.get_f32(4677 + (((j) - 1) + ((ctx.ud300c.get_i32(17)) - 1) * (21)))).powi(2)-((ctx.ud300c.get_f32(4677 + (((j) - 1) + ((ctx.ud300c.get_i32(17)) - 1) * (21)))-xn*ctx.ud300c.get_f32(897 + (((j) - 1) + ((ctx.ud300c.get_i32(17)) - 1) * (21))))).powi(2))/(2.0_f32*ctx.ud300c.get_f32(8416)*ctx.ud300c.get_f32(8415));
                if x1 < ctx.ud300c.get_f32(8425) {
                    x1 = ctx.ud300c.get_f32(8425);
                }
                if x2 < ctx.ud300c.get_f32(8425) {
                    x2 = ctx.ud300c.get_f32(8425);
                }
                x3 = 1.0_f32/(1.0_f32+ctx.ud300c.get_f32(8016 + (((j) - 1)))*(1.0_f32-{ let __ca_1 = ctx.ud300c.get_f32(3417 + (((j) - 1) + ((ctx.ud300c.get_i32(17)) - 1) * (21))); crate::alg4::alg4(ctx, x1, __ca_1) }/{ let __ca_1 = ctx.ud300c.get_f32(3417 + (((j) - 1) + ((ctx.ud300c.get_i32(17)) - 1) * (21))); crate::alg4::alg4(ctx, x2, __ca_1) }));
                __label = 130;
                continue 'dispatch;
            }
            120 => {
                x3 = 1.0_f32;
                __label = 130;
            }
            130 => {
                { let __idx = 2787 + (((j) - 1) + ((ctx.ud300c.get_i32(17)) - 1) * (21)); let __val = { let __ca_0 = ctx.ud300c.get_f32(3417 + (((j) - 1) + ((l1) - 1) * (21))); let __ca_1 = ctx.ud300c.get_f32(7995 + (((j) - 1)))/x3; crate::alg2::alg2(ctx, __ca_0, __ca_1) }; ctx.ud300c.set_f32(__idx, __val); }
                { let __idx = 3417 + (((j) - 1) + ((ctx.ud300c.get_i32(17)) - 1) * (21)); let __val = { let __ca_0 = ctx.ud300c.get_f32(7995 + (((j) - 1))); let __ca_1 = ctx.ud300c.get_f32(2787 + (((j) - 1) + ((ctx.ud300c.get_i32(17)) - 1) * (21))); crate::alg3::alg3(ctx, __ca_0, __ca_1) }; ctx.ud300c.set_f32(__idx, __val); }
                j = j + __do_step_8;
                if (__do_step_8 > 0 && j <= __do_end_8) || (__do_step_8 < 0 && j >= __do_end_8) {
                    __label = 1000008;
                    continue 'dispatch;
                }
                __label = 2000008;
            }
            2000008 => {
                __label = 230;
                continue 'dispatch;
            }
            150 => {
                j = 1;
                __do_end_21 = ctx.ud300c.get_i32(2);
                __do_step_21 = 1;
                if (__do_step_21 > 0 && j <= __do_end_21) || (__do_step_21 < 0 && j >= __do_end_21) {
                    __label = 1000021;
                } else {
                    __label = 2000021;
                }
            }
            1000021 => {
                if ctx.ud300c.get_i32(16) == 1 && l2 > ctx.ud300c.get_i32(17) {
                    __label = 160;
                    continue 'dispatch;
                }
                x1 = ctx.ud300c.get_f32(2787 + (((j) - 1) + ((l1) - 1) * (21)))-((ctx.ud300c.get_f32(4677 + (((j) - 1) + ((l1) - 1) * (21)))).powi(2)-((ctx.ud300c.get_f32(4677 + (((j) - 1) + ((l1) - 1) * (21)))-xn*ctx.ud300c.get_f32(897 + (((j) - 1) + ((l1) - 1) * (21))))).powi(2))/(2.0_f32*ctx.ud300c.get_f32(8416)*ctx.ud300c.get_f32(8415))+(xn).powi(2)*((ctx.ud300c.get_f32(897 + (((j) - 1) + ((ctx.ud300c.get_i32(17)) - 1) * (21)))).powi(2)-(ctx.ud300c.get_f32(897 + (((j) - 1) + ((l1) - 1) * (21)))).powi(2))/(2.0_f32*ctx.ud300c.get_f32(8416)*ctx.ud300c.get_f32(8415));
                if x1 < ctx.ud300c.get_f32(8425) {
                    x1 = ctx.ud300c.get_f32(8425);
                }
                x2 = ctx.ud300c.get_f32(2787 + (((j) - 1) + ((l2) - 1) * (21)))-((ctx.ud300c.get_f32(4047 + (((j) - 1) + ((l2) - 1) * (21)))).powi(2)+(ctx.ud300c.get_f32(4677 + (((j) - 1) + ((l2) - 1) * (21)))).powi(2))/(2.0_f32*ctx.ud300c.get_f32(8416)*ctx.ud300c.get_f32(8415));
                x3 = ctx.ud300c.get_f32(2787 + (((j) - 1) + ((l2) - 1) * (21)))-((ctx.ud300c.get_f32(4677 + (((j) - 1) + ((l2) - 1) * (21)))).powi(2)-((ctx.ud300c.get_f32(4677 + (((j) - 1) + ((l2) - 1) * (21)))-xn*ctx.ud300c.get_f32(897 + (((j) - 1) + ((l2) - 1) * (21))))).powi(2))/(2.0_f32*ctx.ud300c.get_f32(8416)*ctx.ud300c.get_f32(8415));
                if x2 < ctx.ud300c.get_f32(8425) {
                    x2 = ctx.ud300c.get_f32(8425);
                }
                if x3 < ctx.ud300c.get_f32(8425) {
                    x3 = ctx.ud300c.get_f32(8425);
                }
                x4 = 1.0_f32-ctx.ud300c.get_f32(8016 + (((j) - 1)))/{ let __ca_1 = ctx.ud300c.get_f32(3417 + (((j) - 1) + ((l1) - 1) * (21))); crate::alg4::alg4(ctx, x1, __ca_1) }*({ let __ca_1 = ctx.ud300c.get_f32(3417 + (((j) - 1) + ((l2) - 1) * (21))); crate::alg4::alg4(ctx, x3, __ca_1) }-{ let __ca_1 = ctx.ud300c.get_f32(3417 + (((j) - 1) + ((l2) - 1) * (21))); crate::alg4::alg4(ctx, x2, __ca_1) });
                __label = 170;
                continue 'dispatch;
            }
            160 => {
                x4 = 1.0_f32;
                __label = 170;
            }
            170 => {
                { let __idx = 2787 + (((j) - 1) + ((ctx.ud300c.get_i32(17)) - 1) * (21)); let __val = { let __ca_0 = ctx.ud300c.get_f32(3417 + (((j) - 1) + ((l1) - 1) * (21))); let __ca_1 = ctx.ud300c.get_f32(7995 + (((j) - 1)))/x4; crate::alg2::alg2(ctx, __ca_0, __ca_1) }; ctx.ud300c.set_f32(__idx, __val); }
                { let __idx = 3417 + (((j) - 1) + ((ctx.ud300c.get_i32(17)) - 1) * (21)); let __val = { let __ca_0 = ctx.ud300c.get_f32(7995 + (((j) - 1))); let __ca_1 = ctx.ud300c.get_f32(2787 + (((j) - 1) + ((ctx.ud300c.get_i32(17)) - 1) * (21))); crate::alg3::alg3(ctx, __ca_0, __ca_1) }; ctx.ud300c.set_f32(__idx, __val); }
                j = j + __do_step_21;
                if (__do_step_21 > 0 && j <= __do_end_21) || (__do_step_21 < 0 && j >= __do_end_21) {
                    __label = 1000021;
                    continue 'dispatch;
                }
                __label = 2000021;
            }
            2000021 => {
                __label = 230;
                continue 'dispatch;
            }
            190 => {
                j = 1;
                let __do_end_62 = ctx.ud300c.get_i32(2);
                let __do_step_62 = 1;
                while (__do_step_62 > 0 && j <= __do_end_62) || (__do_step_62 < 0 && j >= __do_end_62) {
                    { let __idx = 2787 + (((j) - 1) + ((ctx.ud300c.get_i32(17)) - 1) * (21)); let __val = ctx.ud300c.get_f32(2787 + (((j) - 1) + ((l1) - 1) * (21)))+({ let __ca_0 = ctx.ud300c.get_f32(3417 + (((j) - 1) + ((l1) - 1) * (21))); let __ca_1 = ctx.ud300c.get_f32(7995 + (((j) - 1))); crate::alg2::alg2(ctx, __ca_0, __ca_1) }-ctx.ud300c.get_f32(2787 + (((j) - 1) + ((l1) - 1) * (21))))/ctx.ud300c.get_f32(8016 + (((j) - 1))); ctx.ud300c.set_f32(__idx, __val); }
                    { let __idx = 3417 + (((j) - 1) + ((ctx.ud300c.get_i32(17)) - 1) * (21)); let __val = { let __ca_0 = ctx.ud300c.get_f32(7995 + (((j) - 1))); let __ca_1 = ctx.ud300c.get_f32(2787 + (((j) - 1) + ((ctx.ud300c.get_i32(17)) - 1) * (21))); crate::alg3::alg3(ctx, __ca_0, __ca_1) }; ctx.ud300c.set_f32(__idx, __val); }
                    j = j + __do_step_62;
                }
                __label = 230;
                continue 'dispatch;
            }
            210 => {
                j = 1;
                let __do_end_66 = ctx.ud300c.get_i32(2);
                let __do_step_66 = 1;
                while (__do_step_66 > 0 && j <= __do_end_66) || (__do_step_66 < 0 && j >= __do_end_66) {
                    { let __idx = 3417 + (((j) - 1) + ((ctx.ud300c.get_i32(17)) - 1) * (21)); let __val = ctx.ud300c.get_f32(3417 + (((j) - 1) + ((l1) - 1) * (21)))+ctx.ud300c.get_f32(8016 + (((j) - 1))); ctx.ud300c.set_f32(__idx, __val); }
                    { let __idx = 2787 + (((j) - 1) + ((ctx.ud300c.get_i32(17)) - 1) * (21)); let __val = { let __ca_0 = ctx.ud300c.get_f32(3417 + (((j) - 1) + ((ctx.ud300c.get_i32(17)) - 1) * (21))); let __ca_1 = ctx.ud300c.get_f32(7995 + (((j) - 1))); crate::alg2::alg2(ctx, __ca_0, __ca_1) }; ctx.ud300c.set_f32(__idx, __val); }
                    j = j + __do_step_66;
                }
                __label = 230;
            }
            230 => {
                j = 1;
                let __do_end_69 = ctx.ud300c.get_i32(2);
                let __do_step_69 = 1;
                while (__do_step_69 > 0 && j <= __do_end_69) || (__do_step_69 < 0 && j >= __do_end_69) {
                    { let __idx = 4677 + (((j) - 1) + ((ctx.ud300c.get_i32(17)) - 1) * (21)); let __val = (xn*ctx.ud300c.get_f32(7935 + (((j) - 1)))*ctx.ud300c.get_f32(4677 + (((j) - 1) + ((ctx.ud300c.get_i32(17)-1) - 1) * (21)))+(ctx.ud300c.get_f32(2787 + (((j) - 1) + ((ctx.ud300c.get_i32(17)) - 1) * (21)))-ctx.ud300c.get_f32(2787 + (((j) - 1) + ((ctx.ud300c.get_i32(17)-1) - 1) * (21))))*ctx.ud300c.get_f32(8416)*ctx.ud300c.get_f32(8415))/(xn*ctx.ud300c.get_f32(897 + (((j) - 1) + ((ctx.ud300c.get_i32(17)) - 1) * (21)))); ctx.ud300c.set_f32(__idx, __val); }
                    j = j + __do_step_69;
                }
                __label = 570;
                continue 'dispatch;
            }
            250 => {
                j = 1;
                let __do_end_72 = ctx.ud300c.get_i32(2);
                let __do_step_72 = 1;
                while (__do_step_72 > 0 && j <= __do_end_72) || (__do_step_72 < 0 && j >= __do_end_72) {
                    { let __idx = 2787 + (((j) - 1) + ((ctx.ud300c.get_i32(17)) - 1) * (21)); let __val = ctx.ud300c.get_f32(7995 + (((j) - 1))); ctx.ud300c.set_f32(__idx, __val); }
                    { let __idx = 4677 + (((j) - 1) + ((ctx.ud300c.get_i32(17)) - 1) * (21)); let __val = (xn*ctx.ud300c.get_f32(7935 + (((j) - 1)))*ctx.ud300c.get_f32(4677 + (((j) - 1) + ((ctx.ud300c.get_i32(17)-1) - 1) * (21)))+(ctx.ud300c.get_f32(2787 + (((j) - 1) + ((ctx.ud300c.get_i32(17)) - 1) * (21)))-ctx.ud300c.get_f32(2787 + (((j) - 1) + ((ctx.ud300c.get_i32(17)-1) - 1) * (21))))*ctx.ud300c.get_f32(8416)*ctx.ud300c.get_f32(8415))/(xn*ctx.ud300c.get_f32(897 + (((j) - 1) + ((ctx.ud300c.get_i32(17)) - 1) * (21)))); ctx.ud300c.set_f32(__idx, __val); }
                    j = j + __do_step_72;
                }
                __label = 330;
                continue 'dispatch;
            }
            270 => {
                j = 1;
                let __do_end_76 = ctx.ud300c.get_i32(2);
                let __do_step_76 = 1;
                while (__do_step_76 > 0 && j <= __do_end_76) || (__do_step_76 < 0 && j >= __do_end_76) {
                    { let __idx = 4677 + (((j) - 1) + ((ctx.ud300c.get_i32(17)) - 1) * (21)); let __val = ctx.ud300c.get_f32(7995 + (((j) - 1)))/ctx.ud300c.get_f32(897 + (((j) - 1) + ((ctx.ud300c.get_i32(17)) - 1) * (21))); ctx.ud300c.set_f32(__idx, __val); }
                    j = j + __do_step_76;
                }
                __label = 310;
                continue 'dispatch;
            }
            290 => {
                j = 1;
                let __do_end_79 = ctx.ud300c.get_i32(2);
                let __do_step_79 = 1;
                while (__do_step_79 > 0 && j <= __do_end_79) || (__do_step_79 < 0 && j >= __do_end_79) {
                    { let __idx = 4677 + (((j) - 1) + ((ctx.ud300c.get_i32(17)) - 1) * (21)); let __val = ctx.ud300c.get_f32(7995 + (((j) - 1))); ctx.ud300c.set_f32(__idx, __val); }
                    j = j + __do_step_79;
                }
                __label = 310;
            }
            310 => {
                j = 1;
                let __do_end_81 = ctx.ud300c.get_i32(2);
                let __do_step_81 = 1;
                while (__do_step_81 > 0 && j <= __do_end_81) || (__do_step_81 < 0 && j >= __do_end_81) {
                    { let __idx = 2787 + (((j) - 1) + ((ctx.ud300c.get_i32(17)) - 1) * (21)); let __val = ctx.ud300c.get_f32(2787 + (((j) - 1) + ((ctx.ud300c.get_i32(17)-1) - 1) * (21)))+xn*(ctx.ud300c.get_f32(897 + (((j) - 1) + ((ctx.ud300c.get_i32(17)) - 1) * (21)))*ctx.ud300c.get_f32(4677 + (((j) - 1) + ((ctx.ud300c.get_i32(17)) - 1) * (21)))-ctx.ud300c.get_f32(7935 + (((j) - 1)))*ctx.ud300c.get_f32(4677 + (((j) - 1) + ((ctx.ud300c.get_i32(17)-1) - 1) * (21))))/(ctx.ud300c.get_f32(8416)*ctx.ud300c.get_f32(8415)); ctx.ud300c.set_f32(__idx, __val); }
                    j = j + __do_step_81;
                }
                __label = 330;
            }
            330 => {
                match il {
                    1 => { __label = 340; continue 'dispatch; }
                    2 => { __label = 400; continue 'dispatch; }
                    3 => { __label = 420; continue 'dispatch; }
                    4 => { __label = 340; continue 'dispatch; }
                    _ => {}
                }
                __label = 340;
            }
            340 => {
                if l2 != ctx.ud300c.get_i32(17) {
                    __label = 370;
                    continue 'dispatch;
                }
                j = 1;
                __do_end_58 = ctx.ud300c.get_i32(2);
                __do_step_58 = 1;
                if (__do_step_58 > 0 && j <= __do_end_58) || (__do_step_58 < 0 && j >= __do_end_58) {
                    __label = 1000058;
                } else {
                    __label = 2000058;
                }
            }
            1000058 => {
                if ctx.ud300c.get_i32(16) == 1 && ctx.ud300c.get_i32(28) == 0 {
                    __label = 350;
                    continue 'dispatch;
                }
                if ctx.ud300c.get_i32(28) == 0 {
                    { let __idx = 8079 + (((j) - 1)); let __val = ctx.ud300c.get_f32(4047 + (((j) - 1) + ((ctx.ud300c.get_i32(17)) - 1) * (21))); ctx.ud300c.set_f32(__idx, __val); }
                }
                x1 = ctx.ud300c.get_f32(2787 + (((j) - 1) + ((ctx.ud300c.get_i32(17)) - 1) * (21)))-((ctx.ud300c.get_f32(8079 + (((j) - 1)))).powi(2)+(ctx.ud300c.get_f32(4677 + (((j) - 1) + ((ctx.ud300c.get_i32(17)) - 1) * (21)))).powi(2))/(2.0_f32*ctx.ud300c.get_f32(8416)*ctx.ud300c.get_f32(8415));
                x2 = ctx.ud300c.get_f32(2787 + (((j) - 1) + ((ctx.ud300c.get_i32(17)) - 1) * (21)))-((ctx.ud300c.get_f32(4677 + (((j) - 1) + ((ctx.ud300c.get_i32(17)) - 1) * (21)))).powi(2)-((ctx.ud300c.get_f32(4677 + (((j) - 1) + ((ctx.ud300c.get_i32(17)) - 1) * (21)))-xn*ctx.ud300c.get_f32(897 + (((j) - 1) + ((ctx.ud300c.get_i32(17)) - 1) * (21))))).powi(2))/(2.0_f32*ctx.ud300c.get_f32(8416)*ctx.ud300c.get_f32(8415));
                if x1 < ctx.ud300c.get_f32(8425) {
                    x1 = ctx.ud300c.get_f32(8425);
                }
                if x2 < ctx.ud300c.get_f32(8425) {
                    x2 = ctx.ud300c.get_f32(8425);
                }
                x3 = 1.0_f32/(1.0_f32+ctx.ud300c.get_f32(8016 + (((j) - 1)))*(1.0_f32-{ let __ca_1 = ctx.ud300c.get_f32(3417 + (((j) - 1) + ((ctx.ud300c.get_i32(17)) - 1) * (21))); crate::alg4::alg4(ctx, x1, __ca_1) }/{ let __ca_1 = ctx.ud300c.get_f32(3417 + (((j) - 1) + ((ctx.ud300c.get_i32(17)) - 1) * (21))); crate::alg4::alg4(ctx, x2, __ca_1) }));
                __label = 360;
                continue 'dispatch;
            }
            350 => {
                x3 = 1.0_f32;
                __label = 360;
            }
            360 => {
                { let __idx = 3417 + (((j) - 1) + ((ctx.ud300c.get_i32(17)) - 1) * (21)); let __val = { let __ca_0 = x3*{ let __ca_0 = ctx.ud300c.get_f32(2787 + (((j) - 1) + ((ctx.ud300c.get_i32(17)) - 1) * (21))); let __ca_1 = ctx.ud300c.get_f32(3417 + (((j) - 1) + ((l1) - 1) * (21))); crate::alg4::alg4(ctx, __ca_0, __ca_1) }; let __ca_1 = ctx.ud300c.get_f32(2787 + (((j) - 1) + ((ctx.ud300c.get_i32(17)) - 1) * (21))); crate::alg3::alg3(ctx, __ca_0, __ca_1) }; ctx.ud300c.set_f32(__idx, __val); }
                j = j + __do_step_58;
                if (__do_step_58 > 0 && j <= __do_end_58) || (__do_step_58 < 0 && j >= __do_end_58) {
                    __label = 1000058;
                    continue 'dispatch;
                }
                __label = 2000058;
            }
            2000058 => {
                __label = 570;
                continue 'dispatch;
            }
            370 => {
                j = 1;
                __do_end_70 = ctx.ud300c.get_i32(2);
                __do_step_70 = 1;
                if (__do_step_70 > 0 && j <= __do_end_70) || (__do_step_70 < 0 && j >= __do_end_70) {
                    __label = 1000070;
                } else {
                    __label = 2000070;
                }
            }
            1000070 => {
                if ctx.ud300c.get_i32(16) == 1 && l2 > ctx.ud300c.get_i32(17) {
                    __label = 380;
                    continue 'dispatch;
                }
                x1 = ctx.ud300c.get_f32(2787 + (((j) - 1) + ((l1) - 1) * (21)))-((ctx.ud300c.get_f32(4677 + (((j) - 1) + ((l1) - 1) * (21)))).powi(2)-((ctx.ud300c.get_f32(4677 + (((j) - 1) + ((l1) - 1) * (21)))-xn*ctx.ud300c.get_f32(897 + (((j) - 1) + ((l1) - 1) * (21))))).powi(2))/(2.0_f32*ctx.ud300c.get_f32(8416)*ctx.ud300c.get_f32(8415))+(xn).powi(2)*((ctx.ud300c.get_f32(897 + (((j) - 1) + ((ctx.ud300c.get_i32(17)) - 1) * (21)))).powi(2)-(ctx.ud300c.get_f32(897 + (((j) - 1) + ((l1) - 1) * (21)))).powi(2))/(2.0_f32*ctx.ud300c.get_f32(8416)*ctx.ud300c.get_f32(8415));
                if x1 < ctx.ud300c.get_f32(8425) {
                    x1 = ctx.ud300c.get_f32(8425);
                }
                x2 = ctx.ud300c.get_f32(2787 + (((j) - 1) + ((l2) - 1) * (21)))-((ctx.ud300c.get_f32(4047 + (((j) - 1) + ((l2) - 1) * (21)))).powi(2)+(ctx.ud300c.get_f32(4677 + (((j) - 1) + ((l2) - 1) * (21)))).powi(2))/(2.0_f32*ctx.ud300c.get_f32(8416)*ctx.ud300c.get_f32(8415));
                x3 = ctx.ud300c.get_f32(2787 + (((j) - 1) + ((l2) - 1) * (21)))-((ctx.ud300c.get_f32(4677 + (((j) - 1) + ((l2) - 1) * (21)))).powi(2)-((ctx.ud300c.get_f32(4677 + (((j) - 1) + ((l2) - 1) * (21)))-xn*ctx.ud300c.get_f32(897 + (((j) - 1) + ((l2) - 1) * (21))))).powi(2))/(2.0_f32*ctx.ud300c.get_f32(8416)*ctx.ud300c.get_f32(8415));
                if x2 < ctx.ud300c.get_f32(8425) {
                    x2 = ctx.ud300c.get_f32(8425);
                }
                if x3 < ctx.ud300c.get_f32(8425) {
                    x3 = ctx.ud300c.get_f32(8425);
                }
                x4 = 1.0_f32-ctx.ud300c.get_f32(8016 + (((j) - 1)))/{ let __ca_1 = ctx.ud300c.get_f32(3417 + (((j) - 1) + ((l1) - 1) * (21))); crate::alg4::alg4(ctx, x1, __ca_1) }*({ let __ca_1 = ctx.ud300c.get_f32(3417 + (((j) - 1) + ((l2) - 1) * (21))); crate::alg4::alg4(ctx, x3, __ca_1) }-{ let __ca_1 = ctx.ud300c.get_f32(3417 + (((j) - 1) + ((l2) - 1) * (21))); crate::alg4::alg4(ctx, x2, __ca_1) });
                __label = 390;
                continue 'dispatch;
            }
            380 => {
                x4 = 1.0_f32;
                __label = 390;
            }
            390 => {
                { let __idx = 3417 + (((j) - 1) + ((ctx.ud300c.get_i32(17)) - 1) * (21)); let __val = { let __ca_0 = x4*{ let __ca_0 = ctx.ud300c.get_f32(2787 + (((j) - 1) + ((ctx.ud300c.get_i32(17)) - 1) * (21))); let __ca_1 = ctx.ud300c.get_f32(3417 + (((j) - 1) + ((l1) - 1) * (21))); crate::alg4::alg4(ctx, __ca_0, __ca_1) }; let __ca_1 = ctx.ud300c.get_f32(2787 + (((j) - 1) + ((ctx.ud300c.get_i32(17)) - 1) * (21))); crate::alg3::alg3(ctx, __ca_0, __ca_1) }; ctx.ud300c.set_f32(__idx, __val); }
                j = j + __do_step_70;
                if (__do_step_70 > 0 && j <= __do_end_70) || (__do_step_70 < 0 && j >= __do_end_70) {
                    __label = 1000070;
                    continue 'dispatch;
                }
                __label = 2000070;
            }
            2000070 => {
                __label = 570;
                continue 'dispatch;
            }
            400 => {
                j = 1;
                let __do_end_112 = ctx.ud300c.get_i32(2);
                let __do_step_112 = 1;
                while (__do_step_112 > 0 && j <= __do_end_112) || (__do_step_112 < 0 && j >= __do_end_112) {
                    { let __idx = 3417 + (((j) - 1) + ((ctx.ud300c.get_i32(17)) - 1) * (21)); let __val = { let __ca_0 = { let __ca_0 = ctx.ud300c.get_f32(2787 + (((j) - 1) + ((l1) - 1) * (21)))+ctx.ud300c.get_f32(8016 + (((j) - 1)))*(ctx.ud300c.get_f32(2787 + (((j) - 1) + ((ctx.ud300c.get_i32(17)) - 1) * (21)))-ctx.ud300c.get_f32(2787 + (((j) - 1) + ((l1) - 1) * (21)))); let __ca_1 = ctx.ud300c.get_f32(3417 + (((j) - 1) + ((l1) - 1) * (21))); crate::alg4::alg4(ctx, __ca_0, __ca_1) }; let __ca_1 = ctx.ud300c.get_f32(2787 + (((j) - 1) + ((ctx.ud300c.get_i32(17)) - 1) * (21))); crate::alg3::alg3(ctx, __ca_0, __ca_1) }; ctx.ud300c.set_f32(__idx, __val); }
                    j = j + __do_step_112;
                }
                __label = 570;
                continue 'dispatch;
            }
            420 => {
                j = 1;
                let __do_end_115 = ctx.ud300c.get_i32(2);
                let __do_step_115 = 1;
                while (__do_step_115 > 0 && j <= __do_end_115) || (__do_step_115 < 0 && j >= __do_end_115) {
                    { let __idx = 3417 + (((j) - 1) + ((ctx.ud300c.get_i32(17)) - 1) * (21)); let __val = ctx.ud300c.get_f32(3417 + (((j) - 1) + ((l1) - 1) * (21)))+ctx.ud300c.get_f32(8016 + (((j) - 1))); ctx.ud300c.set_f32(__idx, __val); }
                    j = j + __do_step_115;
                }
                __label = 570;
                continue 'dispatch;
            }
            440 => {
                j = 1;
                let __do_end_118 = ctx.ud300c.get_i32(2);
                let __do_step_118 = 1;
                while (__do_step_118 > 0 && j <= __do_end_118) || (__do_step_118 < 0 && j >= __do_end_118) {
                    { let __idx = 8058 + (((j) - 1)); let __val = ctx.ud300c.get_f32(2787 + (((j) - 1) + ((ctx.ud300c.get_i32(17)-1) - 1) * (21)))-xn*ctx.ud300c.get_f32(7935 + (((j) - 1)))*ctx.ud300c.get_f32(4677 + (((j) - 1) + ((ctx.ud300c.get_i32(17)-1) - 1) * (21)))/(ctx.ud300c.get_f32(8416)*ctx.ud300c.get_f32(8415)); ctx.ud300c.set_f32(__idx, __val); }
                    j = j + __do_step_118;
                }
                match il {
                    1 => { __label = 460; continue 'dispatch; }
                    2 => { __label = 510; continue 'dispatch; }
                    3 => { __label = 550; continue 'dispatch; }
                    4 => { __label = 460; continue 'dispatch; }
                    _ => {}
                }
                __label = 460;
            }
            460 => {
                if l2 != ctx.ud300c.get_i32(17) {
                    __label = 490;
                    continue 'dispatch;
                }
                j = 1;
                __do_end_93 = ctx.ud300c.get_i32(2);
                __do_step_93 = 1;
                if (__do_step_93 > 0 && j <= __do_end_93) || (__do_step_93 < 0 && j >= __do_end_93) {
                    __label = 1000093;
                } else {
                    __label = 2000093;
                }
            }
            1000093 => {
                x2 = ctx.ud300c.get_f32(8058 + (((j) - 1)))+((xn*ctx.ud300c.get_f32(897 + (((j) - 1) + ((ctx.ud300c.get_i32(17)) - 1) * (21))))).powi(2)/(2.0_f32*ctx.ud300c.get_f32(8416)*ctx.ud300c.get_f32(8415));
                if ctx.ud300c.get_i32(16) == 1 && ctx.ud300c.get_i32(28) == 0 {
                    __label = 470;
                    continue 'dispatch;
                }
                if ctx.ud300c.get_i32(28) == 0 {
                    { let __idx = 8079 + (((j) - 1)); let __val = ctx.ud300c.get_f32(4047 + (((j) - 1) + ((ctx.ud300c.get_i32(17)) - 1) * (21))); ctx.ud300c.set_f32(__idx, __val); }
                }
                x1 = x2-(ctx.ud300c.get_f32(8079 + (((j) - 1)))).powi(2)*(1.0_f32+(ctx.ud300c.get_f32(5307 + (((j) - 1) + ((ctx.ud300c.get_i32(17)) - 1) * (21)))).powi(2))/(2.0_f32*ctx.ud300c.get_f32(8416)*ctx.ud300c.get_f32(8415));
                if x1 < ctx.ud300c.get_f32(8425) {
                    x1 = ctx.ud300c.get_f32(8425);
                }
                if x2 < ctx.ud300c.get_f32(8425) {
                    x2 = ctx.ud300c.get_f32(8425);
                }
                x3 = 1.0_f32/(1.0_f32+ctx.ud300c.get_f32(8016 + (((j) - 1)))*(1.0_f32-{ let __ca_1 = ctx.ud300c.get_f32(3417 + (((j) - 1) + ((ctx.ud300c.get_i32(17)) - 1) * (21))); crate::alg4::alg4(ctx, x1, __ca_1) }/{ let __ca_1 = ctx.ud300c.get_f32(3417 + (((j) - 1) + ((ctx.ud300c.get_i32(17)) - 1) * (21))); crate::alg4::alg4(ctx, x2, __ca_1) }));
                __label = 480;
                continue 'dispatch;
            }
            470 => {
                x3 = 1.0_f32;
                __label = 480;
            }
            480 => {
                { let __idx = 3417 + (((j) - 1) + ((ctx.ud300c.get_i32(17)) - 1) * (21)); let __val = { let __ca_0 = x3*{ let __ca_1 = ctx.ud300c.get_f32(3417 + (((j) - 1) + ((l1) - 1) * (21))); crate::alg4::alg4(ctx, x2, __ca_1) }; crate::alg3::alg3(ctx, __ca_0, x2) }; ctx.ud300c.set_f32(__idx, __val); }
                j = j + __do_step_93;
                if (__do_step_93 > 0 && j <= __do_end_93) || (__do_step_93 < 0 && j >= __do_end_93) {
                    __label = 1000093;
                    continue 'dispatch;
                }
                __label = 2000093;
            }
            2000093 => {
                __label = 570;
                continue 'dispatch;
            }
            490 => {
                j = 1;
                __do_end_105 = ctx.ud300c.get_i32(2);
                __do_step_105 = 1;
                if (__do_step_105 > 0 && j <= __do_end_105) || (__do_step_105 < 0 && j >= __do_end_105) {
                    __label = 1000105;
                } else {
                    __label = 2000105;
                }
            }
            1000105 => {
                x4 = ctx.ud300c.get_f32(8058 + (((j) - 1)))+((xn*ctx.ud300c.get_f32(897 + (((j) - 1) + ((ctx.ud300c.get_i32(17)) - 1) * (21))))).powi(2)/(2.0_f32*ctx.ud300c.get_f32(8416)*ctx.ud300c.get_f32(8415));
                if x4 < ctx.ud300c.get_f32(8425) {
                    x4 = ctx.ud300c.get_f32(8425);
                }
                x1 = { let __ca_1 = ctx.ud300c.get_f32(3417 + (((j) - 1) + ((l1) - 1) * (21))); crate::alg4::alg4(ctx, x4, __ca_1) };
                if ctx.ud300c.get_i32(16) == 1 && l2 > ctx.ud300c.get_i32(17) {
                    __label = 500;
                    continue 'dispatch;
                }
                x2 = ctx.ud300c.get_f32(8058 + (((j) - 1)))+((xn*ctx.ud300c.get_f32(897 + (((j) - 1) + ((l2) - 1) * (21))))).powi(2)/(2.0_f32*ctx.ud300c.get_f32(8416)*ctx.ud300c.get_f32(8415));
                x3 = ctx.ud300c.get_f32(2787 + (((j) - 1) + ((l2) - 1) * (21)))-((ctx.ud300c.get_f32(4047 + (((j) - 1) + ((l2) - 1) * (21)))).powi(2)+(ctx.ud300c.get_f32(4677 + (((j) - 1) + ((l2) - 1) * (21)))).powi(2))/(2.0_f32*ctx.ud300c.get_f32(8416)*ctx.ud300c.get_f32(8415));
                if x2 < ctx.ud300c.get_f32(8425) {
                    x2 = ctx.ud300c.get_f32(8425);
                }
                if x3 < ctx.ud300c.get_f32(8425) {
                    x3 = ctx.ud300c.get_f32(8425);
                }
                x1 = x1-ctx.ud300c.get_f32(8016 + (((j) - 1)))*({ let __ca_1 = ctx.ud300c.get_f32(3417 + (((j) - 1) + ((l2) - 1) * (21))); crate::alg4::alg4(ctx, x2, __ca_1) }-{ let __ca_1 = ctx.ud300c.get_f32(3417 + (((j) - 1) + ((l2) - 1) * (21))); crate::alg4::alg4(ctx, x3, __ca_1) });
                __label = 500;
            }
            500 => {
                { let __idx = 3417 + (((j) - 1) + ((ctx.ud300c.get_i32(17)) - 1) * (21)); let __val = crate::alg3::alg3(ctx, x1, x4); ctx.ud300c.set_f32(__idx, __val); }
                j = j + __do_step_105;
                if (__do_step_105 > 0 && j <= __do_end_105) || (__do_step_105 < 0 && j >= __do_end_105) {
                    __label = 1000105;
                    continue 'dispatch;
                }
                __label = 2000105;
            }
            2000105 => {
                __label = 570;
                continue 'dispatch;
            }
            510 => {
                if ctx.ud300c.get_i32(16) == 1 && ctx.ud300c.get_i32(28) == 0 {
                    __label = 530;
                    continue 'dispatch;
                }
                j = 1;
                let __do_end_147 = ctx.ud300c.get_i32(2);
                let __do_step_147 = 1;
                while (__do_step_147 > 0 && j <= __do_end_147) || (__do_step_147 < 0 && j >= __do_end_147) {
                    if ctx.ud300c.get_i32(28) == 0 {
                        { let __idx = 8079 + (((j) - 1)); let __val = ctx.ud300c.get_f32(4047 + (((j) - 1) + ((ctx.ud300c.get_i32(17)) - 1) * (21))); ctx.ud300c.set_f32(__idx, __val); }
                    }
                    x1 = ctx.ud300c.get_f32(2787 + (((j) - 1) + ((ctx.ud300c.get_i32(17)-1) - 1) * (21)))+xn*(ctx.ud300c.get_f32(8079 + (((j) - 1)))*(ctx.ud300c.get_f32(5307 + (((j) - 1) + ((ctx.ud300c.get_i32(17)) - 1) * (21)))+xn*ctx.ud300c.get_f32(897 + (((j) - 1) + ((ctx.ud300c.get_i32(17)) - 1) * (21)))/ctx.ud300c.get_f32(8079 + (((j) - 1))))*ctx.ud300c.get_f32(897 + (((j) - 1) + ((ctx.ud300c.get_i32(17)) - 1) * (21)))-ctx.ud300c.get_f32(7935 + (((j) - 1)))*ctx.ud300c.get_f32(4677 + (((j) - 1) + ((ctx.ud300c.get_i32(17)-1) - 1) * (21))))/(ctx.ud300c.get_f32(8416)*ctx.ud300c.get_f32(8415));
                    if x1 < ctx.ud300c.get_f32(8425) {
                        x1 = ctx.ud300c.get_f32(8425);
                    }
                    x2 = { let __ca_0 = ctx.ud300c.get_f32(2787 + (((j) - 1) + ((l1) - 1) * (21)))+(x1-ctx.ud300c.get_f32(2787 + (((j) - 1) + ((l1) - 1) * (21))))*ctx.ud300c.get_f32(8016 + (((j) - 1))); let __ca_1 = ctx.ud300c.get_f32(3417 + (((j) - 1) + ((l1) - 1) * (21))); crate::alg4::alg4(ctx, __ca_0, __ca_1) };
                    { let __idx = 3417 + (((j) - 1) + ((ctx.ud300c.get_i32(17)) - 1) * (21)); let __val = crate::alg3::alg3(ctx, x2, x1); ctx.ud300c.set_f32(__idx, __val); }
                    j = j + __do_step_147;
                }
                __label = 570;
                continue 'dispatch;
            }
            530 => {
                j = 1;
                let __do_end_155 = ctx.ud300c.get_i32(2);
                let __do_step_155 = 1;
                while (__do_step_155 > 0 && j <= __do_end_155) || (__do_step_155 < 0 && j >= __do_end_155) {
                    { let __idx = 3417 + (((j) - 1) + ((ctx.ud300c.get_i32(17)) - 1) * (21)); let __val = ctx.ud300c.get_f32(3417 + (((j) - 1) + ((l1) - 1) * (21))); ctx.ud300c.set_f32(__idx, __val); }
                    j = j + __do_step_155;
                }
                __label = 570;
                continue 'dispatch;
            }
            550 => {
                j = 1;
                let __do_end_158 = ctx.ud300c.get_i32(2);
                let __do_step_158 = 1;
                while (__do_step_158 > 0 && j <= __do_end_158) || (__do_step_158 < 0 && j >= __do_end_158) {
                    { let __idx = 3417 + (((j) - 1) + ((ctx.ud300c.get_i32(17)) - 1) * (21)); let __val = ctx.ud300c.get_f32(3417 + (((j) - 1) + ((l1) - 1) * (21)))+ctx.ud300c.get_f32(8016 + (((j) - 1))); ctx.ud300c.set_f32(__idx, __val); }
                    j = j + __do_step_158;
                }
                __label = 570;
            }
            570 => {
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
    fn alg07_matches_gfortran_oracle_bit_exact() {
        let mut out = String::new();
        // ---- CASE 1 ----
        {
            let mut ctx = crate::commons::Context::new();
            ctx.ud300c = etch_f77_rt::WordBuf::new(2048);
            ctx.ud300c.set_i32(1, 1);
            ctx.ud300c.set_i32(2, 2);
            ctx.ud300c.set_i32(3, 3);
            ctx.ud300c.set_i32(4, 4);
            ctx.ud300c.set_i32(5, 5);
            ctx.ud300c.set_i32(6, 6);
            ctx.ud300c.set_i32(7, 0);
            ctx.ud300c.set_i32(8, 1);
            ctx.ud300c.set_i32(9, 2);
            ctx.ud300c.set_i32(10, 3);
            ctx.ud300c.set_i32(11, 4);
            ctx.ud300c.set_i32(12, 5);
            ctx.ud300c.set_i32(13, 6);
            ctx.ud300c.set_i32(14, 0);
            ctx.ud300c.set_i32(15, 1);
            ctx.ud300c.set_i32(16, 2);
            alg07(&mut ctx);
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
            ctx.ud300c.set_i32(1, 4);
            ctx.ud300c.set_i32(2, 5);
            ctx.ud300c.set_i32(3, 6);
            ctx.ud300c.set_i32(4, 0);
            ctx.ud300c.set_i32(5, 1);
            ctx.ud300c.set_i32(6, 2);
            ctx.ud300c.set_i32(7, 3);
            ctx.ud300c.set_i32(8, 4);
            ctx.ud300c.set_i32(9, 5);
            ctx.ud300c.set_i32(10, 6);
            ctx.ud300c.set_i32(11, 0);
            ctx.ud300c.set_i32(12, 1);
            ctx.ud300c.set_i32(13, 2);
            ctx.ud300c.set_i32(14, 3);
            ctx.ud300c.set_i32(15, 4);
            ctx.ud300c.set_i32(16, 5);
            alg07(&mut ctx);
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
            ctx.ud300c.set_i32(1, 0);
            ctx.ud300c.set_i32(2, 1);
            ctx.ud300c.set_i32(3, 2);
            ctx.ud300c.set_i32(4, 3);
            ctx.ud300c.set_i32(5, 4);
            ctx.ud300c.set_i32(6, 5);
            ctx.ud300c.set_i32(7, 6);
            ctx.ud300c.set_i32(8, 0);
            ctx.ud300c.set_i32(9, 1);
            ctx.ud300c.set_i32(10, 2);
            ctx.ud300c.set_i32(11, 3);
            ctx.ud300c.set_i32(12, 4);
            ctx.ud300c.set_i32(13, 5);
            ctx.ud300c.set_i32(14, 6);
            ctx.ud300c.set_i32(15, 0);
            ctx.ud300c.set_i32(16, 1);
            alg07(&mut ctx);
            out.push_str(&format!("CASE {:2}\n", 3));
            for w in 1..=2048i32 {
                let v = ctx.ud300c.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  UD300C({:4})={:08X}\n", w, v as u32));
                }
            }
        }
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/alg07.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
