//! Port of `vendor/nastran95/mis/inverd.f` (`SUBROUTINE INVERD`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

#[allow(unused_mut, unused_variables, unused_assignments, unused_parens, clippy::all)]
/// Port of Fortran `SUBROUTINE INVERD`.
pub fn inverd(ctx: &mut crate::commons::Context, ndim: i32, a: &mut [f64], n: i32, b: &mut [f64], m: i32, determ: &mut f64, ising: &mut i32, index: &mut [i32]) {
    let mut __eq_0 = etch_f77_rt::WordBuf::new(16);
    let mut __eq_1 = etch_f77_rt::WordBuf::new(16);
    let mut __eq_2 = etch_f77_rt::WordBuf::new(16);
    let mut epsi: f64 = 1.0e-36_f64;
    let mut i: i32 = 0i32;
    let mut j: i32 = 0i32;
    let mut k: i32 = 0i32;
    let mut l: i32 = 0i32;
    let mut l1: i32 = 0i32;
    let mut pivot: f64 = 0.0f64;
    let mut __do_end_5: i32 = 0;
    let mut __do_step_5: i32 = 1;
    let mut __do_end_7: i32 = 0;
    let mut __do_step_7: i32 = 1;
    let mut __do_end_9: i32 = 0;
    let mut __do_step_9: i32 = 1;
    let mut __do_end_40: i32 = 0;
    let mut __do_step_40: i32 = 1;
    let mut __do_end_51: i32 = 0;
    let mut __do_step_51: i32 = 1;
    let mut __do_end_62: i32 = 0;
    let mut __do_step_62: i32 = 1;
    let mut __label: i32 = 0;
    'dispatch: loop {
        match __label {
            0 => {
                // INITIALIZE
                if ctx.machin.get_i32(1) == 5 {
                    epsi = 1.0e-18_f64;
                }
                (*determ) = 1.0e0_f64;
                if (*ising) < 0 {
                    (*determ) = 0.0e0_f64;
                }
                j = 1;
                let __do_end_28 = n;
                let __do_step_28 = 1;
                while (__do_step_28 > 0 && j <= __do_end_28) || (__do_step_28 < 0 && j >= __do_end_28) {
                    index[etch_f77_rt::f_idx2(j, 3, n)] = 0;
                    j = j + __do_step_28;
                }
                i = 1;
                __do_end_5 = n;
                __do_step_5 = 1;
                if (__do_step_5 > 0 && i <= __do_end_5) || (__do_step_5 < 0 && i >= __do_end_5) {
                    __label = 1000005;
                } else {
                    __label = 2000005;
                }
            }
            1000005 => {
                // SEARCH FOR PIVOT
                __eq_0.set_f64(1, 0.0e0_f64);
                j = 1;
                __do_end_7 = n;
                __do_step_7 = 1;
                if (__do_step_7 > 0 && j <= __do_end_7) || (__do_step_7 < 0 && j >= __do_end_7) {
                    __label = 1000007;
                } else {
                    __label = 2000007;
                }
            }
            1000007 => {
                if index[etch_f77_rt::f_idx2(j, 3, n)] == 1 {
                    __label = 40;
                    continue 'dispatch;
                }
                k = 1;
                __do_end_9 = n;
                __do_step_9 = 1;
                if (__do_step_9 > 0 && k <= __do_end_9) || (__do_step_9 < 0 && k >= __do_end_9) {
                    __label = 1000009;
                } else {
                    __label = 2000009;
                }
            }
            1000009 => {
                match etch_f77_rt::arith_cmp(index[etch_f77_rt::f_idx2(k, 3, n)] - 1) {
                    -1 => { __label = 20; }
                    0 => { __label = 30; }
                    _ => { __label = 190; }
                }
                continue 'dispatch;
            }
            20 => {
                if f64::abs(a[etch_f77_rt::f_idx2(j, k, ndim)]) <= __eq_0.get_f64(1) {
                    __label = 30;
                    continue 'dispatch;
                }
                __eq_2.set_i32(1, j);
                __eq_1.set_i32(1, k);
                __eq_0.set_f64(1, f64::abs(a[etch_f77_rt::f_idx2(j, k, ndim)]));
                __label = 30;
            }
            30 => {
                k = k + __do_step_9;
                if (__do_step_9 > 0 && k <= __do_end_9) || (__do_step_9 < 0 && k >= __do_end_9) {
                    __label = 1000009;
                    continue 'dispatch;
                }
                __label = 2000009;
            }
            2000009 => {
                __label = 40;
            }
            40 => {
                j = j + __do_step_7;
                if (__do_step_7 > 0 && j <= __do_end_7) || (__do_step_7 < 0 && j >= __do_end_7) {
                    __label = 1000007;
                    continue 'dispatch;
                }
                __label = 2000007;
            }
            2000007 => {
                index[etch_f77_rt::f_idx2(__eq_1.get_i32(1), 3, n)] = index[etch_f77_rt::f_idx2(__eq_1.get_i32(1), 3, n)] + 1;
                index[etch_f77_rt::f_idx2(i, 1, n)] = __eq_2.get_i32(1);
                index[etch_f77_rt::f_idx2(i, 2, n)] = __eq_1.get_i32(1);
                // INTERCHANGE ROWS TO PUT PIVOT ELEMENT ON DIAGONAL
                if __eq_2.get_i32(1) == __eq_1.get_i32(1) {
                    __label = 70;
                    continue 'dispatch;
                }
                (*determ) = -(*determ);
                l = 1;
                let __do_end_53 = n;
                let __do_step_53 = 1;
                while (__do_step_53 > 0 && l <= __do_end_53) || (__do_step_53 < 0 && l >= __do_end_53) {
                    __eq_0.set_f64(1, a[etch_f77_rt::f_idx2(__eq_2.get_i32(1), l, ndim)]);
                    a[etch_f77_rt::f_idx2(__eq_2.get_i32(1), l, ndim)] = a[etch_f77_rt::f_idx2(__eq_1.get_i32(1), l, ndim)];
                    a[etch_f77_rt::f_idx2(__eq_1.get_i32(1), l, ndim)] = __eq_0.get_f64(1);
                    l = l + __do_step_53;
                }
                if m <= 0 {
                    __label = 70;
                    continue 'dispatch;
                }
                l = 1;
                let __do_end_58 = m;
                let __do_step_58 = 1;
                while (__do_step_58 > 0 && l <= __do_end_58) || (__do_step_58 < 0 && l >= __do_end_58) {
                    __eq_0.set_f64(1, b[etch_f77_rt::f_idx2(__eq_2.get_i32(1), l, ndim)]);
                    b[etch_f77_rt::f_idx2(__eq_2.get_i32(1), l, ndim)] = b[etch_f77_rt::f_idx2(__eq_1.get_i32(1), l, ndim)];
                    b[etch_f77_rt::f_idx2(__eq_1.get_i32(1), l, ndim)] = __eq_0.get_f64(1);
                    l = l + __do_step_58;
                }
                __label = 70;
            }
            70 => {
                // DIVIDE PIVOT ROW BY PIVOT ELEMENT
                pivot = a[etch_f77_rt::f_idx2(__eq_1.get_i32(1), __eq_1.get_i32(1), ndim)];
                // COMMENTS FROM G.CHAN/UNISYS    9/1992
                // THE D.P. OF VAX IS LIMITED TO 10**38. NEXT LINE COULD CAUSE
                // FLOATING POINT NUMBER OVERFLOW IN VAX IN SOME HUGE PROBLEM.
                // CHECK FIRST THAT THE CALLER REALLY WANT THE DETERMINANT TERM. IF
                // NOT, ISING SHOULD BE SET TO -1 AND THE DETERM TERM IS BY-PASSED.
                // IF DETERM IS REALLY WANTED, USE REAL*16 HERE FOR VAX, AND TURN IT
                // BACK TO D.P. BEFORE RETURN. RE-COMPILE THIS SUBROUTINE AND RE-LINK
                // NASTRAN EXECUTABLE
                (*determ) = (*determ)*pivot;
                if f64::abs(pivot) < epsi {
                    __label = 190;
                    continue 'dispatch;
                }
                a[etch_f77_rt::f_idx2(__eq_1.get_i32(1), __eq_1.get_i32(1), ndim)] = 1.0e0_f64;
                l = 1;
                let __do_end_81 = n;
                let __do_step_81 = 1;
                while (__do_step_81 > 0 && l <= __do_end_81) || (__do_step_81 < 0 && l >= __do_end_81) {
                    a[etch_f77_rt::f_idx2(__eq_1.get_i32(1), l, ndim)] = a[etch_f77_rt::f_idx2(__eq_1.get_i32(1), l, ndim)]/pivot;
                    l = l + __do_step_81;
                }
                if m <= 0 {
                    __label = 100;
                    continue 'dispatch;
                }
                l = 1;
                let __do_end_84 = m;
                let __do_step_84 = 1;
                while (__do_step_84 > 0 && l <= __do_end_84) || (__do_step_84 < 0 && l >= __do_end_84) {
                    b[etch_f77_rt::f_idx2(__eq_1.get_i32(1), l, ndim)] = b[etch_f77_rt::f_idx2(__eq_1.get_i32(1), l, ndim)]/pivot;
                    l = l + __do_step_84;
                }
                __label = 100;
            }
            100 => {
                l1 = 1;
                __do_end_40 = n;
                __do_step_40 = 1;
                if (__do_step_40 > 0 && l1 <= __do_end_40) || (__do_step_40 < 0 && l1 >= __do_end_40) {
                    __label = 1000040;
                } else {
                    __label = 2000040;
                }
            }
            1000040 => {
                if l1 == __eq_1.get_i32(1) {
                    __label = 130;
                    continue 'dispatch;
                }
                __eq_0.set_f64(1, a[etch_f77_rt::f_idx2(l1, __eq_1.get_i32(1), ndim)]);
                a[etch_f77_rt::f_idx2(l1, __eq_1.get_i32(1), ndim)] = 0.0e0_f64;
                if f64::abs(__eq_0.get_f64(1)) < epsi {
                    __label = 130;
                    continue 'dispatch;
                }
                l = 1;
                let __do_end_94 = n;
                let __do_step_94 = 1;
                while (__do_step_94 > 0 && l <= __do_end_94) || (__do_step_94 < 0 && l >= __do_end_94) {
                    a[etch_f77_rt::f_idx2(l1, l, ndim)] = a[etch_f77_rt::f_idx2(l1, l, ndim)] - a[etch_f77_rt::f_idx2(__eq_1.get_i32(1), l, ndim)]*__eq_0.get_f64(1);
                    l = l + __do_step_94;
                }
                if m <= 0 {
                    __label = 130;
                    continue 'dispatch;
                }
                l = 1;
                let __do_end_97 = m;
                let __do_step_97 = 1;
                while (__do_step_97 > 0 && l <= __do_end_97) || (__do_step_97 < 0 && l >= __do_end_97) {
                    b[etch_f77_rt::f_idx2(l1, l, ndim)] = b[etch_f77_rt::f_idx2(l1, l, ndim)] - b[etch_f77_rt::f_idx2(__eq_1.get_i32(1), l, ndim)]*__eq_0.get_f64(1);
                    l = l + __do_step_97;
                }
                __label = 130;
            }
            130 => {
                l1 = l1 + __do_step_40;
                if (__do_step_40 > 0 && l1 <= __do_end_40) || (__do_step_40 < 0 && l1 >= __do_end_40) {
                    __label = 1000040;
                    continue 'dispatch;
                }
                i = i + __do_step_5;
                if (__do_step_5 > 0 && i <= __do_end_5) || (__do_step_5 < 0 && i >= __do_end_5) {
                    __label = 1000005;
                    continue 'dispatch;
                }
                __label = 2000005;
            }
            2000005 => {
                i = 1;
                __do_end_51 = n;
                __do_step_51 = 1;
                if (__do_step_51 > 0 && i <= __do_end_51) || (__do_step_51 < 0 && i >= __do_end_51) {
                    __label = 1000051;
                } else {
                    __label = 2000051;
                }
            }
            1000051 => {
                l = n + 1 - i;
                if index[etch_f77_rt::f_idx2(l, 1, n)] == index[etch_f77_rt::f_idx2(l, 2, n)] {
                    __label = 150;
                    continue 'dispatch;
                }
                __eq_2.set_i32(1, index[etch_f77_rt::f_idx2(l, 1, n)]);
                __eq_1.set_i32(1, index[etch_f77_rt::f_idx2(l, 2, n)]);
                k = 1;
                let __do_end_108 = n;
                let __do_step_108 = 1;
                while (__do_step_108 > 0 && k <= __do_end_108) || (__do_step_108 < 0 && k >= __do_end_108) {
                    __eq_0.set_f64(1, a[etch_f77_rt::f_idx2(k, __eq_2.get_i32(1), ndim)]);
                    a[etch_f77_rt::f_idx2(k, __eq_2.get_i32(1), ndim)] = a[etch_f77_rt::f_idx2(k, __eq_1.get_i32(1), ndim)];
                    a[etch_f77_rt::f_idx2(k, __eq_1.get_i32(1), ndim)] = __eq_0.get_f64(1);
                    k = k + __do_step_108;
                }
                __label = 150;
            }
            150 => {
                i = i + __do_step_51;
                if (__do_step_51 > 0 && i <= __do_end_51) || (__do_step_51 < 0 && i >= __do_end_51) {
                    __label = 1000051;
                    continue 'dispatch;
                }
                __label = 2000051;
            }
            2000051 => {
                k = 1;
                __do_end_62 = n;
                __do_step_62 = 1;
                if (__do_step_62 > 0 && k <= __do_end_62) || (__do_step_62 < 0 && k >= __do_end_62) {
                    __label = 1000062;
                } else {
                    __label = 2000062;
                }
            }
            1000062 => {
                if index[etch_f77_rt::f_idx2(k, 3, n)] == 1 {
                    __label = 160;
                    continue 'dispatch;
                }
                (*ising) = 2;
                __label = 180;
                continue 'dispatch;
            }
            160 => {
                k = k + __do_step_62;
                if (__do_step_62 > 0 && k <= __do_end_62) || (__do_step_62 < 0 && k >= __do_end_62) {
                    __label = 1000062;
                    continue 'dispatch;
                }
                __label = 2000062;
            }
            2000062 => {
                (*ising) = 1;
                __label = 180;
            }
            180 => {
                return;
            }
            190 => {
                (*ising) = 2;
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
    fn inverd_matches_gfortran_oracle_bit_exact() {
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
            let mut a_ndim: i32 = 6i32;
            let mut a_a: Vec<f64> = vec![1.0_f64; 2048];
            a_a[0] = -1.500000_f64;
            a_a[1] = 1.000000_f64;
            a_a[2] = 2.000000_f64;
            a_a[3] = 3.000000_f64;
            a_a[4] = 0.750000_f64;
            a_a[5] = -0.250000_f64;
            a_a[6] = -1.250000_f64;
            a_a[7] = 1.750000_f64;
            a_a[8] = -1.750000_f64;
            a_a[9] = -0.750000_f64;
            a_a[10] = 3.500000_f64;
            a_a[11] = -2.250000_f64;
            a_a[12] = 3.500000_f64;
            a_a[13] = -2.000000_f64;
            a_a[14] = -1.000000_f64;
            a_a[15] = -2.250000_f64;
            a_a[16] = -2.750000_f64;
            a_a[17] = 2.750000_f64;
            a_a[18] = 3.000000_f64;
            a_a[19] = -0.250000_f64;
            a_a[20] = 0.750000_f64;
            a_a[21] = 1.750000_f64;
            a_a[22] = 3.250000_f64;
            a_a[23] = 3.500000_f64;
            a_a[24] = 0.500000_f64;
            a_a[25] = -2.000000_f64;
            a_a[26] = 3.500000_f64;
            a_a[27] = -3.250000_f64;
            a_a[28] = 1.000000_f64;
            a_a[29] = -0.250000_f64;
            a_a[30] = 3.500000_f64;
            a_a[31] = -3.000000_f64;
            let mut a_n: i32 = 4i32;
            let mut a_b: Vec<f64> = vec![1.0_f64; 2048];
            a_b[0] = 1.500000_f64;
            a_b[1] = -1.250000_f64;
            a_b[2] = 1.250000_f64;
            a_b[3] = 1.000000_f64;
            a_b[4] = -1.250000_f64;
            a_b[5] = 0.500000_f64;
            a_b[6] = 3.250000_f64;
            a_b[7] = -0.750000_f64;
            a_b[8] = 0.750000_f64;
            a_b[9] = 3.750000_f64;
            a_b[10] = 2.500000_f64;
            a_b[11] = 2.750000_f64;
            a_b[12] = -0.250000_f64;
            a_b[13] = -3.250000_f64;
            a_b[14] = -1.250000_f64;
            a_b[15] = 2.000000_f64;
            a_b[16] = 1.750000_f64;
            a_b[17] = 0.750000_f64;
            a_b[18] = 3.000000_f64;
            a_b[19] = -3.250000_f64;
            a_b[20] = -3.000000_f64;
            a_b[21] = 1.750000_f64;
            a_b[22] = -0.250000_f64;
            a_b[23] = 1.500000_f64;
            a_b[24] = 2.250000_f64;
            a_b[25] = -1.500000_f64;
            a_b[26] = -2.250000_f64;
            a_b[27] = 1.750000_f64;
            a_b[28] = -1.250000_f64;
            a_b[29] = 1.250000_f64;
            a_b[30] = 2.000000_f64;
            a_b[31] = 0.250000_f64;
            let mut a_m: i32 = 2i32;
            let mut a_determ: f64 = 3.250000_f64;
            let mut a_ising: i32 = 3i32;
            let mut a_index: Vec<i32> = vec![1i32; 2048];
            a_index[0] = 1i32;
            a_index[1] = 2i32;
            a_index[2] = 3i32;
            a_index[3] = 4i32;
            a_index[4] = 1i32;
            a_index[5] = 2i32;
            a_index[6] = 3i32;
            a_index[7] = 4i32;
            a_index[8] = 1i32;
            a_index[9] = 2i32;
            a_index[10] = 3i32;
            a_index[11] = 4i32;
            a_index[12] = 1i32;
            a_index[13] = 2i32;
            a_index[14] = 3i32;
            a_index[15] = 4i32;
            a_index[16] = 1i32;
            a_index[17] = 2i32;
            a_index[18] = 3i32;
            a_index[19] = 4i32;
            a_index[20] = 1i32;
            a_index[21] = 2i32;
            a_index[22] = 3i32;
            a_index[23] = 4i32;
            a_index[24] = 1i32;
            a_index[25] = 2i32;
            a_index[26] = 3i32;
            a_index[27] = 4i32;
            a_index[28] = 1i32;
            a_index[29] = 2i32;
            a_index[30] = 3i32;
            a_index[31] = 4i32;
            inverd(&mut ctx, a_ndim, &mut a_a, a_n, &mut a_b, a_m, &mut a_determ, &mut a_ising, &mut a_index);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 1));
            for (idx0, &val) in a_a.iter().enumerate() {
                if val == 0.0_f64 { continue; }
                out.push_str(&format!("       A({:4})={:016X}\n", idx0 + 1, val.to_bits()));
            }
            for (idx0, &val) in a_b.iter().enumerate() {
                if val == 0.0_f64 { continue; }
                out.push_str(&format!("       B({:4})={:016X}\n", idx0 + 1, val.to_bits()));
            }
            out.push_str(&format!("  DETERM({:4})={:016X}\n", 1, a_determ.to_bits()));
            out.push_str(&format!("   ISING({:4})={:08X}\n", 1, a_ising as u32));
            for (idx0, &val) in a_index.iter().enumerate() {
                if val == 0i32 { continue; }
                out.push_str(&format!("   INDEX({:4})={:08X}\n", idx0 + 1, val as u32));
            }
            for w in 1..=2048i32 {
                let v = ctx.machin.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  MACHIN({:4})={:08X}\n", w, v as u32));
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
            let mut a_ndim: i32 = 6i32;
            let mut a_a: Vec<f64> = vec![1.0_f64; 2048];
            a_a[0] = -3.750000_f64;
            a_a[1] = 0.750000_f64;
            a_a[2] = -2.250000_f64;
            a_a[3] = 1.750000_f64;
            a_a[4] = -0.750000_f64;
            a_a[5] = 3.000000_f64;
            a_a[6] = 2.500000_f64;
            a_a[7] = 0.750000_f64;
            a_a[8] = -1.750000_f64;
            a_a[9] = 3.250000_f64;
            a_a[10] = -2.000000_f64;
            a_a[11] = -2.250000_f64;
            a_a[12] = 3.250000_f64;
            a_a[13] = 1.750000_f64;
            a_a[14] = -3.500000_f64;
            a_a[15] = -3.500000_f64;
            a_a[16] = -1.750000_f64;
            a_a[17] = -0.750000_f64;
            a_a[18] = -2.750000_f64;
            a_a[19] = 0.750000_f64;
            a_a[20] = -2.500000_f64;
            a_a[21] = -1.750000_f64;
            a_a[22] = -0.500000_f64;
            a_a[23] = 3.000000_f64;
            a_a[24] = -1.000000_f64;
            a_a[25] = -2.250000_f64;
            a_a[26] = -2.000000_f64;
            a_a[27] = 0.750000_f64;
            a_a[28] = 3.000000_f64;
            a_a[29] = -2.500000_f64;
            a_a[30] = 0.750000_f64;
            a_a[31] = -3.250000_f64;
            let mut a_n: i32 = 3i32;
            let mut a_b: Vec<f64> = vec![1.0_f64; 2048];
            a_b[0] = -2.500000_f64;
            a_b[1] = 2.000000_f64;
            a_b[2] = -1.000000_f64;
            a_b[3] = 1.750000_f64;
            a_b[4] = 2.500000_f64;
            a_b[5] = -0.750000_f64;
            a_b[6] = -3.500000_f64;
            a_b[7] = 3.250000_f64;
            a_b[8] = -1.500000_f64;
            a_b[9] = 1.500000_f64;
            a_b[10] = -3.250000_f64;
            a_b[11] = -0.500000_f64;
            a_b[12] = -2.000000_f64;
            a_b[13] = 3.750000_f64;
            a_b[14] = 3.250000_f64;
            a_b[15] = 3.750000_f64;
            a_b[16] = 3.250000_f64;
            a_b[17] = 0.500000_f64;
            a_b[18] = -0.250000_f64;
            a_b[19] = -2.250000_f64;
            a_b[20] = 3.250000_f64;
            a_b[21] = -2.750000_f64;
            a_b[22] = -0.500000_f64;
            a_b[23] = 0.750000_f64;
            a_b[24] = -0.500000_f64;
            a_b[25] = 1.750000_f64;
            a_b[26] = 3.250000_f64;
            a_b[27] = -0.250000_f64;
            a_b[28] = 0.750000_f64;
            a_b[29] = -1.000000_f64;
            a_b[30] = 3.000000_f64;
            a_b[31] = -0.500000_f64;
            let mut a_m: i32 = 1i32;
            let mut a_determ: f64 = -2.250000_f64;
            let mut a_ising: i32 = 1i32;
            let mut a_index: Vec<i32> = vec![1i32; 2048];
            a_index[0] = 4i32;
            a_index[1] = 1i32;
            a_index[2] = 2i32;
            a_index[3] = 3i32;
            a_index[4] = 4i32;
            a_index[5] = 1i32;
            a_index[6] = 2i32;
            a_index[7] = 3i32;
            a_index[8] = 4i32;
            a_index[9] = 1i32;
            a_index[10] = 2i32;
            a_index[11] = 3i32;
            a_index[12] = 4i32;
            a_index[13] = 1i32;
            a_index[14] = 2i32;
            a_index[15] = 3i32;
            a_index[16] = 4i32;
            a_index[17] = 1i32;
            a_index[18] = 2i32;
            a_index[19] = 3i32;
            a_index[20] = 4i32;
            a_index[21] = 1i32;
            a_index[22] = 2i32;
            a_index[23] = 3i32;
            a_index[24] = 4i32;
            a_index[25] = 1i32;
            a_index[26] = 2i32;
            a_index[27] = 3i32;
            a_index[28] = 4i32;
            a_index[29] = 1i32;
            a_index[30] = 2i32;
            a_index[31] = 3i32;
            inverd(&mut ctx, a_ndim, &mut a_a, a_n, &mut a_b, a_m, &mut a_determ, &mut a_ising, &mut a_index);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 2));
            for (idx0, &val) in a_a.iter().enumerate() {
                if val == 0.0_f64 { continue; }
                out.push_str(&format!("       A({:4})={:016X}\n", idx0 + 1, val.to_bits()));
            }
            for (idx0, &val) in a_b.iter().enumerate() {
                if val == 0.0_f64 { continue; }
                out.push_str(&format!("       B({:4})={:016X}\n", idx0 + 1, val.to_bits()));
            }
            out.push_str(&format!("  DETERM({:4})={:016X}\n", 1, a_determ.to_bits()));
            out.push_str(&format!("   ISING({:4})={:08X}\n", 1, a_ising as u32));
            for (idx0, &val) in a_index.iter().enumerate() {
                if val == 0i32 { continue; }
                out.push_str(&format!("   INDEX({:4})={:08X}\n", idx0 + 1, val as u32));
            }
            for w in 1..=2048i32 {
                let v = ctx.machin.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  MACHIN({:4})={:08X}\n", w, v as u32));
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
            let mut a_ndim: i32 = 6i32;
            let mut a_a: Vec<f64> = vec![1.0_f64; 2048];
            a_a[0] = -2.000000_f64;
            a_a[1] = 1.250000_f64;
            a_a[2] = 0.250000_f64;
            a_a[3] = -3.250000_f64;
            a_a[4] = 3.500000_f64;
            a_a[5] = -1.750000_f64;
            a_a[6] = 3.250000_f64;
            a_a[7] = 0.500000_f64;
            a_a[8] = -0.250000_f64;
            a_a[9] = 1.750000_f64;
            a_a[10] = -3.000000_f64;
            a_a[11] = -3.250000_f64;
            a_a[12] = -3.500000_f64;
            a_a[13] = 3.000000_f64;
            a_a[14] = 1.250000_f64;
            a_a[15] = 2.250000_f64;
            a_a[16] = 0.750000_f64;
            a_a[17] = 1.250000_f64;
            a_a[18] = -2.500000_f64;
            a_a[19] = 2.750000_f64;
            a_a[20] = 3.000000_f64;
            a_a[21] = -3.500000_f64;
            a_a[22] = 3.500000_f64;
            a_a[23] = 3.750000_f64;
            a_a[24] = 3.500000_f64;
            a_a[25] = 1.750000_f64;
            a_a[26] = -2.000000_f64;
            a_a[27] = -1.500000_f64;
            a_a[28] = 2.750000_f64;
            a_a[29] = 2.000000_f64;
            a_a[30] = -0.500000_f64;
            a_a[31] = 1.500000_f64;
            let mut a_n: i32 = 6i32;
            let mut a_b: Vec<f64> = vec![1.0_f64; 2048];
            a_b[0] = -2.000000_f64;
            a_b[1] = 1.500000_f64;
            a_b[2] = -2.500000_f64;
            a_b[3] = -1.250000_f64;
            a_b[4] = -1.750000_f64;
            a_b[5] = 1.500000_f64;
            a_b[6] = 0.750000_f64;
            a_b[7] = -1.000000_f64;
            a_b[8] = -1.750000_f64;
            a_b[9] = 3.250000_f64;
            a_b[10] = 2.000000_f64;
            a_b[11] = -1.750000_f64;
            a_b[12] = 3.750000_f64;
            a_b[13] = 1.750000_f64;
            a_b[14] = 0.250000_f64;
            a_b[15] = 2.250000_f64;
            a_b[16] = 3.000000_f64;
            a_b[17] = 3.250000_f64;
            a_b[18] = -1.500000_f64;
            a_b[19] = 1.500000_f64;
            a_b[20] = 0.500000_f64;
            a_b[21] = -1.250000_f64;
            a_b[22] = -2.750000_f64;
            a_b[23] = -1.500000_f64;
            a_b[24] = 1.500000_f64;
            a_b[25] = 3.250000_f64;
            a_b[26] = -2.000000_f64;
            a_b[27] = 2.500000_f64;
            a_b[28] = -1.000000_f64;
            a_b[29] = -3.250000_f64;
            a_b[30] = 2.250000_f64;
            a_b[31] = 1.000000_f64;
            let mut a_m: i32 = 1i32;
            let mut a_determ: f64 = -2.500000_f64;
            let mut a_ising: i32 = 4i32;
            let mut a_index: Vec<i32> = vec![1i32; 2048];
            a_index[0] = 3i32;
            a_index[1] = 4i32;
            a_index[2] = 1i32;
            a_index[3] = 2i32;
            a_index[4] = 3i32;
            a_index[5] = 4i32;
            a_index[6] = 1i32;
            a_index[7] = 2i32;
            a_index[8] = 3i32;
            a_index[9] = 4i32;
            a_index[10] = 1i32;
            a_index[11] = 2i32;
            a_index[12] = 3i32;
            a_index[13] = 4i32;
            a_index[14] = 1i32;
            a_index[15] = 2i32;
            a_index[16] = 3i32;
            a_index[17] = 4i32;
            a_index[18] = 1i32;
            a_index[19] = 2i32;
            a_index[20] = 3i32;
            a_index[21] = 4i32;
            a_index[22] = 1i32;
            a_index[23] = 2i32;
            a_index[24] = 3i32;
            a_index[25] = 4i32;
            a_index[26] = 1i32;
            a_index[27] = 2i32;
            a_index[28] = 3i32;
            a_index[29] = 4i32;
            a_index[30] = 1i32;
            a_index[31] = 2i32;
            inverd(&mut ctx, a_ndim, &mut a_a, a_n, &mut a_b, a_m, &mut a_determ, &mut a_ising, &mut a_index);
            out.push_str(&ctx.io.take_stdout());
            out.push_str(&format!("CASE {:2}\n", 3));
            for (idx0, &val) in a_a.iter().enumerate() {
                if val == 0.0_f64 { continue; }
                out.push_str(&format!("       A({:4})={:016X}\n", idx0 + 1, val.to_bits()));
            }
            for (idx0, &val) in a_b.iter().enumerate() {
                if val == 0.0_f64 { continue; }
                out.push_str(&format!("       B({:4})={:016X}\n", idx0 + 1, val.to_bits()));
            }
            out.push_str(&format!("  DETERM({:4})={:016X}\n", 1, a_determ.to_bits()));
            out.push_str(&format!("   ISING({:4})={:08X}\n", 1, a_ising as u32));
            for (idx0, &val) in a_index.iter().enumerate() {
                if val == 0i32 { continue; }
                out.push_str(&format!("   INDEX({:4})={:08X}\n", idx0 + 1, val as u32));
            }
            for w in 1..=2048i32 {
                let v = ctx.machin.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  MACHIN({:4})={:08X}\n", w, v as u32));
                }
            }
        }
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/inverd.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
