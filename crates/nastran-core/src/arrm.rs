//! Port of `vendor/nastran95/mis/arrm.f` (`SUBROUTINE ARRM`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

#[allow(unused_mut, unused_variables, unused_assignments, clippy::all)]
/// Port of Fortran `SUBROUTINE ARRM`.
pub fn arrm(p: &mut [f64], d: &mut [f64], nd: &mut [i32]) {
    let mut dx: f64 = 0.0f64;
    let mut i: i32 = 0i32;
    let mut nx: i32 = 0i32;
    let mut px: f64 = 0.0f64;
    let mut __do_end_0: i32 = 0;
    let mut __do_step_0: i32 = 1;
    let mut __label: i32 = 0;
    'dispatch: loop {
        match __label {
            0 => {
                i = 1;
                __do_end_0 = 3;
                __do_step_0 = 1;
                if (__do_step_0 > 0 && i <= __do_end_0) || (__do_step_0 < 0 && i >= __do_end_0) {
                    __label = 1000000;
                } else {
                    __label = 2000000;
                }
            }
            1000000 => {
                if d[etch_f77_rt::f_idx(i)] == 0.0e0_f64 {
                    __label = 30;
                    continue 'dispatch;
                }
                __label = 10;
            }
            10 => {
                if f64::abs(d[etch_f77_rt::f_idx(i)]) >= 1.0 {
                    __label = 20;
                    continue 'dispatch;
                }
                d[etch_f77_rt::f_idx(i)] = d[etch_f77_rt::f_idx(i)]*10.0_f64;
                nd[etch_f77_rt::f_idx(i)] = nd[etch_f77_rt::f_idx(i)]-1;
                __label = 10;
                continue 'dispatch;
            }
            20 => {
                if f64::abs(d[etch_f77_rt::f_idx(i)]) < 10.0 {
                    __label = 30;
                    continue 'dispatch;
                }
                d[etch_f77_rt::f_idx(i)] = d[etch_f77_rt::f_idx(i)]*0.1_f64;
                nd[etch_f77_rt::f_idx(i)] = nd[etch_f77_rt::f_idx(i)]+1;
                __label = 20;
                continue 'dispatch;
            }
            30 => {
                i = i + __do_step_0;
                if (__do_step_0 > 0 && i <= __do_end_0) || (__do_step_0 < 0 && i >= __do_end_0) {
                    __label = 1000000;
                    continue 'dispatch;
                }
                __label = 2000000;
            }
            2000000 => {
                if nd[etch_f77_rt::f_idx(1)] > nd[etch_f77_rt::f_idx(2)] && nd[etch_f77_rt::f_idx(2)] > nd[etch_f77_rt::f_idx(3)] {
                    return;
                }
                if nd[etch_f77_rt::f_idx(1)] > nd[etch_f77_rt::f_idx(2)] && nd[etch_f77_rt::f_idx(1)] > nd[etch_f77_rt::f_idx(3)] {
                    __label = 110;
                    continue 'dispatch;
                }
                match etch_f77_rt::arith_cmp(nd[etch_f77_rt::f_idx(2)] - nd[etch_f77_rt::f_idx(3)]) {
                    -1 => { __label = 50; }
                    0 => { __label = 40; }
                    _ => { __label = 80; }
                }
                continue 'dispatch;
            }
            40 => {
                if f64::abs(d[etch_f77_rt::f_idx(2)]) >= f64::abs(d[etch_f77_rt::f_idx(3)]) {
                    __label = 80;
                    continue 'dispatch;
                }
                __label = 50;
            }
            50 => {
                match etch_f77_rt::arith_cmp(nd[etch_f77_rt::f_idx(1)] - nd[etch_f77_rt::f_idx(3)]) {
                    -1 => { __label = 70; }
                    0 => { __label = 60; }
                    _ => { __label = 110; }
                }
                continue 'dispatch;
            }
            60 => {
                if f64::abs(d[etch_f77_rt::f_idx(1)]) >= f64::abs(d[etch_f77_rt::f_idx(3)]) {
                    __label = 110;
                    continue 'dispatch;
                }
                __label = 70;
            }
            70 => {
                nx = nd[etch_f77_rt::f_idx(1)];
                dx = d[etch_f77_rt::f_idx(1)];
                px = p[etch_f77_rt::f_idx(1)];
                nd[etch_f77_rt::f_idx(1)] = nd[etch_f77_rt::f_idx(3)];
                d[etch_f77_rt::f_idx(1)] = d[etch_f77_rt::f_idx(3)];
                p[etch_f77_rt::f_idx(1)] = p[etch_f77_rt::f_idx(3)];
                nd[etch_f77_rt::f_idx(3)] = nx;
                d[etch_f77_rt::f_idx(3)] = dx;
                p[etch_f77_rt::f_idx(3)] = px;
                __label = 110;
                continue 'dispatch;
            }
            80 => {
                match etch_f77_rt::arith_cmp(nd[etch_f77_rt::f_idx(1)] - nd[etch_f77_rt::f_idx(2)]) {
                    -1 => { __label = 100; }
                    0 => { __label = 90; }
                    _ => { __label = 110; }
                }
                continue 'dispatch;
            }
            90 => {
                if f64::abs(d[etch_f77_rt::f_idx(1)]) >= f64::abs(d[etch_f77_rt::f_idx(2)]) {
                    __label = 110;
                    continue 'dispatch;
                }
                __label = 100;
            }
            100 => {
                nx = nd[etch_f77_rt::f_idx(1)];
                dx = d[etch_f77_rt::f_idx(1)];
                px = p[etch_f77_rt::f_idx(1)];
                nd[etch_f77_rt::f_idx(1)] = nd[etch_f77_rt::f_idx(2)];
                d[etch_f77_rt::f_idx(1)] = d[etch_f77_rt::f_idx(2)];
                p[etch_f77_rt::f_idx(1)] = p[etch_f77_rt::f_idx(2)];
                nd[etch_f77_rt::f_idx(2)] = nx;
                d[etch_f77_rt::f_idx(2)] = dx;
                p[etch_f77_rt::f_idx(2)] = px;
                __label = 110;
            }
            110 => {
                match etch_f77_rt::arith_cmp(nd[etch_f77_rt::f_idx(2)] - nd[etch_f77_rt::f_idx(3)]) {
                    -1 => { __label = 130; }
                    0 => { __label = 120; }
                    _ => { __label = 140; }
                }
                continue 'dispatch;
            }
            120 => {
                if f64::abs(d[etch_f77_rt::f_idx(2)]) >= f64::abs(d[etch_f77_rt::f_idx(3)]) {
                    return;
                }
                __label = 130;
            }
            130 => {
                nx = nd[etch_f77_rt::f_idx(2)];
                dx = d[etch_f77_rt::f_idx(2)];
                px = p[etch_f77_rt::f_idx(2)];
                nd[etch_f77_rt::f_idx(2)] = nd[etch_f77_rt::f_idx(3)];
                d[etch_f77_rt::f_idx(2)] = d[etch_f77_rt::f_idx(3)];
                p[etch_f77_rt::f_idx(2)] = p[etch_f77_rt::f_idx(3)];
                nd[etch_f77_rt::f_idx(3)] = nx;
                d[etch_f77_rt::f_idx(3)] = dx;
                p[etch_f77_rt::f_idx(3)] = px;
                __label = 140;
            }
            140 => {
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
    fn arrm_matches_gfortran_oracle_bit_exact() {
        let mut out = String::new();
        // ---- CASE 1 ----
        {
            let mut a_p: [f64; 3] = [0.0f64; 3];
            a_p[0] = -3.500000_f64;
            a_p[1] = -0.250000_f64;
            a_p[2] = -2.750000_f64;
            let mut a_d: [f64; 3] = [0.0f64; 3];
            a_d[0] = 2.000000_f64;
            a_d[1] = 3.750000_f64;
            a_d[2] = -3.250000_f64;
            let mut a_nd: [i32; 3] = [0i32; 3];
            a_nd[0] = 12i32;
            a_nd[1] = -8i32;
            a_nd[2] = -9i32;
            arrm(&mut a_p, &mut a_d, &mut a_nd);
            out.push_str(&format!("CASE {:2}\n", 1));
            for (idx0, &val) in a_p.iter().enumerate() {
                out.push_str(&format!("       P({:4})={:016X}\n", idx0 + 1, val.to_bits()));
            }
            for (idx0, &val) in a_d.iter().enumerate() {
                out.push_str(&format!("       D({:4})={:016X}\n", idx0 + 1, val.to_bits()));
            }
            for (idx0, &val) in a_nd.iter().enumerate() {
                out.push_str(&format!("      ND({:4})={:08X}\n", idx0 + 1, val as u32));
            }
        }
        // ---- CASE 2 ----
        {
            let mut a_p: [f64; 3] = [0.0f64; 3];
            a_p[0] = 0.000000_f64;
            a_p[1] = 0.000000_f64;
            a_p[2] = 0.000000_f64;
            let mut a_d: [f64; 3] = [0.0f64; 3];
            a_d[0] = 0.000000_f64;
            a_d[1] = 0.000000_f64;
            a_d[2] = 0.000000_f64;
            let mut a_nd: [i32; 3] = [0i32; 3];
            a_nd[0] = -9i32;
            a_nd[1] = 12i32;
            a_nd[2] = 8i32;
            arrm(&mut a_p, &mut a_d, &mut a_nd);
            out.push_str(&format!("CASE {:2}\n", 2));
            for (idx0, &val) in a_p.iter().enumerate() {
                out.push_str(&format!("       P({:4})={:016X}\n", idx0 + 1, val.to_bits()));
            }
            for (idx0, &val) in a_d.iter().enumerate() {
                out.push_str(&format!("       D({:4})={:016X}\n", idx0 + 1, val.to_bits()));
            }
            for (idx0, &val) in a_nd.iter().enumerate() {
                out.push_str(&format!("      ND({:4})={:08X}\n", idx0 + 1, val as u32));
            }
        }
        // ---- CASE 3 ----
        {
            let mut a_p: [f64; 3] = [0.0f64; 3];
            a_p[0] = 1.750000_f64;
            a_p[1] = -3.000000_f64;
            a_p[2] = -2.000000_f64;
            let mut a_d: [f64; 3] = [0.0f64; 3];
            a_d[0] = 1.250000_f64;
            a_d[1] = 1.250000_f64;
            a_d[2] = -2.500000_f64;
            let mut a_nd: [i32; 3] = [0i32; 3];
            a_nd[0] = -10i32;
            a_nd[1] = 4i32;
            a_nd[2] = -2i32;
            arrm(&mut a_p, &mut a_d, &mut a_nd);
            out.push_str(&format!("CASE {:2}\n", 3));
            for (idx0, &val) in a_p.iter().enumerate() {
                out.push_str(&format!("       P({:4})={:016X}\n", idx0 + 1, val.to_bits()));
            }
            for (idx0, &val) in a_d.iter().enumerate() {
                out.push_str(&format!("       D({:4})={:016X}\n", idx0 + 1, val.to_bits()));
            }
            for (idx0, &val) in a_nd.iter().enumerate() {
                out.push_str(&format!("      ND({:4})={:08X}\n", idx0 + 1, val as u32));
            }
        }
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/arrm.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
