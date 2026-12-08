//! Port of `vendor/nastran95/mis/smcrtr.f` (`SUBROUTINE SMCRTR`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

#[allow(unused_mut, unused_variables, unused_assignments, unused_parens, clippy::all)]
/// Port of Fortran `SUBROUTINE SMCRTR`.
pub fn smcrtr(ctx: &mut crate::commons::Context, zr: &mut [f32], zd: &mut [f64]) {
    let mut istr: i32 = 0i32;
    let mut k: i32 = 0i32;
    let mut num: i32 = 0i32;
    let mut __label: i32 = 0;
    'dispatch: loop {
        match __label {
            0 => {
                match ctx.smcomx.get_i32(33) {
                    1 => { __label = 1000; continue 'dispatch; }
                    2 => { __label = 2000; continue 'dispatch; }
                    3 => { __label = 3000; continue 'dispatch; }
                    4 => { __label = 4000; continue 'dispatch; }
                    _ => {}
                }
                __label = 1000;
            }
            1000 => {
                match ctx.smcomx.get_i32(53) {
                    1 => { __label = 1010; continue 'dispatch; }
                    2 => { __label = 1020; continue 'dispatch; }
                    3 => { __label = 1030; continue 'dispatch; }
                    4 => { __label = 1040; continue 'dispatch; }
                    _ => {}
                }
                __label = 1010;
            }
            1010 => {
                // INPUT IS RS AND DECOMPOSITION TO BE DONE IN RS
                istr = ctx.smcomx.get_i32(56) + ctx.smcomx.get_i32(34);
                num = ctx.smcomx.get_i32(57) - ctx.smcomx.get_i32(34);
                k = 1;
                let __do_end_45 = num;
                let __do_step_45 = 1;
                while (__do_step_45 > 0 && k <= __do_end_45) || (__do_step_45 < 0 && k >= __do_end_45) {
                    zr[etch_f77_rt::f_idx(ctx.smcomx.get_i32(35) + k - 1)] = ctx.zzzzzz.get_f32(1 + (((istr + k - 1) - 1)));
                    k = k + __do_step_45;
                }
                { let __val = ctx.smcomx.get_i32(35) + num; ctx.smcomx.set_i32(35, __val); }
                __label = 7000;
                continue 'dispatch;
            }
            1020 => {
                // INPUT IS RD AND DECOMPOSITION TO BE DONE IN RS
                istr = ctx.smcomx.get_i32(56) + ctx.smcomx.get_i32(34);
                num = ctx.smcomx.get_i32(57) - ctx.smcomx.get_i32(34);
                k = 1;
                let __do_end_56 = num;
                let __do_step_56 = 1;
                while (__do_step_56 > 0 && k <= __do_end_56) || (__do_step_56 < 0 && k >= __do_end_56) {
                    zr[etch_f77_rt::f_idx(ctx.smcomx.get_i32(35) + k - 1)] = (ctx.zzzzzz.get_f64(1 + (((istr + k - 1) - 1)) * 2)) as f32;
                    k = k + __do_step_56;
                }
                { let __val = ctx.smcomx.get_i32(35) + num; ctx.smcomx.set_i32(35, __val); }
                __label = 7000;
                continue 'dispatch;
            }
            1030 => {
                // INPUT IS CS AND DECOMPOSITION TO BE DONE IN RS
                istr = ctx.smcomx.get_i32(56) + ctx.smcomx.get_i32(34)*2;
                num = ctx.smcomx.get_i32(57) - ctx.smcomx.get_i32(34);
                k = 1;
                let __do_end_67 = num;
                let __do_step_67 = 1;
                while (__do_step_67 > 0 && k <= __do_end_67) || (__do_step_67 < 0 && k >= __do_end_67) {
                    zr[etch_f77_rt::f_idx(ctx.smcomx.get_i32(35) + k - 1)] = ctx.zzzzzz.get_f32(1 + (((istr + (k-1)*2) - 1)));
                    k = k + __do_step_67;
                }
                { let __val = ctx.smcomx.get_i32(35) + num; ctx.smcomx.set_i32(35, __val); }
                __label = 7000;
                continue 'dispatch;
            }
            1040 => {
                // INPUT IS CD AND DECOMPOSITION TO BE DONE IN RS
                istr = ctx.smcomx.get_i32(56) + ctx.smcomx.get_i32(34)*2;
                num = ctx.smcomx.get_i32(57) - ctx.smcomx.get_i32(34);
                k = 1;
                let __do_end_78 = num;
                let __do_step_78 = 1;
                while (__do_step_78 > 0 && k <= __do_end_78) || (__do_step_78 < 0 && k >= __do_end_78) {
                    zr[etch_f77_rt::f_idx(ctx.smcomx.get_i32(35) + k - 1)] = (ctx.zzzzzz.get_f64(1 + (((istr + (k-1)*2) - 1)) * 2)) as f32;
                    k = k + __do_step_78;
                }
                { let __val = ctx.smcomx.get_i32(35) + num; ctx.smcomx.set_i32(35, __val); }
                __label = 7000;
                continue 'dispatch;
            }
            2000 => {
                match ctx.smcomx.get_i32(53) {
                    1 => { __label = 2010; continue 'dispatch; }
                    2 => { __label = 2020; continue 'dispatch; }
                    3 => { __label = 2030; continue 'dispatch; }
                    4 => { __label = 2040; continue 'dispatch; }
                    _ => {}
                }
                __label = 2010;
            }
            2010 => {
                // INPUT IS RS AND DECOMPOSITION TO BE DONE IN RD
                istr = ctx.smcomx.get_i32(56) + ctx.smcomx.get_i32(34);
                num = ctx.smcomx.get_i32(57) - ctx.smcomx.get_i32(34);
                k = 1;
                let __do_end_90 = num;
                let __do_step_90 = 1;
                while (__do_step_90 > 0 && k <= __do_end_90) || (__do_step_90 < 0 && k >= __do_end_90) {
                    zd[etch_f77_rt::f_idx(ctx.smcomx.get_i32(36) + k - 1)] = (ctx.zzzzzz.get_f32(1 + (((istr + k - 1) - 1))) as f64);
                    k = k + __do_step_90;
                }
                { let __val = ctx.smcomx.get_i32(35) + 2*num; ctx.smcomx.set_i32(35, __val); }
                { let __val = ctx.smcomx.get_i32(36) + num; ctx.smcomx.set_i32(36, __val); }
                __label = 7000;
                continue 'dispatch;
            }
            2020 => {
                // INPUT IS RD AND DECOMPOSITION TO BE DONE IN RD
                istr = ctx.smcomx.get_i32(56) + ctx.smcomx.get_i32(34);
                num = ctx.smcomx.get_i32(57) - ctx.smcomx.get_i32(34);
                k = 1;
                let __do_end_102 = num;
                let __do_step_102 = 1;
                while (__do_step_102 > 0 && k <= __do_end_102) || (__do_step_102 < 0 && k >= __do_end_102) {
                    zd[etch_f77_rt::f_idx(ctx.smcomx.get_i32(36) + k - 1)] = ctx.zzzzzz.get_f64(1 + (((istr + k - 1) - 1)) * 2);
                    k = k + __do_step_102;
                }
                { let __val = ctx.smcomx.get_i32(36) + num; ctx.smcomx.set_i32(36, __val); }
                { let __val = ctx.smcomx.get_i32(35) + 2*num; ctx.smcomx.set_i32(35, __val); }
                __label = 7000;
                continue 'dispatch;
            }
            2030 => {
                // INPUT IS CS AND DECOMPOSITION TO BE DONE IN RD
                istr = ctx.smcomx.get_i32(56) + ctx.smcomx.get_i32(34)*2;
                num = ctx.smcomx.get_i32(57) - ctx.smcomx.get_i32(34);
                k = 1;
                let __do_end_114 = num;
                let __do_step_114 = 1;
                while (__do_step_114 > 0 && k <= __do_end_114) || (__do_step_114 < 0 && k >= __do_end_114) {
                    zd[etch_f77_rt::f_idx(ctx.smcomx.get_i32(36) + k - 1)] = (ctx.zzzzzz.get_f32(1 + (((istr + (k-1)*2) - 1))) as f64);
                    k = k + __do_step_114;
                }
                { let __val = ctx.smcomx.get_i32(35) + 2*num; ctx.smcomx.set_i32(35, __val); }
                { let __val = ctx.smcomx.get_i32(36) + num; ctx.smcomx.set_i32(36, __val); }
                __label = 7000;
                continue 'dispatch;
            }
            2040 => {
                // INPUT IS CD AND DECOMPOSITION TO BE DONE IN RD
                istr = ctx.smcomx.get_i32(56) + ctx.smcomx.get_i32(34)*2;
                num = ctx.smcomx.get_i32(57) - ctx.smcomx.get_i32(34);
                k = 1;
                let __do_end_126 = num;
                let __do_step_126 = 1;
                while (__do_step_126 > 0 && k <= __do_end_126) || (__do_step_126 < 0 && k >= __do_end_126) {
                    zd[etch_f77_rt::f_idx(ctx.smcomx.get_i32(36) + k - 1)] = ctx.zzzzzz.get_f64(1 + (((istr + (k-1)*2) - 1)) * 2);
                    k = k + __do_step_126;
                }
                { let __val = ctx.smcomx.get_i32(36) + num; ctx.smcomx.set_i32(36, __val); }
                { let __val = ctx.smcomx.get_i32(35) + 2*num; ctx.smcomx.set_i32(35, __val); }
                __label = 7000;
                continue 'dispatch;
            }
            3000 => {
                match ctx.smcomx.get_i32(53) {
                    1 => { __label = 3010; continue 'dispatch; }
                    2 => { __label = 3020; continue 'dispatch; }
                    3 => { __label = 3030; continue 'dispatch; }
                    4 => { __label = 3040; continue 'dispatch; }
                    _ => {}
                }
                __label = 3010;
            }
            3010 => {
                // INPUT IS RS AND DECOMPOSITION TO BE DONE IN CS
                istr = ctx.smcomx.get_i32(56) + ctx.smcomx.get_i32(34);
                num = ctx.smcomx.get_i32(57) - ctx.smcomx.get_i32(34);
                k = 1;
                let __do_end_139 = num;
                let __do_step_139 = 1;
                while (__do_step_139 > 0 && k <= __do_end_139) || (__do_step_139 < 0 && k >= __do_end_139) {
                    zr[etch_f77_rt::f_idx(ctx.smcomx.get_i32(35) + (k-1)*2)] = ctx.zzzzzz.get_f32(1 + (((istr + k - 1) - 1)));
                    zr[etch_f77_rt::f_idx(ctx.smcomx.get_i32(35) + (k-1)*2+1)] = 0.0_f32;
                    k = k + __do_step_139;
                }
                { let __val = ctx.smcomx.get_i32(35) + 2*num; ctx.smcomx.set_i32(35, __val); }
                __label = 7000;
                continue 'dispatch;
            }
            3020 => {
                // INPUT IS RD AND DECOMPOSITION TO BE DONE IN CS
                istr = ctx.smcomx.get_i32(56) + ctx.smcomx.get_i32(34);
                num = ctx.smcomx.get_i32(57) - ctx.smcomx.get_i32(34);
                k = 1;
                let __do_end_151 = num;
                let __do_step_151 = 1;
                while (__do_step_151 > 0 && k <= __do_end_151) || (__do_step_151 < 0 && k >= __do_end_151) {
                    zr[etch_f77_rt::f_idx(ctx.smcomx.get_i32(35) + (k-1)*2)] = (ctx.zzzzzz.get_f64(1 + (((istr + k - 1) - 1)) * 2)) as f32;
                    zr[etch_f77_rt::f_idx(ctx.smcomx.get_i32(35) + (k-1)*2 + 1)] = (0.0e0_f64) as f32;
                    k = k + __do_step_151;
                }
                { let __val = ctx.smcomx.get_i32(35) + 2*num; ctx.smcomx.set_i32(35, __val); }
                __label = 7000;
                continue 'dispatch;
            }
            3030 => {
                // INPUT IS CS AND DECOMPOSITION TO BE DONE IN CS
                istr = ctx.smcomx.get_i32(56) + ctx.smcomx.get_i32(34)*2;
                num = ( ctx.smcomx.get_i32(57) - ctx.smcomx.get_i32(34) ) * 2;
                k = 1;
                let __do_end_163 = num;
                let __do_step_163 = 1;
                while (__do_step_163 > 0 && k <= __do_end_163) || (__do_step_163 < 0 && k >= __do_end_163) {
                    zr[etch_f77_rt::f_idx(ctx.smcomx.get_i32(35) + k - 1)] = ctx.zzzzzz.get_f32(1 + (((istr + k - 1) - 1)));
                    k = k + __do_step_163;
                }
                { let __val = ctx.smcomx.get_i32(35) + num; ctx.smcomx.set_i32(35, __val); }
                __label = 7000;
                continue 'dispatch;
            }
            3040 => {
                // INPUT IS CD AND DECOMPOSITION TO BE DONE IN CS
                istr = ctx.smcomx.get_i32(56) + ctx.smcomx.get_i32(34)*2;
                num = ( ctx.smcomx.get_i32(57) - ctx.smcomx.get_i32(34) ) * 2;
                k = 1;
                let __do_end_174 = num;
                let __do_step_174 = 1;
                while (__do_step_174 > 0 && k <= __do_end_174) || (__do_step_174 < 0 && k >= __do_end_174) {
                    zr[etch_f77_rt::f_idx(ctx.smcomx.get_i32(35) + k - 1)] = (ctx.zzzzzz.get_f64(1 + (((istr + k - 1) - 1)) * 2)) as f32;
                    k = k + __do_step_174;
                }
                { let __val = ctx.smcomx.get_i32(35) + num; ctx.smcomx.set_i32(35, __val); }
                __label = 7000;
                continue 'dispatch;
            }
            4000 => {
                match ctx.smcomx.get_i32(53) {
                    1 => { __label = 4010; continue 'dispatch; }
                    2 => { __label = 4020; continue 'dispatch; }
                    3 => { __label = 4030; continue 'dispatch; }
                    4 => { __label = 4040; continue 'dispatch; }
                    _ => {}
                }
                __label = 4010;
            }
            4010 => {
                // INPUT IS RS AND DECOMPOSITION TO BE DONE IN CD
                istr = ctx.smcomx.get_i32(56) + ctx.smcomx.get_i32(34);
                num = ctx.smcomx.get_i32(57) - ctx.smcomx.get_i32(34);
                k = 1;
                let __do_end_186 = num;
                let __do_step_186 = 1;
                while (__do_step_186 > 0 && k <= __do_end_186) || (__do_step_186 < 0 && k >= __do_end_186) {
                    zd[etch_f77_rt::f_idx(ctx.smcomx.get_i32(36) + (k-1)*2)] = (ctx.zzzzzz.get_f32(1 + (((istr + k - 1) - 1))) as f64);
                    zd[etch_f77_rt::f_idx(ctx.smcomx.get_i32(36) + (k-1)*2+1)] = 0.0_f64;
                    k = k + __do_step_186;
                }
                { let __val = ctx.smcomx.get_i32(35) + 4*num; ctx.smcomx.set_i32(35, __val); }
                { let __val = ctx.smcomx.get_i32(36) + 2*num; ctx.smcomx.set_i32(36, __val); }
                __label = 7000;
                continue 'dispatch;
            }
            4020 => {
                // INPUT IS RD AND DECOMPOSITION TO BE DONE IN CD
                istr = ctx.smcomx.get_i32(56) + ctx.smcomx.get_i32(34);
                num = ctx.smcomx.get_i32(57) - ctx.smcomx.get_i32(34);
                k = 1;
                let __do_end_199 = num;
                let __do_step_199 = 1;
                while (__do_step_199 > 0 && k <= __do_end_199) || (__do_step_199 < 0 && k >= __do_end_199) {
                    zd[etch_f77_rt::f_idx(ctx.smcomx.get_i32(36) + (k-1)*2)] = ctx.zzzzzz.get_f64(1 + (((istr + k - 1) - 1)) * 2);
                    zd[etch_f77_rt::f_idx(ctx.smcomx.get_i32(36) + (k-1)*2 + 1)] = 0.0e0_f64;
                    k = k + __do_step_199;
                }
                { let __val = ctx.smcomx.get_i32(35) + 4*num; ctx.smcomx.set_i32(35, __val); }
                { let __val = ctx.smcomx.get_i32(36) + 2*num; ctx.smcomx.set_i32(36, __val); }
                __label = 7000;
                continue 'dispatch;
            }
            4030 => {
                // INPUT IS CS AND DECOMPOSITION TO BE DONE IN CD
                istr = ctx.smcomx.get_i32(56) + ctx.smcomx.get_i32(34)*2;
                num = ( ctx.smcomx.get_i32(57) - ctx.smcomx.get_i32(34) ) * 2;
                k = 1;
                let __do_end_212 = num;
                let __do_step_212 = 1;
                while (__do_step_212 > 0 && k <= __do_end_212) || (__do_step_212 < 0 && k >= __do_end_212) {
                    zd[etch_f77_rt::f_idx(ctx.smcomx.get_i32(36) + k - 1)] = (ctx.zzzzzz.get_f32(1 + (((istr + k - 1) - 1))) as f64);
                    k = k + __do_step_212;
                }
                { let __val = ctx.smcomx.get_i32(35) + 2*num; ctx.smcomx.set_i32(35, __val); }
                { let __val = ctx.smcomx.get_i32(36) + num; ctx.smcomx.set_i32(36, __val); }
                __label = 7000;
                continue 'dispatch;
            }
            4040 => {
                // INPUT IS CD AND DECOMPOSITION TO BE DONE IN CD
                istr = ctx.smcomx.get_i32(56) + ctx.smcomx.get_i32(34)*2;
                num = ( ctx.smcomx.get_i32(57) - ctx.smcomx.get_i32(34) ) * 2;
                k = 1;
                let __do_end_224 = num;
                let __do_step_224 = 1;
                while (__do_step_224 > 0 && k <= __do_end_224) || (__do_step_224 < 0 && k >= __do_end_224) {
                    zd[etch_f77_rt::f_idx(ctx.smcomx.get_i32(36) + k - 1)] = ctx.zzzzzz.get_f64(1 + (((istr + k - 1) - 1)) * 2);
                    k = k + __do_step_224;
                }
                { let __val = ctx.smcomx.get_i32(35) + 2*num; ctx.smcomx.set_i32(35, __val); }
                { let __val = ctx.smcomx.get_i32(36) + num; ctx.smcomx.set_i32(36, __val); }
                __label = 7000;
                continue 'dispatch;
            }
            7000 => {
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
    fn smcrtr_matches_gfortran_oracle_bit_exact() {
        let mut out = String::new();
        // ---- CASE 1 ----
        {
            let mut ctx = crate::commons::Context::new();
            ctx.sfact = etch_f77_rt::WordBuf::new(2048);
            ctx.sfact.set_i32(1, 2);
            ctx.sfact.set_i32(2, 3);
            ctx.sfact.set_i32(3, 4);
            ctx.sfact.set_i32(4, 1);
            ctx.sfact.set_i32(5, 2);
            ctx.sfact.set_i32(6, 3);
            ctx.sfact.set_i32(7, 4);
            ctx.sfact.set_i32(8, 1);
            ctx.sfact.set_i32(9, 2);
            ctx.sfact.set_i32(10, 3);
            ctx.sfact.set_i32(11, 4);
            ctx.sfact.set_i32(12, 1);
            ctx.sfact.set_i32(13, 2);
            ctx.sfact.set_i32(14, 3);
            ctx.sfact.set_i32(15, 4);
            ctx.sfact.set_i32(16, 1);
            ctx.smcomx = etch_f77_rt::WordBuf::new(2048);
            ctx.smcomx.set_i32(1, 2);
            ctx.smcomx.set_i32(2, 3);
            ctx.smcomx.set_i32(3, 4);
            ctx.smcomx.set_i32(4, 1);
            ctx.smcomx.set_i32(5, 2);
            ctx.smcomx.set_i32(6, 3);
            ctx.smcomx.set_i32(7, 4);
            ctx.smcomx.set_i32(8, 1);
            ctx.smcomx.set_i32(9, 2);
            ctx.smcomx.set_i32(10, 3);
            ctx.smcomx.set_i32(11, 4);
            ctx.smcomx.set_i32(12, 1);
            ctx.smcomx.set_i32(13, 2);
            ctx.smcomx.set_i32(14, 3);
            ctx.smcomx.set_i32(15, 4);
            ctx.smcomx.set_i32(16, 1);
            ctx.smcomy = etch_f77_rt::WordBuf::new(2048);
            ctx.smcomy.set_i32(1, 2);
            ctx.smcomy.set_i32(2, 3);
            ctx.smcomy.set_i32(3, 4);
            ctx.smcomy.set_i32(4, 1);
            ctx.smcomy.set_i32(5, 2);
            ctx.smcomy.set_i32(6, 3);
            ctx.smcomy.set_i32(7, 4);
            ctx.smcomy.set_i32(8, 1);
            ctx.smcomy.set_i32(9, 2);
            ctx.smcomy.set_i32(10, 3);
            ctx.smcomy.set_i32(11, 4);
            ctx.smcomy.set_i32(12, 1);
            ctx.smcomy.set_i32(13, 2);
            ctx.smcomy.set_i32(14, 3);
            ctx.smcomy.set_i32(15, 4);
            ctx.smcomy.set_i32(16, 1);
            ctx.sturmx = etch_f77_rt::WordBuf::new(2048);
            ctx.sturmx.set_i32(1, 2);
            ctx.sturmx.set_i32(2, 3);
            ctx.sturmx.set_i32(3, 4);
            ctx.sturmx.set_i32(4, 1);
            ctx.sturmx.set_i32(5, 2);
            ctx.sturmx.set_i32(6, 3);
            ctx.sturmx.set_i32(7, 4);
            ctx.sturmx.set_i32(8, 1);
            ctx.sturmx.set_i32(9, 2);
            ctx.sturmx.set_i32(10, 3);
            ctx.sturmx.set_i32(11, 4);
            ctx.sturmx.set_i32(12, 1);
            ctx.sturmx.set_i32(13, 2);
            ctx.sturmx.set_i32(14, 3);
            ctx.sturmx.set_i32(15, 4);
            ctx.sturmx.set_i32(16, 1);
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
            ctx.zzzzzz = etch_f77_rt::WordBuf::new(2048);
            let mut a_zr: Vec<f32> = vec![0.0f32; 2048];
            a_zr[0] = -1.500000_f32;
            a_zr[1] = -2.750000_f32;
            a_zr[2] = -1.750000_f32;
            a_zr[3] = 1.500000_f32;
            a_zr[4] = -2.000000_f32;
            a_zr[5] = 3.250000_f32;
            a_zr[6] = -0.250000_f32;
            a_zr[7] = 0.750000_f32;
            a_zr[8] = -2.250000_f32;
            a_zr[9] = -3.250000_f32;
            a_zr[10] = -3.500000_f32;
            a_zr[11] = 1.500000_f32;
            a_zr[12] = -0.500000_f32;
            a_zr[13] = 3.750000_f32;
            a_zr[14] = 1.750000_f32;
            a_zr[15] = -2.000000_f32;
            a_zr[16] = -0.500000_f32;
            a_zr[17] = -2.500000_f32;
            a_zr[18] = 2.250000_f32;
            a_zr[19] = -1.000000_f32;
            a_zr[20] = -3.750000_f32;
            a_zr[21] = -3.000000_f32;
            a_zr[22] = -3.750000_f32;
            a_zr[23] = 1.500000_f32;
            a_zr[24] = -1.500000_f32;
            a_zr[25] = 1.250000_f32;
            a_zr[26] = -1.250000_f32;
            a_zr[27] = 3.750000_f32;
            a_zr[28] = -3.750000_f32;
            a_zr[29] = -0.250000_f32;
            a_zr[30] = 1.750000_f32;
            a_zr[31] = 2.250000_f32;
            let mut a_zd: Vec<f64> = vec![0.0f64; 2048];
            a_zd[0] = -0.750000_f64;
            a_zd[1] = -3.000000_f64;
            a_zd[2] = -3.000000_f64;
            a_zd[3] = 2.500000_f64;
            a_zd[4] = 0.250000_f64;
            a_zd[5] = 3.500000_f64;
            a_zd[6] = -2.750000_f64;
            a_zd[7] = 3.000000_f64;
            a_zd[8] = 3.000000_f64;
            a_zd[9] = -3.750000_f64;
            a_zd[10] = -1.250000_f64;
            a_zd[11] = 1.000000_f64;
            a_zd[12] = 2.250000_f64;
            a_zd[13] = 0.250000_f64;
            a_zd[14] = 0.750000_f64;
            a_zd[15] = 3.750000_f64;
            a_zd[16] = 1.000000_f64;
            a_zd[17] = -3.500000_f64;
            a_zd[18] = 0.500000_f64;
            a_zd[19] = 3.000000_f64;
            a_zd[20] = 1.000000_f64;
            a_zd[21] = 0.750000_f64;
            a_zd[22] = 0.750000_f64;
            a_zd[23] = 0.750000_f64;
            a_zd[24] = -2.500000_f64;
            a_zd[25] = -3.000000_f64;
            a_zd[26] = -0.250000_f64;
            a_zd[27] = 2.250000_f64;
            a_zd[28] = 2.000000_f64;
            a_zd[29] = -3.500000_f64;
            a_zd[30] = -2.000000_f64;
            a_zd[31] = 2.250000_f64;
            smcrtr(&mut ctx, &mut a_zr, &mut a_zd);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 1));
            for (idx0, &val) in a_zr.iter().enumerate() {
                if val == 0.0_f32 { continue; }
                out.push_str(&format!("      ZR({:4})={:08X}\n", idx0 + 1, val.to_bits()));
            }
            for (idx0, &val) in a_zd.iter().enumerate() {
                if val == 0.0_f64 { continue; }
                out.push_str(&format!("      ZD({:4})={:016X}\n", idx0 + 1, val.to_bits()));
            }
            for w in 1..=2048i32 {
                let v = ctx.sfact.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("   SFACT({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.smcomx.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  SMCOMX({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.smcomy.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  SMCOMY({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.sturmx.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  STURMX({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.system.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  SYSTEM({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.zzzzzz.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  ZZZZZZ({:4})={:08X}\n", w, v as u32));
                }
            }
        }
        // ---- CASE 2 ----
        {
            let mut ctx = crate::commons::Context::new();
            ctx.sfact = etch_f77_rt::WordBuf::new(2048);
            ctx.sfact.set_i32(1, 1);
            ctx.sfact.set_i32(2, 2);
            ctx.sfact.set_i32(3, 3);
            ctx.sfact.set_i32(4, 4);
            ctx.sfact.set_i32(5, 1);
            ctx.sfact.set_i32(6, 2);
            ctx.sfact.set_i32(7, 3);
            ctx.sfact.set_i32(8, 4);
            ctx.sfact.set_i32(9, 1);
            ctx.sfact.set_i32(10, 2);
            ctx.sfact.set_i32(11, 3);
            ctx.sfact.set_i32(12, 4);
            ctx.sfact.set_i32(13, 1);
            ctx.sfact.set_i32(14, 2);
            ctx.sfact.set_i32(15, 3);
            ctx.sfact.set_i32(16, 4);
            ctx.smcomx = etch_f77_rt::WordBuf::new(2048);
            ctx.smcomx.set_i32(1, 1);
            ctx.smcomx.set_i32(2, 2);
            ctx.smcomx.set_i32(3, 3);
            ctx.smcomx.set_i32(4, 4);
            ctx.smcomx.set_i32(5, 1);
            ctx.smcomx.set_i32(6, 2);
            ctx.smcomx.set_i32(7, 3);
            ctx.smcomx.set_i32(8, 4);
            ctx.smcomx.set_i32(9, 1);
            ctx.smcomx.set_i32(10, 2);
            ctx.smcomx.set_i32(11, 3);
            ctx.smcomx.set_i32(12, 4);
            ctx.smcomx.set_i32(13, 1);
            ctx.smcomx.set_i32(14, 2);
            ctx.smcomx.set_i32(15, 3);
            ctx.smcomx.set_i32(16, 4);
            ctx.smcomy = etch_f77_rt::WordBuf::new(2048);
            ctx.smcomy.set_i32(1, 1);
            ctx.smcomy.set_i32(2, 2);
            ctx.smcomy.set_i32(3, 3);
            ctx.smcomy.set_i32(4, 4);
            ctx.smcomy.set_i32(5, 1);
            ctx.smcomy.set_i32(6, 2);
            ctx.smcomy.set_i32(7, 3);
            ctx.smcomy.set_i32(8, 4);
            ctx.smcomy.set_i32(9, 1);
            ctx.smcomy.set_i32(10, 2);
            ctx.smcomy.set_i32(11, 3);
            ctx.smcomy.set_i32(12, 4);
            ctx.smcomy.set_i32(13, 1);
            ctx.smcomy.set_i32(14, 2);
            ctx.smcomy.set_i32(15, 3);
            ctx.smcomy.set_i32(16, 4);
            ctx.sturmx = etch_f77_rt::WordBuf::new(2048);
            ctx.sturmx.set_i32(1, 1);
            ctx.sturmx.set_i32(2, 2);
            ctx.sturmx.set_i32(3, 3);
            ctx.sturmx.set_i32(4, 4);
            ctx.sturmx.set_i32(5, 1);
            ctx.sturmx.set_i32(6, 2);
            ctx.sturmx.set_i32(7, 3);
            ctx.sturmx.set_i32(8, 4);
            ctx.sturmx.set_i32(9, 1);
            ctx.sturmx.set_i32(10, 2);
            ctx.sturmx.set_i32(11, 3);
            ctx.sturmx.set_i32(12, 4);
            ctx.sturmx.set_i32(13, 1);
            ctx.sturmx.set_i32(14, 2);
            ctx.sturmx.set_i32(15, 3);
            ctx.sturmx.set_i32(16, 4);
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
            ctx.zzzzzz = etch_f77_rt::WordBuf::new(2048);
            let mut a_zr: Vec<f32> = vec![0.0f32; 2048];
            a_zr[0] = 0.000000_f32;
            a_zr[1] = 0.000000_f32;
            a_zr[2] = 0.000000_f32;
            a_zr[3] = 1.000000_f32;
            a_zr[4] = 0.250000_f32;
            a_zr[5] = 0.750000_f32;
            a_zr[6] = 3.000000_f32;
            a_zr[7] = -1.750000_f32;
            a_zr[8] = 1.250000_f32;
            a_zr[9] = -3.000000_f32;
            a_zr[10] = 1.750000_f32;
            a_zr[11] = 2.250000_f32;
            a_zr[12] = 1.000000_f32;
            a_zr[13] = 1.250000_f32;
            a_zr[14] = 0.500000_f32;
            a_zr[15] = -2.000000_f32;
            a_zr[16] = 0.750000_f32;
            a_zr[17] = 0.750000_f32;
            a_zr[18] = -0.750000_f32;
            a_zr[19] = -3.750000_f32;
            a_zr[20] = 2.750000_f32;
            a_zr[21] = -1.750000_f32;
            a_zr[22] = -2.500000_f32;
            a_zr[23] = -2.000000_f32;
            a_zr[24] = 1.000000_f32;
            a_zr[25] = -2.750000_f32;
            a_zr[26] = 1.750000_f32;
            a_zr[27] = -1.500000_f32;
            a_zr[28] = 1.000000_f32;
            a_zr[29] = 1.750000_f32;
            a_zr[30] = 0.000000_f32;
            a_zr[31] = -0.500000_f32;
            let mut a_zd: Vec<f64> = vec![0.0f64; 2048];
            a_zd[0] = 0.000000_f64;
            a_zd[1] = 0.000000_f64;
            a_zd[2] = 0.000000_f64;
            a_zd[3] = 0.250000_f64;
            a_zd[4] = 1.750000_f64;
            a_zd[5] = -2.250000_f64;
            a_zd[6] = -0.500000_f64;
            a_zd[7] = -3.500000_f64;
            a_zd[8] = 1.250000_f64;
            a_zd[9] = -1.000000_f64;
            a_zd[10] = 1.500000_f64;
            a_zd[11] = 2.500000_f64;
            a_zd[12] = -3.250000_f64;
            a_zd[13] = 0.750000_f64;
            a_zd[14] = 3.750000_f64;
            a_zd[15] = 2.000000_f64;
            a_zd[16] = 0.250000_f64;
            a_zd[17] = 0.250000_f64;
            a_zd[18] = -1.000000_f64;
            a_zd[19] = -3.250000_f64;
            a_zd[20] = 1.250000_f64;
            a_zd[21] = 0.250000_f64;
            a_zd[22] = 1.750000_f64;
            a_zd[23] = 0.500000_f64;
            a_zd[24] = 3.000000_f64;
            a_zd[25] = -3.250000_f64;
            a_zd[26] = -1.000000_f64;
            a_zd[27] = -3.000000_f64;
            a_zd[28] = -0.750000_f64;
            a_zd[29] = -2.000000_f64;
            a_zd[30] = 1.250000_f64;
            a_zd[31] = 0.250000_f64;
            smcrtr(&mut ctx, &mut a_zr, &mut a_zd);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 2));
            for (idx0, &val) in a_zr.iter().enumerate() {
                if val == 0.0_f32 { continue; }
                out.push_str(&format!("      ZR({:4})={:08X}\n", idx0 + 1, val.to_bits()));
            }
            for (idx0, &val) in a_zd.iter().enumerate() {
                if val == 0.0_f64 { continue; }
                out.push_str(&format!("      ZD({:4})={:016X}\n", idx0 + 1, val.to_bits()));
            }
            for w in 1..=2048i32 {
                let v = ctx.sfact.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("   SFACT({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.smcomx.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  SMCOMX({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.smcomy.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  SMCOMY({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.sturmx.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  STURMX({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.system.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  SYSTEM({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.zzzzzz.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  ZZZZZZ({:4})={:08X}\n", w, v as u32));
                }
            }
        }
        // ---- CASE 3 ----
        {
            let mut ctx = crate::commons::Context::new();
            ctx.sfact = etch_f77_rt::WordBuf::new(2048);
            ctx.sfact.set_i32(1, 4);
            ctx.sfact.set_i32(2, 1);
            ctx.sfact.set_i32(3, 2);
            ctx.sfact.set_i32(4, 3);
            ctx.sfact.set_i32(5, 4);
            ctx.sfact.set_i32(6, 1);
            ctx.sfact.set_i32(7, 2);
            ctx.sfact.set_i32(8, 3);
            ctx.sfact.set_i32(9, 4);
            ctx.sfact.set_i32(10, 1);
            ctx.sfact.set_i32(11, 2);
            ctx.sfact.set_i32(12, 3);
            ctx.sfact.set_i32(13, 4);
            ctx.sfact.set_i32(14, 1);
            ctx.sfact.set_i32(15, 2);
            ctx.sfact.set_i32(16, 3);
            ctx.smcomx = etch_f77_rt::WordBuf::new(2048);
            ctx.smcomx.set_i32(1, 4);
            ctx.smcomx.set_i32(2, 1);
            ctx.smcomx.set_i32(3, 2);
            ctx.smcomx.set_i32(4, 3);
            ctx.smcomx.set_i32(5, 4);
            ctx.smcomx.set_i32(6, 1);
            ctx.smcomx.set_i32(7, 2);
            ctx.smcomx.set_i32(8, 3);
            ctx.smcomx.set_i32(9, 4);
            ctx.smcomx.set_i32(10, 1);
            ctx.smcomx.set_i32(11, 2);
            ctx.smcomx.set_i32(12, 3);
            ctx.smcomx.set_i32(13, 4);
            ctx.smcomx.set_i32(14, 1);
            ctx.smcomx.set_i32(15, 2);
            ctx.smcomx.set_i32(16, 3);
            ctx.smcomy = etch_f77_rt::WordBuf::new(2048);
            ctx.smcomy.set_i32(1, 4);
            ctx.smcomy.set_i32(2, 1);
            ctx.smcomy.set_i32(3, 2);
            ctx.smcomy.set_i32(4, 3);
            ctx.smcomy.set_i32(5, 4);
            ctx.smcomy.set_i32(6, 1);
            ctx.smcomy.set_i32(7, 2);
            ctx.smcomy.set_i32(8, 3);
            ctx.smcomy.set_i32(9, 4);
            ctx.smcomy.set_i32(10, 1);
            ctx.smcomy.set_i32(11, 2);
            ctx.smcomy.set_i32(12, 3);
            ctx.smcomy.set_i32(13, 4);
            ctx.smcomy.set_i32(14, 1);
            ctx.smcomy.set_i32(15, 2);
            ctx.smcomy.set_i32(16, 3);
            ctx.sturmx = etch_f77_rt::WordBuf::new(2048);
            ctx.sturmx.set_i32(1, 4);
            ctx.sturmx.set_i32(2, 1);
            ctx.sturmx.set_i32(3, 2);
            ctx.sturmx.set_i32(4, 3);
            ctx.sturmx.set_i32(5, 4);
            ctx.sturmx.set_i32(6, 1);
            ctx.sturmx.set_i32(7, 2);
            ctx.sturmx.set_i32(8, 3);
            ctx.sturmx.set_i32(9, 4);
            ctx.sturmx.set_i32(10, 1);
            ctx.sturmx.set_i32(11, 2);
            ctx.sturmx.set_i32(12, 3);
            ctx.sturmx.set_i32(13, 4);
            ctx.sturmx.set_i32(14, 1);
            ctx.sturmx.set_i32(15, 2);
            ctx.sturmx.set_i32(16, 3);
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
            ctx.zzzzzz = etch_f77_rt::WordBuf::new(2048);
            let mut a_zr: Vec<f32> = vec![0.0f32; 2048];
            a_zr[0] = 3.250000_f32;
            a_zr[1] = 2.250000_f32;
            a_zr[2] = -0.750000_f32;
            a_zr[3] = 3.000000_f32;
            a_zr[4] = 3.750000_f32;
            a_zr[5] = -1.500000_f32;
            a_zr[6] = -3.750000_f32;
            a_zr[7] = 1.250000_f32;
            a_zr[8] = 1.500000_f32;
            a_zr[9] = 1.000000_f32;
            a_zr[10] = -3.000000_f32;
            a_zr[11] = 3.500000_f32;
            a_zr[12] = -1.250000_f32;
            a_zr[13] = -3.250000_f32;
            a_zr[14] = -1.000000_f32;
            a_zr[15] = 0.250000_f32;
            a_zr[16] = -3.250000_f32;
            a_zr[17] = 2.000000_f32;
            a_zr[18] = 2.000000_f32;
            a_zr[19] = 1.500000_f32;
            a_zr[20] = -2.000000_f32;
            a_zr[21] = -2.250000_f32;
            a_zr[22] = 0.250000_f32;
            a_zr[23] = -2.250000_f32;
            a_zr[24] = -0.250000_f32;
            a_zr[25] = 3.250000_f32;
            a_zr[26] = 1.750000_f32;
            a_zr[27] = -3.500000_f32;
            a_zr[28] = 0.750000_f32;
            a_zr[29] = -3.250000_f32;
            a_zr[30] = 3.250000_f32;
            a_zr[31] = 1.250000_f32;
            let mut a_zd: Vec<f64> = vec![0.0f64; 2048];
            a_zd[0] = 1.750000_f64;
            a_zd[1] = 1.500000_f64;
            a_zd[2] = 3.750000_f64;
            a_zd[3] = 0.750000_f64;
            a_zd[4] = 3.500000_f64;
            a_zd[5] = -0.250000_f64;
            a_zd[6] = -1.250000_f64;
            a_zd[7] = 1.000000_f64;
            a_zd[8] = 3.750000_f64;
            a_zd[9] = -1.000000_f64;
            a_zd[10] = 2.250000_f64;
            a_zd[11] = 0.750000_f64;
            a_zd[12] = 3.000000_f64;
            a_zd[13] = -1.250000_f64;
            a_zd[14] = 0.750000_f64;
            a_zd[15] = -0.750000_f64;
            a_zd[16] = -3.250000_f64;
            a_zd[17] = -2.250000_f64;
            a_zd[18] = 0.500000_f64;
            a_zd[19] = -1.500000_f64;
            a_zd[20] = 3.000000_f64;
            a_zd[21] = -1.250000_f64;
            a_zd[22] = 3.250000_f64;
            a_zd[23] = 3.250000_f64;
            a_zd[24] = -3.000000_f64;
            a_zd[25] = 1.500000_f64;
            a_zd[26] = 3.750000_f64;
            a_zd[27] = 2.000000_f64;
            a_zd[28] = -3.500000_f64;
            a_zd[29] = 3.000000_f64;
            a_zd[30] = 1.000000_f64;
            a_zd[31] = 1.750000_f64;
            smcrtr(&mut ctx, &mut a_zr, &mut a_zd);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 3));
            for (idx0, &val) in a_zr.iter().enumerate() {
                if val == 0.0_f32 { continue; }
                out.push_str(&format!("      ZR({:4})={:08X}\n", idx0 + 1, val.to_bits()));
            }
            for (idx0, &val) in a_zd.iter().enumerate() {
                if val == 0.0_f64 { continue; }
                out.push_str(&format!("      ZD({:4})={:016X}\n", idx0 + 1, val.to_bits()));
            }
            for w in 1..=2048i32 {
                let v = ctx.sfact.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("   SFACT({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.smcomx.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  SMCOMX({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.smcomy.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  SMCOMY({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.sturmx.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  STURMX({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.system.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  SYSTEM({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.zzzzzz.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  ZZZZZZ({:4})={:08X}\n", w, v as u32));
                }
            }
        }
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/smcrtr.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
