//! Port of `vendor/nastran95/mds/dsupkc.f` (`SUBROUTINE DSUPKC`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

#[allow(unused_mut, unused_variables, unused_assignments, unused_parens, clippy::all)]
/// Port of Fortran `SUBROUTINE DSUPKC`.
pub fn dsupkc(ctx: &mut crate::commons::Context, itin: i32, itout: i32, a: &[f32], b: &mut [f32]) {
    let mut __eq_0 = etch_f77_rt::WordBuf::new(16);
    let mut __eq_1 = etch_f77_rt::WordBuf::new(16);
    let mut itout2: i32 = 0i32;
    let mut iwrd1: i32 = 0i32;
    let mut iwrd2: i32 = 0i32;
    let mut k: i32 = 0i32;
    let mut nwords: [i32; 4] = [1i32, 2i32, 2i32, 4i32];
    let mut ssign: f32 = 0.0f32;
    let mut __label: i32 = 0;
    'dispatch: loop {
        match __label {
            0 => {
                iwrd1 = nwords[etch_f77_rt::f_idx(itin)];
                if itin != itout {
                    __label = 20;
                    continue 'dispatch;
                }
                k = 1;
                let __do_end_13 = iwrd1;
                let __do_step_13 = 1;
                while (__do_step_13 > 0 && k <= __do_end_13) || (__do_step_13 < 0 && k >= __do_end_13) {
                    b[etch_f77_rt::f_idx(k)] = a[etch_f77_rt::f_idx(k)];
                    k = k + __do_step_13;
                }
                __label = 7777;
                continue 'dispatch;
            }
            20 => {
                if itout > 64 {
                    __label = 30;
                    continue 'dispatch;
                }
                itout2 = itout;
                iwrd2 = nwords[etch_f77_rt::f_idx(itout)];
                ssign = 1.0_f32;
                __label = 40;
                continue 'dispatch;
            }
            30 => {
                itout2 = itout - 64;
                iwrd2 = nwords[etch_f77_rt::f_idx(itout2)];
                ssign = -1.0_f32;
                __label = 40;
            }
            40 => {
                k = 1;
                let __do_end_26 = iwrd1;
                let __do_step_26 = 1;
                while (__do_step_26 > 0 && k <= __do_end_26) || (__do_step_26 < 0 && k >= __do_end_26) {
                    __eq_0.set_f32(1 + (((k) - 1)), a[etch_f77_rt::f_idx(k)]);
                    k = k + __do_step_26;
                }
                match itin {
                    1 => { __label = 1000; continue 'dispatch; }
                    2 => { __label = 2000; continue 'dispatch; }
                    3 => { __label = 3000; continue 'dispatch; }
                    4 => { __label = 4000; continue 'dispatch; }
                    _ => {}
                }
                __label = 1000;
            }
            1000 => {
                match itout2 {
                    1 => { __label = 1100; continue 'dispatch; }
                    2 => { __label = 1200; continue 'dispatch; }
                    3 => { __label = 1300; continue 'dispatch; }
                    4 => { __label = 1400; continue 'dispatch; }
                    _ => {}
                }
                __label = 1100;
            }
            1100 => {
                __eq_1.set_f32(1, ssign * __eq_0.get_f32(1));
                __label = 7000;
                continue 'dispatch;
            }
            1200 => {
                __eq_1.set_f64(1, (ssign as f64) * (__eq_0.get_f32(1) as f64));
                __label = 7000;
                continue 'dispatch;
            }
            1300 => {
                __eq_1.set_f32(1 + (((1) - 1)), ssign * __eq_0.get_f32(1));
                __eq_1.set_f32(1 + (((2) - 1)), 0.0_f32);
                __label = 7000;
                continue 'dispatch;
            }
            1400 => {
                __eq_1.set_f64(1, (ssign as f64) * (__eq_0.get_f32(1) as f64));
                __eq_1.set_f64(3, 0.0_f64);
                __label = 7000;
                continue 'dispatch;
            }
            2000 => {
                match itout2 {
                    1 => { __label = 2100; continue 'dispatch; }
                    2 => { __label = 2200; continue 'dispatch; }
                    3 => { __label = 2300; continue 'dispatch; }
                    4 => { __label = 2400; continue 'dispatch; }
                    _ => {}
                }
                __label = 2100;
            }
            2100 => {
                __eq_1.set_f32(1, ((ssign as f64) * __eq_0.get_f64(1)) as f32);
                __label = 7000;
                continue 'dispatch;
            }
            2200 => {
                __eq_1.set_f64(1, (ssign as f64) * __eq_0.get_f64(1));
                __label = 7000;
                continue 'dispatch;
            }
            2300 => {
                __eq_1.set_f32(1 + (((1) - 1)), ((ssign as f64) * __eq_0.get_f64(1)) as f32);
                __eq_1.set_f32(1 + (((2) - 1)), 0.0_f32);
                __label = 7000;
                continue 'dispatch;
            }
            2400 => {
                __eq_1.set_f64(1, (ssign as f64) * __eq_0.get_f64(1));
                __eq_1.set_f64(3, 0.0_f64);
                __label = 7000;
                continue 'dispatch;
            }
            3000 => {
                match itout2 {
                    1 => { __label = 3100; continue 'dispatch; }
                    2 => { __label = 3200; continue 'dispatch; }
                    3 => { __label = 3300; continue 'dispatch; }
                    4 => { __label = 3400; continue 'dispatch; }
                    _ => {}
                }
                __label = 3100;
            }
            3100 => {
                __eq_1.set_f32(1, ssign * __eq_0.get_f32(1 + (((1) - 1))));
                __label = 7000;
                continue 'dispatch;
            }
            3200 => {
                __eq_1.set_f64(1, (ssign as f64) * (__eq_0.get_f32(1 + (((1) - 1))) as f64));
                __label = 7000;
                continue 'dispatch;
            }
            3300 => {
                __eq_1.set_f32(1 + (((1) - 1)), ssign * __eq_0.get_f32(1 + (((1) - 1))));
                __eq_1.set_f32(1 + (((2) - 1)), ssign * __eq_0.get_f32(1 + (((2) - 1))));
                __label = 7000;
                continue 'dispatch;
            }
            3400 => {
                __eq_1.set_f64(1, (ssign as f64) * (__eq_0.get_f32(1 + (((1) - 1))) as f64));
                __eq_1.set_f64(3, (ssign as f64) * (__eq_0.get_f32(1 + (((2) - 1))) as f64));
                __label = 7000;
                continue 'dispatch;
            }
            4000 => {
                match itout2 {
                    1 => { __label = 4100; continue 'dispatch; }
                    2 => { __label = 4200; continue 'dispatch; }
                    3 => { __label = 4300; continue 'dispatch; }
                    4 => { __label = 4400; continue 'dispatch; }
                    _ => {}
                }
                __label = 4100;
            }
            4100 => {
                __eq_1.set_f32(1, ((ssign as f64) * __eq_0.get_f64(1)) as f32);
                __label = 7000;
                continue 'dispatch;
            }
            4200 => {
                __eq_1.set_f64(1, (ssign as f64) * __eq_0.get_f64(1));
                __label = 7000;
                continue 'dispatch;
            }
            4300 => {
                __eq_1.set_f32(1 + (((1) - 1)), ((ssign as f64) * __eq_0.get_f64(1)) as f32);
                __eq_1.set_f32(1 + (((2) - 1)), ((ssign as f64) * __eq_0.get_f64(3)) as f32);
                __label = 7000;
                continue 'dispatch;
            }
            4400 => {
                __eq_1.set_f64(1, (ssign as f64) * __eq_0.get_f64(1));
                __eq_1.set_f64(3, (ssign as f64) * __eq_0.get_f64(3));
                __label = 7000;
                continue 'dispatch;
            }
            7000 => {
                k = 1;
                let __do_end_75 = iwrd2;
                let __do_step_75 = 1;
                while (__do_step_75 > 0 && k <= __do_end_75) || (__do_step_75 < 0 && k >= __do_end_75) {
                    b[etch_f77_rt::f_idx(k)] = __eq_1.get_f32(1 + (((k) - 1)));
                    k = k + __do_step_75;
                }
                __label = 7777;
            }
            7777 => {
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
    fn dsupkc_matches_gfortran_oracle_bit_exact() {
        let mut out = String::new();
        // ---- CASE 1 ----
        {
            let mut ctx = crate::commons::Context::new();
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
            let mut a_itin: i32 = 1i32;
            let mut a_itout: i32 = 1i32;
            let mut a_a: Vec<f32> = vec![0.0f32; 2048];
            a_a[0] = -2.500000_f32;
            a_a[1] = -0.750000_f32;
            a_a[2] = 3.500000_f32;
            a_a[3] = -0.500000_f32;
            a_a[4] = 3.250000_f32;
            a_a[5] = 1.250000_f32;
            a_a[6] = 1.250000_f32;
            a_a[7] = -2.500000_f32;
            a_a[8] = -3.500000_f32;
            a_a[9] = 1.250000_f32;
            a_a[10] = 1.750000_f32;
            a_a[11] = 3.500000_f32;
            a_a[12] = 1.250000_f32;
            a_a[13] = 2.750000_f32;
            a_a[14] = 0.250000_f32;
            a_a[15] = 0.250000_f32;
            a_a[16] = -0.750000_f32;
            a_a[17] = -2.250000_f32;
            a_a[18] = -3.000000_f32;
            a_a[19] = -1.250000_f32;
            a_a[20] = 1.750000_f32;
            a_a[21] = -1.250000_f32;
            a_a[22] = 2.250000_f32;
            a_a[23] = 0.500000_f32;
            a_a[24] = 2.000000_f32;
            a_a[25] = 2.500000_f32;
            a_a[26] = -3.500000_f32;
            a_a[27] = 0.250000_f32;
            a_a[28] = -0.500000_f32;
            a_a[29] = 3.000000_f32;
            a_a[30] = -3.500000_f32;
            a_a[31] = 0.250000_f32;
            let mut a_b: Vec<f32> = vec![0.0f32; 2048];
            a_b[0] = 1.750000_f32;
            a_b[1] = 0.250000_f32;
            a_b[2] = 2.000000_f32;
            a_b[3] = -3.250000_f32;
            a_b[4] = -3.500000_f32;
            a_b[5] = 1.500000_f32;
            a_b[6] = -1.750000_f32;
            a_b[7] = -3.500000_f32;
            a_b[8] = -2.500000_f32;
            a_b[9] = 0.250000_f32;
            a_b[10] = -2.500000_f32;
            a_b[11] = -3.000000_f32;
            a_b[12] = 3.500000_f32;
            a_b[13] = 1.000000_f32;
            a_b[14] = 2.000000_f32;
            a_b[15] = -3.500000_f32;
            a_b[16] = 2.000000_f32;
            a_b[17] = 3.250000_f32;
            a_b[18] = 0.750000_f32;
            a_b[19] = -1.250000_f32;
            a_b[20] = 2.500000_f32;
            a_b[21] = -3.000000_f32;
            a_b[22] = -2.500000_f32;
            a_b[23] = 0.250000_f32;
            a_b[24] = 3.750000_f32;
            a_b[25] = 1.750000_f32;
            a_b[26] = 0.250000_f32;
            a_b[27] = 0.750000_f32;
            a_b[28] = 3.250000_f32;
            a_b[29] = 1.000000_f32;
            a_b[30] = -2.000000_f32;
            a_b[31] = -1.250000_f32;
            dsupkc(&mut ctx, a_itin, a_itout, &a_a, &mut a_b);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 1));
            for (idx0, &val) in a_b.iter().enumerate() {
                if val == 0.0_f32 { continue; }
                out.push_str(&format!("       B({:4})={:08X}\n", idx0 + 1, val.to_bits()));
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
            let mut a_itin: i32 = 1i32;
            let mut a_itout: i32 = 1i32;
            let mut a_a: Vec<f32> = vec![0.0f32; 2048];
            a_a[0] = 0.000000_f32;
            a_a[1] = 0.000000_f32;
            a_a[2] = 0.000000_f32;
            a_a[3] = -2.000000_f32;
            a_a[4] = 1.000000_f32;
            a_a[5] = -1.000000_f32;
            a_a[6] = 2.250000_f32;
            a_a[7] = 1.250000_f32;
            a_a[8] = 0.500000_f32;
            a_a[9] = 3.000000_f32;
            a_a[10] = -3.500000_f32;
            a_a[11] = -3.750000_f32;
            a_a[12] = -2.000000_f32;
            a_a[13] = -3.250000_f32;
            a_a[14] = -0.750000_f32;
            a_a[15] = 1.000000_f32;
            a_a[16] = 0.250000_f32;
            a_a[17] = -2.000000_f32;
            a_a[18] = -3.000000_f32;
            a_a[19] = 0.000000_f32;
            a_a[20] = 2.250000_f32;
            a_a[21] = -3.500000_f32;
            a_a[22] = -1.500000_f32;
            a_a[23] = -0.500000_f32;
            a_a[24] = 3.250000_f32;
            a_a[25] = -2.000000_f32;
            a_a[26] = -3.250000_f32;
            a_a[27] = 1.000000_f32;
            a_a[28] = 2.500000_f32;
            a_a[29] = 1.500000_f32;
            a_a[30] = -2.500000_f32;
            a_a[31] = -2.500000_f32;
            let mut a_b: Vec<f32> = vec![0.0f32; 2048];
            a_b[0] = 0.000000_f32;
            a_b[1] = 0.000000_f32;
            a_b[2] = 0.000000_f32;
            a_b[3] = 1.000000_f32;
            a_b[4] = -2.000000_f32;
            a_b[5] = 3.250000_f32;
            a_b[6] = 1.250000_f32;
            a_b[7] = -1.250000_f32;
            a_b[8] = 2.500000_f32;
            a_b[9] = 0.750000_f32;
            a_b[10] = -3.750000_f32;
            a_b[11] = 3.500000_f32;
            a_b[12] = 0.000000_f32;
            a_b[13] = 2.750000_f32;
            a_b[14] = 1.000000_f32;
            a_b[15] = 1.500000_f32;
            a_b[16] = 2.500000_f32;
            a_b[17] = 0.500000_f32;
            a_b[18] = 1.500000_f32;
            a_b[19] = 3.750000_f32;
            a_b[20] = 0.750000_f32;
            a_b[21] = 3.000000_f32;
            a_b[22] = 0.500000_f32;
            a_b[23] = -3.000000_f32;
            a_b[24] = -2.000000_f32;
            a_b[25] = -1.750000_f32;
            a_b[26] = 3.750000_f32;
            a_b[27] = -3.500000_f32;
            a_b[28] = 3.500000_f32;
            a_b[29] = -2.000000_f32;
            a_b[30] = 2.250000_f32;
            a_b[31] = -0.500000_f32;
            dsupkc(&mut ctx, a_itin, a_itout, &a_a, &mut a_b);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 2));
            for (idx0, &val) in a_b.iter().enumerate() {
                if val == 0.0_f32 { continue; }
                out.push_str(&format!("       B({:4})={:08X}\n", idx0 + 1, val.to_bits()));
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
            let mut a_itin: i32 = 1i32;
            let mut a_itout: i32 = 1i32;
            let mut a_a: Vec<f32> = vec![0.0f32; 2048];
            a_a[0] = -0.500000_f32;
            a_a[1] = -0.750000_f32;
            a_a[2] = -3.000000_f32;
            a_a[3] = 0.250000_f32;
            a_a[4] = -1.250000_f32;
            a_a[5] = -3.500000_f32;
            a_a[6] = -1.000000_f32;
            a_a[7] = 3.250000_f32;
            a_a[8] = 3.250000_f32;
            a_a[9] = -3.500000_f32;
            a_a[10] = 1.000000_f32;
            a_a[11] = 3.000000_f32;
            a_a[12] = -2.250000_f32;
            a_a[13] = 0.750000_f32;
            a_a[14] = -3.250000_f32;
            a_a[15] = -2.250000_f32;
            a_a[16] = -2.250000_f32;
            a_a[17] = -1.500000_f32;
            a_a[18] = 2.250000_f32;
            a_a[19] = -3.500000_f32;
            a_a[20] = -0.750000_f32;
            a_a[21] = 3.250000_f32;
            a_a[22] = 0.500000_f32;
            a_a[23] = 0.750000_f32;
            a_a[24] = 2.500000_f32;
            a_a[25] = 0.750000_f32;
            a_a[26] = -0.500000_f32;
            a_a[27] = -2.250000_f32;
            a_a[28] = 2.750000_f32;
            a_a[29] = 0.750000_f32;
            a_a[30] = -3.750000_f32;
            a_a[31] = 0.750000_f32;
            let mut a_b: Vec<f32> = vec![0.0f32; 2048];
            a_b[0] = -0.750000_f32;
            a_b[1] = 3.250000_f32;
            a_b[2] = -1.500000_f32;
            a_b[3] = -3.250000_f32;
            a_b[4] = 0.250000_f32;
            a_b[5] = 0.750000_f32;
            a_b[6] = 0.750000_f32;
            a_b[7] = -3.000000_f32;
            a_b[8] = 2.750000_f32;
            a_b[9] = 1.000000_f32;
            a_b[10] = -2.500000_f32;
            a_b[11] = 0.500000_f32;
            a_b[12] = 2.500000_f32;
            a_b[13] = -0.250000_f32;
            a_b[14] = -3.750000_f32;
            a_b[15] = 3.500000_f32;
            a_b[16] = 3.750000_f32;
            a_b[17] = -1.000000_f32;
            a_b[18] = -0.500000_f32;
            a_b[19] = -3.500000_f32;
            a_b[20] = -1.500000_f32;
            a_b[21] = -3.750000_f32;
            a_b[22] = 0.500000_f32;
            a_b[23] = -2.000000_f32;
            a_b[24] = -3.250000_f32;
            a_b[25] = 0.250000_f32;
            a_b[26] = -1.500000_f32;
            a_b[27] = 0.250000_f32;
            a_b[28] = 3.250000_f32;
            a_b[29] = -1.000000_f32;
            a_b[30] = -3.250000_f32;
            a_b[31] = -3.000000_f32;
            dsupkc(&mut ctx, a_itin, a_itout, &a_a, &mut a_b);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 3));
            for (idx0, &val) in a_b.iter().enumerate() {
                if val == 0.0_f32 { continue; }
                out.push_str(&format!("       B({:4})={:08X}\n", idx0 + 1, val.to_bits()));
            }
            for w in 1..=2048i32 {
                let v = ctx.system.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  SYSTEM({:4})={:08X}\n", w, v as u32));
                }
            }
        }
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/dsupkc.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
