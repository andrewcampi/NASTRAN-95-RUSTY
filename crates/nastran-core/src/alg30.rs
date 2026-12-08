//! Port of `vendor/nastran95/mis/alg30.f` (`SUBROUTINE ALG30`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

#[allow(unused_mut, unused_variables, unused_assignments, clippy::all)]
/// Port of Fortran `SUBROUTINE ALG30`.
pub fn alg30(a: &mut [f32], b: &mut [f32]) {
    let mut amax: f32 = 0.0f32;
    let mut ic: i32 = 0i32;
    let mut index: [i32; 9] = [0i32; 9];
    let mut ir: i32 = 0i32;
    let mut j: i32 = 0i32;
    let mut l: i32 = 0i32;
    let mut l1: i32 = 0i32;
    let mut n: i32 = 0i32;
    let mut pv: f32 = 0.0f32;
    let mut __do_end_4: i32 = 0;
    let mut __do_step_4: i32 = 1;
    let mut __do_end_6: i32 = 0;
    let mut __do_step_6: i32 = 1;
    let mut __do_end_18: i32 = 0;
    let mut __do_step_18: i32 = 1;
    let mut __do_end_29: i32 = 0;
    let mut __do_step_29: i32 = 1;
    let mut __do_end_34: i32 = 0;
    let mut __do_step_34: i32 = 1;
    let mut __label: i32 = 0;
    'dispatch: loop {
        match __label {
            0 => {
                n = 9;
                j = 1;
                let __do_end_6 = n;
                let __do_step_6 = 1;
                while (__do_step_6 > 0 && j <= __do_end_6) || (__do_step_6 < 0 && j >= __do_end_6) {
                    index[etch_f77_rt::f_idx(j)] = 0;
                    j += __do_step_6;
                }
                __label = 110;
            }
            110 => {
                amax = -1.0_f32;
                j = 1;
                __do_end_4 = n;
                __do_step_4 = 1;
                if (__do_step_4 > 0 && j <= __do_end_4) || (__do_step_4 < 0 && j >= __do_end_4) {
                    __label = 1000004;
                } else {
                    __label = 2000004;
                }
            }
            1000004 => {
                if index[etch_f77_rt::f_idx(j)] != 0 {
                    __label = 120;
                    continue 'dispatch;
                }
                l = 1;
                __do_end_6 = n;
                __do_step_6 = 1;
                if (__do_step_6 > 0 && l <= __do_end_6) || (__do_step_6 < 0 && l >= __do_end_6) {
                    __label = 1000006;
                } else {
                    __label = 2000006;
                }
            }
            1000006 => {
                if index[etch_f77_rt::f_idx(l)] != 0 {
                    __label = 115;
                    continue 'dispatch;
                }
                pv = f32::abs(a[etch_f77_rt::f_idx2(j, l, 9)]);
                if pv <= amax {
                    __label = 115;
                    continue 'dispatch;
                }
                ir = j;
                ic = l;
                amax = pv;
                __label = 115;
            }
            115 => {
                l += __do_step_6;
                if (__do_step_6 > 0 && l <= __do_end_6) || (__do_step_6 < 0 && l >= __do_end_6) {
                    __label = 1000006;
                    continue 'dispatch;
                }
                __label = 120;
            }
            120 => {
                j += __do_step_4;
                if (__do_step_4 > 0 && j <= __do_end_4) || (__do_step_4 < 0 && j >= __do_end_4) {
                    __label = 1000004;
                    continue 'dispatch;
                }
                __label = 2000004;
            }
            2000004 => {
                if amax <= 0.0 {
                    return;
                }
                index[etch_f77_rt::f_idx(ic)] = ir;
                if ic == ir {
                    __label = 150;
                    continue 'dispatch;
                }
                l = 1;
                __do_end_18 = n;
                __do_step_18 = 1;
                if (__do_step_18 > 0 && l <= __do_end_18) || (__do_step_18 < 0 && l >= __do_end_18) {
                    __label = 1000018;
                } else {
                    __label = 2000018;
                }
            }
            1000018 => {
                pv = a[etch_f77_rt::f_idx2(ir, l, 9)];
                a[etch_f77_rt::f_idx2(ir, l, 9)] = a[etch_f77_rt::f_idx2(ic, l, 9)];
                a[etch_f77_rt::f_idx2(ic, l, 9)] = pv;
                if l > 1 {
                    __label = 140;
                    continue 'dispatch;
                }
                pv = b[etch_f77_rt::f_idx(ir)];
                b[etch_f77_rt::f_idx(ir)] = b[etch_f77_rt::f_idx(ic)];
                b[etch_f77_rt::f_idx(ic)] = pv;
                __label = 140;
            }
            140 => {
                l += __do_step_18;
                if (__do_step_18 > 0 && l <= __do_end_18) || (__do_step_18 < 0 && l >= __do_end_18) {
                    __label = 1000018;
                    continue 'dispatch;
                }
                __label = 150;
            }
            150 => {
                pv = 1.0_f32/a[etch_f77_rt::f_idx2(ic, ic, 9)];
                a[etch_f77_rt::f_idx2(ic, ic, 9)] = 1.0_f32;
                l = 1;
                __do_end_29 = n;
                __do_step_29 = 1;
                if (__do_step_29 > 0 && l <= __do_end_29) || (__do_step_29 < 0 && l >= __do_end_29) {
                    __label = 1000029;
                } else {
                    __label = 2000029;
                }
            }
            1000029 => {
                a[etch_f77_rt::f_idx2(ic, l, 9)] = a[etch_f77_rt::f_idx2(ic, l, 9)]*pv;
                if l > 1 {
                    __label = 160;
                    continue 'dispatch;
                }
                b[etch_f77_rt::f_idx(ic)] = b[etch_f77_rt::f_idx(ic)]*pv;
                __label = 160;
            }
            160 => {
                l += __do_step_29;
                if (__do_step_29 > 0 && l <= __do_end_29) || (__do_step_29 < 0 && l >= __do_end_29) {
                    __label = 1000029;
                    continue 'dispatch;
                }
                __label = 2000029;
            }
            2000029 => {
                l1 = 1;
                __do_end_34 = n;
                __do_step_34 = 1;
                if (__do_step_34 > 0 && l1 <= __do_end_34) || (__do_step_34 < 0 && l1 >= __do_end_34) {
                    __label = 1000034;
                } else {
                    __label = 2000034;
                }
            }
            1000034 => {
                if l1 == ic {
                    __label = 180;
                    continue 'dispatch;
                }
                pv = a[etch_f77_rt::f_idx2(l1, ic, 9)];
                a[etch_f77_rt::f_idx2(l1, ic, 9)] = 0.0_f32;
                l = 1;
                let __do_end_43 = n;
                let __do_step_43 = 1;
                while (__do_step_43 > 0 && l <= __do_end_43) || (__do_step_43 < 0 && l >= __do_end_43) {
                    a[etch_f77_rt::f_idx2(l1, l, 9)] = a[etch_f77_rt::f_idx2(l1, l, 9)]-a[etch_f77_rt::f_idx2(ic, l, 9)]*pv;
                    l += __do_step_43;
                }
                b[etch_f77_rt::f_idx(l1)] = b[etch_f77_rt::f_idx(l1)]-b[etch_f77_rt::f_idx(ic)]*pv;
                __label = 180;
            }
            180 => {
                l1 += __do_step_34;
                if (__do_step_34 > 0 && l1 <= __do_end_34) || (__do_step_34 < 0 && l1 >= __do_end_34) {
                    __label = 1000034;
                    continue 'dispatch;
                }
                __label = 2000034;
            }
            2000034 => {
                __label = 110;
                continue 'dispatch;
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
    fn alg30_matches_gfortran_oracle_bit_exact() {
        let mut out = String::new();
        // ---- CASE 1 ----
        {
            let mut a_a: Vec<f32> = vec![0.0f32; 2048];
            a_a[0] = -1.250000_f32;
            a_a[1] = -1.000000_f32;
            a_a[2] = -1.750000_f32;
            a_a[3] = 2.000000_f32;
            a_a[4] = -3.000000_f32;
            a_a[5] = 2.750000_f32;
            a_a[6] = 2.750000_f32;
            a_a[7] = -2.750000_f32;
            a_a[8] = 1.250000_f32;
            a_a[9] = 2.000000_f32;
            a_a[10] = 2.000000_f32;
            a_a[11] = 2.750000_f32;
            a_a[12] = -0.750000_f32;
            a_a[13] = 1.250000_f32;
            a_a[14] = -1.500000_f32;
            a_a[15] = 1.250000_f32;
            a_a[16] = -3.000000_f32;
            a_a[17] = 0.500000_f32;
            a_a[18] = -0.250000_f32;
            a_a[19] = -1.500000_f32;
            a_a[20] = 1.250000_f32;
            a_a[21] = 0.250000_f32;
            a_a[22] = -1.500000_f32;
            a_a[23] = 3.750000_f32;
            a_a[24] = -0.750000_f32;
            a_a[25] = -1.500000_f32;
            a_a[26] = -0.250000_f32;
            a_a[27] = 0.250000_f32;
            a_a[28] = -3.500000_f32;
            a_a[29] = 2.250000_f32;
            a_a[30] = -0.750000_f32;
            a_a[31] = -0.250000_f32;
            let mut a_b: [f32; 9] = [0.0f32; 9];
            a_b[0] = -0.250000_f32;
            a_b[1] = 1.500000_f32;
            a_b[2] = -1.250000_f32;
            a_b[3] = -3.250000_f32;
            a_b[4] = -3.750000_f32;
            a_b[5] = 2.500000_f32;
            a_b[6] = 3.000000_f32;
            a_b[7] = 0.500000_f32;
            a_b[8] = 3.750000_f32;
            alg30(&mut a_a, &mut a_b);
            out.push_str(&format!("CASE {:2}\n", 1));
            for (idx0, &val) in a_a.iter().enumerate() {
                if val == 0.0_f32 { continue; }
                out.push_str(&format!("       A({:4})={:08X}\n", idx0 + 1, val.to_bits()));
            }
            for (idx0, &val) in a_b.iter().enumerate() {
                out.push_str(&format!("       B({:4})={:08X}\n", idx0 + 1, val.to_bits()));
            }
        }
        // ---- CASE 2 ----
        {
            let mut a_a: Vec<f32> = vec![0.0f32; 2048];
            a_a[0] = 0.000000_f32;
            a_a[1] = 0.000000_f32;
            a_a[2] = 0.000000_f32;
            a_a[3] = -3.250000_f32;
            a_a[4] = -1.500000_f32;
            a_a[5] = 2.750000_f32;
            a_a[6] = -1.000000_f32;
            a_a[7] = -2.000000_f32;
            a_a[8] = -3.500000_f32;
            a_a[9] = -1.250000_f32;
            a_a[10] = 3.000000_f32;
            a_a[11] = 1.250000_f32;
            a_a[12] = -2.250000_f32;
            a_a[13] = 3.000000_f32;
            a_a[14] = -0.750000_f32;
            a_a[15] = 3.750000_f32;
            a_a[16] = 2.500000_f32;
            a_a[17] = 2.750000_f32;
            a_a[18] = -1.500000_f32;
            a_a[19] = 3.750000_f32;
            a_a[20] = 3.000000_f32;
            a_a[21] = -2.750000_f32;
            a_a[22] = -3.000000_f32;
            a_a[23] = -0.750000_f32;
            a_a[24] = 1.250000_f32;
            a_a[25] = 1.250000_f32;
            a_a[26] = -0.250000_f32;
            a_a[27] = 3.250000_f32;
            a_a[28] = -0.500000_f32;
            a_a[29] = -1.250000_f32;
            a_a[30] = -2.000000_f32;
            a_a[31] = 2.750000_f32;
            let mut a_b: [f32; 9] = [0.0f32; 9];
            a_b[0] = 0.000000_f32;
            a_b[1] = 0.000000_f32;
            a_b[2] = 0.000000_f32;
            a_b[3] = 2.250000_f32;
            a_b[4] = 2.750000_f32;
            a_b[5] = 0.250000_f32;
            a_b[6] = -1.250000_f32;
            a_b[7] = 3.250000_f32;
            a_b[8] = 0.000000_f32;
            alg30(&mut a_a, &mut a_b);
            out.push_str(&format!("CASE {:2}\n", 2));
            for (idx0, &val) in a_a.iter().enumerate() {
                if val == 0.0_f32 { continue; }
                out.push_str(&format!("       A({:4})={:08X}\n", idx0 + 1, val.to_bits()));
            }
            for (idx0, &val) in a_b.iter().enumerate() {
                out.push_str(&format!("       B({:4})={:08X}\n", idx0 + 1, val.to_bits()));
            }
        }
        // ---- CASE 3 ----
        {
            let mut a_a: Vec<f32> = vec![0.0f32; 2048];
            a_a[0] = -3.000000_f32;
            a_a[1] = 0.750000_f32;
            a_a[2] = 2.750000_f32;
            a_a[3] = -0.500000_f32;
            a_a[4] = -0.500000_f32;
            a_a[5] = -3.500000_f32;
            a_a[6] = 2.000000_f32;
            a_a[7] = -3.500000_f32;
            a_a[8] = 1.250000_f32;
            a_a[9] = -2.000000_f32;
            a_a[10] = 2.500000_f32;
            a_a[11] = -2.000000_f32;
            a_a[12] = 3.000000_f32;
            a_a[13] = 1.500000_f32;
            a_a[14] = 3.250000_f32;
            a_a[15] = 0.250000_f32;
            a_a[16] = 0.250000_f32;
            a_a[17] = 0.750000_f32;
            a_a[18] = -2.500000_f32;
            a_a[19] = -1.750000_f32;
            a_a[20] = 1.000000_f32;
            a_a[21] = 1.250000_f32;
            a_a[22] = -2.750000_f32;
            a_a[23] = -3.500000_f32;
            a_a[24] = -1.250000_f32;
            a_a[25] = 2.500000_f32;
            a_a[26] = -2.000000_f32;
            a_a[27] = -2.000000_f32;
            a_a[28] = 2.000000_f32;
            a_a[29] = 1.000000_f32;
            a_a[30] = 1.250000_f32;
            a_a[31] = 3.250000_f32;
            let mut a_b: [f32; 9] = [0.0f32; 9];
            a_b[0] = 3.250000_f32;
            a_b[1] = 1.750000_f32;
            a_b[2] = 1.250000_f32;
            a_b[3] = 2.500000_f32;
            a_b[4] = 0.750000_f32;
            a_b[5] = 0.500000_f32;
            a_b[6] = 1.000000_f32;
            a_b[7] = 2.500000_f32;
            a_b[8] = 3.000000_f32;
            alg30(&mut a_a, &mut a_b);
            out.push_str(&format!("CASE {:2}\n", 3));
            for (idx0, &val) in a_a.iter().enumerate() {
                if val == 0.0_f32 { continue; }
                out.push_str(&format!("       A({:4})={:08X}\n", idx0 + 1, val.to_bits()));
            }
            for (idx0, &val) in a_b.iter().enumerate() {
                out.push_str(&format!("       B({:4})={:08X}\n", idx0 + 1, val.to_bits()));
            }
        }
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/alg30.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
