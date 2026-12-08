//! Port of `vendor/nastran95/mis/cdetm2.f` (`SUBROUTINE CDETM2`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

#[allow(unused_mut, unused_variables, unused_assignments, unused_parens, clippy::all)]
/// Port of Fortran `SUBROUTINE CDETM2`.
pub fn cdetm2(p: &[f64], d: &[f64], ip: &[i32], pr: &mut [f64], pi: &mut [f64], dr: &mut [f64], di: &mut [f64], ips1: &mut [i32]) {
    let mut __eq_0 = etch_f77_rt::WordBuf::new(16);
    let mut d1d2: f32 = 0.0f32;
    let mut d1d3: f32 = 0.0f32;
    let mut d2d3: f32 = 0.0f32;
    let mut d4: f64 = 0.0f64;
    let mut i: i32 = 0i32;
    let mut ips: [i32; 3] = [0i32; 3];
    let mut is1: i32 = 0i32;
    let mut is2: i32 = 0i32;
    let mut isret: i32 = 0i32;
    let mut k: i32 = 0i32;
    let mut nx: i32 = 0i32;
    let mut __do_end_17: i32 = 0;
    let mut __do_step_17: i32 = 1;
    let mut __label: i32 = 0;
    'dispatch: loop {
        match __label {
            0 => {
                __eq_0.set_f64(1, d[etch_f77_rt::f_idx(1)]*d[etch_f77_rt::f_idx(1)] + d[etch_f77_rt::f_idx(2)]*d[etch_f77_rt::f_idx(2)]);
                __eq_0.set_f64(3, d[etch_f77_rt::f_idx(3)]*d[etch_f77_rt::f_idx(3)] + d[etch_f77_rt::f_idx(4)]*d[etch_f77_rt::f_idx(4)]);
                __eq_0.set_f64(5, d[etch_f77_rt::f_idx(5)]*d[etch_f77_rt::f_idx(5)] + d[etch_f77_rt::f_idx(6)]*d[etch_f77_rt::f_idx(6)]);
                i = 1;
                let __do_end_13 = 3;
                let __do_step_13 = 1;
                while (__do_step_13 > 0 && i <= __do_end_13) || (__do_step_13 < 0 && i >= __do_end_13) {
                    { let __idx = 1 + (((i) - 1)) * 2; let __val = f64::sqrt(__eq_0.get_f64(1 + (((i) - 1)) * 2)); __eq_0.set_f64(__idx, __val); }
                    i = i + __do_step_13;
                }
                i = 2;
                let __do_end_16 = 6;
                let __do_step_16 = 2;
                while (__do_step_16 > 0 && i <= __do_end_16) || (__do_step_16 < 0 && i >= __do_end_16) {
                    k = i/2;
                    ips[etch_f77_rt::f_idx(k)] = ip[etch_f77_rt::f_idx(i)];
                    ips1[etch_f77_rt::f_idx(k)] = ip[etch_f77_rt::f_idx(i)];
                    i = i + __do_step_16;
                }
                i = 1;
                let __do_end_24 = 3;
                let __do_step_24 = 1;
                while (__do_step_24 > 0 && i <= __do_end_24) || (__do_step_24 < 0 && i >= __do_end_24) {
                    pr[etch_f77_rt::f_idx(i)] = p[etch_f77_rt::f_idx(2*i-1)];
                    pi[etch_f77_rt::f_idx(i)] = p[etch_f77_rt::f_idx(2*i)];
                    dr[etch_f77_rt::f_idx(i)] = d[etch_f77_rt::f_idx(2*i-1)];
                    di[etch_f77_rt::f_idx(i)] = d[etch_f77_rt::f_idx(2*i)];
                    i = i + __do_step_24;
                }
                i = 1;
                __do_end_17 = 3;
                __do_step_17 = 1;
                if (__do_step_17 > 0 && i <= __do_end_17) || (__do_step_17 < 0 && i >= __do_end_17) {
                    __label = 1000017;
                } else {
                    __label = 2000017;
                }
            }
            1000017 => {
                __label = 40;
            }
            40 => {
                if __eq_0.get_f64(1 + (((i) - 1)) * 2) > 10.0e0_f64 {
                    __label = 60;
                    continue 'dispatch;
                }
                __label = 50;
            }
            50 => {
                if __eq_0.get_f64(1 + (((i) - 1)) * 2) < 1.0e0_f64 {
                    __label = 70;
                    continue 'dispatch;
                }
                __label = 80;
                continue 'dispatch;
            }
            60 => {
                { let __idx = 1 + (((i) - 1)) * 2; let __val = __eq_0.get_f64(1 + (((i) - 1)) * 2)*0.1e0_f64; __eq_0.set_f64(__idx, __val); }
                ips[etch_f77_rt::f_idx(i)] = ips[etch_f77_rt::f_idx(i)] + 1;
                __label = 40;
                continue 'dispatch;
            }
            70 => {
                { let __idx = 1 + (((i) - 1)) * 2; let __val = __eq_0.get_f64(1 + (((i) - 1)) * 2)*10.0e0_f64; __eq_0.set_f64(__idx, __val); }
                ips[etch_f77_rt::f_idx(i)] = ips[etch_f77_rt::f_idx(i)] - 1;
                __label = 50;
                continue 'dispatch;
            }
            80 => {
                i = i + __do_step_17;
                if (__do_step_17 > 0 && i <= __do_end_17) || (__do_step_17 < 0 && i >= __do_end_17) {
                    __label = 1000017;
                    continue 'dispatch;
                }
                __label = 2000017;
            }
            2000017 => {
                // START COMPARISON TESTS
                if ips[etch_f77_rt::f_idx(1)] > ips[etch_f77_rt::f_idx(2)] && ips[etch_f77_rt::f_idx(2)] > ips[etch_f77_rt::f_idx(3)] {
                    __label = 190;
                    continue 'dispatch;
                }
                if ips[etch_f77_rt::f_idx(1)] > ips[etch_f77_rt::f_idx(2)] && ips[etch_f77_rt::f_idx(1)] > ips[etch_f77_rt::f_idx(3)] {
                    __label = 160;
                    continue 'dispatch;
                }
                match etch_f77_rt::arith_cmp(ips[etch_f77_rt::f_idx(2)]-ips[etch_f77_rt::f_idx(3)]) {
                    -1 => { __label = 100; }
                    0 => { __label = 90; }
                    _ => { __label = 130; }
                }
                continue 'dispatch;
            }
            90 => {
                if __eq_0.get_f64(3) >= __eq_0.get_f64(5) {
                    __label = 130;
                    continue 'dispatch;
                }
                __label = 100;
            }
            100 => {
                match etch_f77_rt::arith_cmp(ips[etch_f77_rt::f_idx(1)]-ips[etch_f77_rt::f_idx(3)]) {
                    -1 => { __label = 120; }
                    0 => { __label = 110; }
                    _ => { __label = 160; }
                }
                continue 'dispatch;
            }
            110 => {
                if __eq_0.get_f64(1) >= __eq_0.get_f64(5) {
                    __label = 160;
                    continue 'dispatch;
                }
                __label = 120;
            }
            120 => {
                is1 = 1;
                is2 = 3;
                isret = 160;
                __label = 200;
                continue 'dispatch;
            }
            130 => {
                match etch_f77_rt::arith_cmp(ips[etch_f77_rt::f_idx(1)]-ips[etch_f77_rt::f_idx(2)]) {
                    -1 => { __label = 150; }
                    0 => { __label = 140; }
                    _ => { __label = 160; }
                }
                continue 'dispatch;
            }
            140 => {
                if __eq_0.get_f64(1) >= __eq_0.get_f64(3) {
                    __label = 160;
                    continue 'dispatch;
                }
                __label = 150;
            }
            150 => {
                is1 = 1;
                is2 = 2;
                isret = 160;
                __label = 200;
                continue 'dispatch;
            }
            160 => {
                match etch_f77_rt::arith_cmp(ips[etch_f77_rt::f_idx(2)]-ips[etch_f77_rt::f_idx(3)]) {
                    -1 => { __label = 180; }
                    0 => { __label = 170; }
                    _ => { __label = 190; }
                }
                continue 'dispatch;
            }
            170 => {
                if __eq_0.get_f64(3) >= __eq_0.get_f64(5) {
                    __label = 190;
                    continue 'dispatch;
                }
                __label = 180;
            }
            180 => {
                is1 = 2;
                is2 = 3;
                isret = 190;
                __label = 200;
                continue 'dispatch;
            }
            190 => {
                return;
            }
            200 => {
                // SWITCHES VALUES ON IS1, IS2
                nx = ips[etch_f77_rt::f_idx(is1)];
                ips[etch_f77_rt::f_idx(is1)] = ips[etch_f77_rt::f_idx(is2)];
                ips[etch_f77_rt::f_idx(is2)] = nx;
                nx = ips1[etch_f77_rt::f_idx(is1)];
                ips1[etch_f77_rt::f_idx(is1)] = ips1[etch_f77_rt::f_idx(is2)];
                ips1[etch_f77_rt::f_idx(is2)] = nx;
                d4 = pr[etch_f77_rt::f_idx(is1)];
                pr[etch_f77_rt::f_idx(is1)] = pr[etch_f77_rt::f_idx(is2)];
                pr[etch_f77_rt::f_idx(is2)] = d4;
                d4 = pi[etch_f77_rt::f_idx(is1)];
                pi[etch_f77_rt::f_idx(is1)] = pi[etch_f77_rt::f_idx(is2)];
                pi[etch_f77_rt::f_idx(is2)] = d4;
                d4 = dr[etch_f77_rt::f_idx(is1)];
                dr[etch_f77_rt::f_idx(is1)] = dr[etch_f77_rt::f_idx(is2)];
                dr[etch_f77_rt::f_idx(is2)] = d4;
                d4 = di[etch_f77_rt::f_idx(is1)];
                di[etch_f77_rt::f_idx(is1)] = di[etch_f77_rt::f_idx(is2)];
                di[etch_f77_rt::f_idx(is2)] = d4;
                d4 = __eq_0.get_f64(1 + (((is1) - 1)) * 2);
                { let __idx = 1 + (((is1) - 1)) * 2; let __val = __eq_0.get_f64(1 + (((is2) - 1)) * 2); __eq_0.set_f64(__idx, __val); }
                __eq_0.set_f64(1 + (((is2) - 1)) * 2, d4);
                __label = isret;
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
    fn cdetm2_matches_gfortran_oracle_bit_exact() {
        let mut out = String::new();
        // ---- CASE 1 ----
        {
            let mut a_p: [f64; 6] = [1.0_f64; 6];
            a_p[0] = 0.250000_f64;
            a_p[1] = 2.000000_f64;
            a_p[2] = -1.500000_f64;
            a_p[3] = 2.750000_f64;
            a_p[4] = 0.750000_f64;
            a_p[5] = 2.500000_f64;
            let mut a_d: [f64; 6] = [1.0_f64; 6];
            a_d[0] = 3.000000_f64;
            a_d[1] = -0.500000_f64;
            a_d[2] = 1.750000_f64;
            a_d[3] = 0.250000_f64;
            a_d[4] = -3.000000_f64;
            a_d[5] = -1.500000_f64;
            let mut a_ip: [i32; 6] = [1i32; 6];
            a_ip[0] = 1i32;
            a_ip[1] = 2i32;
            a_ip[2] = 3i32;
            a_ip[3] = 4i32;
            a_ip[4] = 1i32;
            a_ip[5] = 2i32;
            let mut a_pr: [f64; 3] = [1.0_f64; 3];
            a_pr[0] = 3.750000_f64;
            a_pr[1] = 1.500000_f64;
            a_pr[2] = -1.250000_f64;
            let mut a_pi: [f64; 3] = [1.0_f64; 3];
            a_pi[0] = -3.750000_f64;
            a_pi[1] = -2.750000_f64;
            a_pi[2] = -2.000000_f64;
            let mut a_dr: [f64; 3] = [1.0_f64; 3];
            a_dr[0] = -1.000000_f64;
            a_dr[1] = 0.250000_f64;
            a_dr[2] = 1.250000_f64;
            let mut a_di: [f64; 3] = [1.0_f64; 3];
            a_di[0] = -2.250000_f64;
            a_di[1] = -2.000000_f64;
            a_di[2] = -1.000000_f64;
            let mut a_ips1: [i32; 3] = [1i32; 3];
            a_ips1[0] = 1i32;
            a_ips1[1] = 2i32;
            a_ips1[2] = 3i32;
            cdetm2(&a_p, &a_d, &a_ip, &mut a_pr, &mut a_pi, &mut a_dr, &mut a_di, &mut a_ips1);
            out.push_str(&format!("CASE {:2}\n", 1));
            for (idx0, &val) in a_pr.iter().enumerate() {
                out.push_str(&format!("      PR({:4})={:016X}\n", idx0 + 1, val.to_bits()));
            }
            for (idx0, &val) in a_pi.iter().enumerate() {
                out.push_str(&format!("      PI({:4})={:016X}\n", idx0 + 1, val.to_bits()));
            }
            for (idx0, &val) in a_dr.iter().enumerate() {
                out.push_str(&format!("      DR({:4})={:016X}\n", idx0 + 1, val.to_bits()));
            }
            for (idx0, &val) in a_di.iter().enumerate() {
                out.push_str(&format!("      DI({:4})={:016X}\n", idx0 + 1, val.to_bits()));
            }
            for (idx0, &val) in a_ips1.iter().enumerate() {
                out.push_str(&format!("    IPS1({:4})={:08X}\n", idx0 + 1, val as u32));
            }
        }
        // ---- CASE 2 ----
        {
            let mut a_p: [f64; 6] = [1.0_f64; 6];
            a_p[0] = 1.250000_f64;
            a_p[1] = -3.000000_f64;
            a_p[2] = 1.000000_f64;
            a_p[3] = 0.750000_f64;
            a_p[4] = 0.250000_f64;
            a_p[5] = -1.500000_f64;
            let mut a_d: [f64; 6] = [1.0_f64; 6];
            a_d[0] = -1.000000_f64;
            a_d[1] = 1.250000_f64;
            a_d[2] = -1.750000_f64;
            a_d[3] = 3.000000_f64;
            a_d[4] = -2.750000_f64;
            a_d[5] = -3.750000_f64;
            let mut a_ip: [i32; 6] = [1i32; 6];
            a_ip[0] = 4i32;
            a_ip[1] = 1i32;
            a_ip[2] = 2i32;
            a_ip[3] = 3i32;
            a_ip[4] = 4i32;
            a_ip[5] = 1i32;
            let mut a_pr: [f64; 3] = [1.0_f64; 3];
            a_pr[0] = -3.500000_f64;
            a_pr[1] = -1.000000_f64;
            a_pr[2] = -3.000000_f64;
            let mut a_pi: [f64; 3] = [1.0_f64; 3];
            a_pi[0] = -3.250000_f64;
            a_pi[1] = 3.000000_f64;
            a_pi[2] = 1.750000_f64;
            let mut a_dr: [f64; 3] = [1.0_f64; 3];
            a_dr[0] = 1.000000_f64;
            a_dr[1] = 2.500000_f64;
            a_dr[2] = -2.500000_f64;
            let mut a_di: [f64; 3] = [1.0_f64; 3];
            a_di[0] = 2.250000_f64;
            a_di[1] = -2.000000_f64;
            a_di[2] = -1.000000_f64;
            let mut a_ips1: [i32; 3] = [1i32; 3];
            a_ips1[0] = 4i32;
            a_ips1[1] = 1i32;
            a_ips1[2] = 2i32;
            cdetm2(&a_p, &a_d, &a_ip, &mut a_pr, &mut a_pi, &mut a_dr, &mut a_di, &mut a_ips1);
            out.push_str(&format!("CASE {:2}\n", 2));
            for (idx0, &val) in a_pr.iter().enumerate() {
                out.push_str(&format!("      PR({:4})={:016X}\n", idx0 + 1, val.to_bits()));
            }
            for (idx0, &val) in a_pi.iter().enumerate() {
                out.push_str(&format!("      PI({:4})={:016X}\n", idx0 + 1, val.to_bits()));
            }
            for (idx0, &val) in a_dr.iter().enumerate() {
                out.push_str(&format!("      DR({:4})={:016X}\n", idx0 + 1, val.to_bits()));
            }
            for (idx0, &val) in a_di.iter().enumerate() {
                out.push_str(&format!("      DI({:4})={:016X}\n", idx0 + 1, val.to_bits()));
            }
            for (idx0, &val) in a_ips1.iter().enumerate() {
                out.push_str(&format!("    IPS1({:4})={:08X}\n", idx0 + 1, val as u32));
            }
        }
        // ---- CASE 3 ----
        {
            let mut a_p: [f64; 6] = [1.0_f64; 6];
            a_p[0] = 3.750000_f64;
            a_p[1] = -3.250000_f64;
            a_p[2] = -2.750000_f64;
            a_p[3] = 2.500000_f64;
            a_p[4] = -3.250000_f64;
            a_p[5] = 3.250000_f64;
            let mut a_d: [f64; 6] = [1.0_f64; 6];
            a_d[0] = -1.500000_f64;
            a_d[1] = 2.750000_f64;
            a_d[2] = -0.750000_f64;
            a_d[3] = -2.000000_f64;
            a_d[4] = 2.750000_f64;
            a_d[5] = -3.000000_f64;
            let mut a_ip: [i32; 6] = [1i32; 6];
            a_ip[0] = 3i32;
            a_ip[1] = 4i32;
            a_ip[2] = 1i32;
            a_ip[3] = 2i32;
            a_ip[4] = 3i32;
            a_ip[5] = 4i32;
            let mut a_pr: [f64; 3] = [1.0_f64; 3];
            a_pr[0] = 3.000000_f64;
            a_pr[1] = 3.500000_f64;
            a_pr[2] = 2.500000_f64;
            let mut a_pi: [f64; 3] = [1.0_f64; 3];
            a_pi[0] = -3.750000_f64;
            a_pi[1] = -1.750000_f64;
            a_pi[2] = 1.750000_f64;
            let mut a_dr: [f64; 3] = [1.0_f64; 3];
            a_dr[0] = -1.000000_f64;
            a_dr[1] = 1.250000_f64;
            a_dr[2] = -3.500000_f64;
            let mut a_di: [f64; 3] = [1.0_f64; 3];
            a_di[0] = -3.500000_f64;
            a_di[1] = -1.250000_f64;
            a_di[2] = -0.750000_f64;
            let mut a_ips1: [i32; 3] = [1i32; 3];
            a_ips1[0] = 3i32;
            a_ips1[1] = 4i32;
            a_ips1[2] = 1i32;
            cdetm2(&a_p, &a_d, &a_ip, &mut a_pr, &mut a_pi, &mut a_dr, &mut a_di, &mut a_ips1);
            out.push_str(&format!("CASE {:2}\n", 3));
            for (idx0, &val) in a_pr.iter().enumerate() {
                out.push_str(&format!("      PR({:4})={:016X}\n", idx0 + 1, val.to_bits()));
            }
            for (idx0, &val) in a_pi.iter().enumerate() {
                out.push_str(&format!("      PI({:4})={:016X}\n", idx0 + 1, val.to_bits()));
            }
            for (idx0, &val) in a_dr.iter().enumerate() {
                out.push_str(&format!("      DR({:4})={:016X}\n", idx0 + 1, val.to_bits()));
            }
            for (idx0, &val) in a_di.iter().enumerate() {
                out.push_str(&format!("      DI({:4})={:016X}\n", idx0 + 1, val.to_bits()));
            }
            for (idx0, &val) in a_ips1.iter().enumerate() {
                out.push_str(&format!("    IPS1({:4})={:08X}\n", idx0 + 1, val as u32));
            }
        }
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/cdetm2.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
