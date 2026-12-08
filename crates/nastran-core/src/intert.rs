//! Port of `vendor/nastran95/mis/intert.f` (`SUBROUTINE INTERT`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

#[allow(unused_mut, unused_variables, unused_assignments, clippy::all)]
/// Port of Fortran `SUBROUTINE INTERT`.
pub fn intert(nl: i32, nl1: i32, nl2: i32, nm: i32, ajj: &mut [f32], ta: &[f32]) {
    let mut fract: f32 = 0.0f32;
    let mut i: i32 = 0i32;
    let mut n: i32 = 0i32;
    let mut n1: i32 = 0i32;
    let mut n2: i32 = 0i32;
    let mut t: f32 = 0.0f32;
    let mut t1: f32 = 0.0f32;
    let mut t2: f32 = 0.0f32;
    t1 = ta[etch_f77_rt::f_idx(nl1)];
    t2 = ta[etch_f77_rt::f_idx(nl2)];
    t = ta[etch_f77_rt::f_idx(nl)];
    n1 = nm *(nl1-1);
    n2 = nm *(nl2-1);
    n = nm*(nl -1);
    fract = (t-t1) / (t2 -t1);
    i = 1;
    let __do_end_12 = nm;
    let __do_step_12 = 1;
    while (__do_step_12 > 0 && i <= __do_end_12) || (__do_step_12 < 0 && i >= __do_end_12) {
        ajj[etch_f77_rt::f_idx(i+n)] = ajj[etch_f77_rt::f_idx(i+n1)] + fract *(ajj[etch_f77_rt::f_idx(i+n2)] - ajj[etch_f77_rt::f_idx(i+n1)]);
        i = i + __do_step_12;
    }
    return;
}

#[cfg(test)]
#[allow(unused_mut)]
mod rusty_parity_tests {
    use super::*;

    #[test]
    fn intert_matches_gfortran_oracle_bit_exact() {
        let mut out = String::new();
        // ---- CASE 1 ----
        {
            let mut a_nl: i32 = 5i32;
            let mut a_nl1: i32 = 5i32;
            let mut a_nl2: i32 = 4i32;
            let mut a_nm: i32 = 3i32;
            let mut a_ajj: Vec<f32> = vec![0.0f32; 2048];
            a_ajj[0] = 3.000000_f32;
            a_ajj[1] = 3.750000_f32;
            a_ajj[2] = 0.500000_f32;
            a_ajj[3] = 2.000000_f32;
            a_ajj[4] = 3.250000_f32;
            a_ajj[5] = -1.750000_f32;
            a_ajj[6] = -2.000000_f32;
            a_ajj[7] = 1.000000_f32;
            a_ajj[8] = 2.250000_f32;
            a_ajj[9] = 3.000000_f32;
            a_ajj[10] = 0.750000_f32;
            a_ajj[11] = -2.500000_f32;
            a_ajj[12] = -2.000000_f32;
            a_ajj[13] = 3.250000_f32;
            a_ajj[14] = -1.750000_f32;
            a_ajj[15] = -1.500000_f32;
            a_ajj[16] = -2.250000_f32;
            a_ajj[17] = -1.250000_f32;
            a_ajj[18] = -1.750000_f32;
            a_ajj[19] = 2.750000_f32;
            a_ajj[20] = 3.250000_f32;
            a_ajj[21] = 1.500000_f32;
            a_ajj[22] = 3.250000_f32;
            a_ajj[23] = 2.250000_f32;
            a_ajj[24] = 2.000000_f32;
            a_ajj[25] = -1.500000_f32;
            a_ajj[26] = -2.000000_f32;
            a_ajj[27] = 2.500000_f32;
            a_ajj[28] = -0.250000_f32;
            a_ajj[29] = -3.750000_f32;
            a_ajj[30] = -3.250000_f32;
            a_ajj[31] = 1.750000_f32;
            let mut a_ta: Vec<f32> = vec![0.0f32; 2048];
            a_ta[0] = 0.250000_f32;
            a_ta[1] = -1.750000_f32;
            a_ta[2] = 2.250000_f32;
            a_ta[3] = -1.500000_f32;
            a_ta[4] = 2.250000_f32;
            a_ta[5] = 3.500000_f32;
            a_ta[6] = 2.500000_f32;
            a_ta[7] = 0.250000_f32;
            a_ta[8] = -1.750000_f32;
            a_ta[9] = -2.000000_f32;
            a_ta[10] = 1.000000_f32;
            a_ta[11] = 2.750000_f32;
            a_ta[12] = -2.750000_f32;
            a_ta[13] = -0.250000_f32;
            a_ta[14] = 1.500000_f32;
            a_ta[15] = -0.750000_f32;
            a_ta[16] = 1.000000_f32;
            a_ta[17] = -2.750000_f32;
            a_ta[18] = -3.250000_f32;
            a_ta[19] = 0.750000_f32;
            a_ta[20] = 2.250000_f32;
            a_ta[21] = -0.250000_f32;
            a_ta[22] = -3.500000_f32;
            a_ta[23] = 1.000000_f32;
            a_ta[24] = 0.250000_f32;
            a_ta[25] = 1.250000_f32;
            a_ta[26] = 2.000000_f32;
            a_ta[27] = 3.750000_f32;
            a_ta[28] = -3.000000_f32;
            a_ta[29] = 2.750000_f32;
            a_ta[30] = -3.250000_f32;
            a_ta[31] = 3.000000_f32;
            intert(a_nl, a_nl1, a_nl2, a_nm, &mut a_ajj, &a_ta);
            out.push_str(&format!("CASE {:2}\n", 1));
            for (idx0, &val) in a_ajj.iter().enumerate() {
                if val == 0.0_f32 { continue; }
                out.push_str(&format!("     AJJ({:4})={:08X}\n", idx0 + 1, val.to_bits()));
            }
        }
        // ---- CASE 2 ----
        {
            let mut a_nl: i32 = 1i32;
            let mut a_nl1: i32 = 1i32;
            let mut a_nl2: i32 = 1i32;
            let mut a_nm: i32 = 1i32;
            let mut a_ajj: Vec<f32> = vec![0.0f32; 2048];
            a_ajj[0] = 0.000000_f32;
            a_ajj[1] = 0.000000_f32;
            a_ajj[2] = 0.000000_f32;
            a_ajj[3] = 3.000000_f32;
            a_ajj[4] = 3.500000_f32;
            a_ajj[5] = 2.500000_f32;
            a_ajj[6] = -2.750000_f32;
            a_ajj[7] = -1.750000_f32;
            a_ajj[8] = 2.000000_f32;
            a_ajj[9] = 1.250000_f32;
            a_ajj[10] = 1.500000_f32;
            a_ajj[11] = -3.750000_f32;
            a_ajj[12] = 2.250000_f32;
            a_ajj[13] = 0.500000_f32;
            a_ajj[14] = -1.750000_f32;
            a_ajj[15] = 0.000000_f32;
            a_ajj[16] = -3.500000_f32;
            a_ajj[17] = -0.250000_f32;
            a_ajj[18] = 2.250000_f32;
            a_ajj[19] = -0.250000_f32;
            a_ajj[20] = -0.750000_f32;
            a_ajj[21] = 3.250000_f32;
            a_ajj[22] = -1.500000_f32;
            a_ajj[23] = 0.750000_f32;
            a_ajj[24] = 3.500000_f32;
            a_ajj[25] = 2.500000_f32;
            a_ajj[26] = 1.000000_f32;
            a_ajj[27] = -0.250000_f32;
            a_ajj[28] = 3.500000_f32;
            a_ajj[29] = -1.250000_f32;
            a_ajj[30] = -3.250000_f32;
            a_ajj[31] = 0.750000_f32;
            let mut a_ta: Vec<f32> = vec![0.0f32; 2048];
            a_ta[0] = 0.000000_f32;
            a_ta[1] = 0.000000_f32;
            a_ta[2] = 0.000000_f32;
            a_ta[3] = -2.250000_f32;
            a_ta[4] = -0.750000_f32;
            a_ta[5] = 2.750000_f32;
            a_ta[6] = 3.250000_f32;
            a_ta[7] = -3.000000_f32;
            a_ta[8] = 0.750000_f32;
            a_ta[9] = -2.500000_f32;
            a_ta[10] = 3.500000_f32;
            a_ta[11] = 1.500000_f32;
            a_ta[12] = -2.750000_f32;
            a_ta[13] = 1.750000_f32;
            a_ta[14] = -2.500000_f32;
            a_ta[15] = -3.250000_f32;
            a_ta[16] = -2.250000_f32;
            a_ta[17] = 1.500000_f32;
            a_ta[18] = 3.250000_f32;
            a_ta[19] = 0.250000_f32;
            a_ta[20] = -2.500000_f32;
            a_ta[21] = 2.750000_f32;
            a_ta[22] = -1.000000_f32;
            a_ta[23] = -0.750000_f32;
            a_ta[24] = 0.750000_f32;
            a_ta[25] = 0.000000_f32;
            a_ta[26] = 0.500000_f32;
            a_ta[27] = -2.000000_f32;
            a_ta[28] = 1.500000_f32;
            a_ta[29] = 3.000000_f32;
            a_ta[30] = -1.000000_f32;
            a_ta[31] = 0.000000_f32;
            intert(a_nl, a_nl1, a_nl2, a_nm, &mut a_ajj, &a_ta);
            out.push_str(&format!("CASE {:2}\n", 2));
            for (idx0, &val) in a_ajj.iter().enumerate() {
                if val == 0.0_f32 { continue; }
                out.push_str(&format!("     AJJ({:4})={:08X}\n", idx0 + 1, val.to_bits()));
            }
        }
        // ---- CASE 3 ----
        {
            let mut a_nl: i32 = 1i32;
            let mut a_nl1: i32 = 3i32;
            let mut a_nl2: i32 = 1i32;
            let mut a_nm: i32 = 2i32;
            let mut a_ajj: Vec<f32> = vec![0.0f32; 2048];
            a_ajj[0] = -1.250000_f32;
            a_ajj[1] = -0.750000_f32;
            a_ajj[2] = -0.750000_f32;
            a_ajj[3] = -2.250000_f32;
            a_ajj[4] = 2.250000_f32;
            a_ajj[5] = -0.750000_f32;
            a_ajj[6] = -3.750000_f32;
            a_ajj[7] = -0.500000_f32;
            a_ajj[8] = 0.750000_f32;
            a_ajj[9] = -0.500000_f32;
            a_ajj[10] = 1.500000_f32;
            a_ajj[11] = 2.000000_f32;
            a_ajj[12] = 2.000000_f32;
            a_ajj[13] = -0.500000_f32;
            a_ajj[14] = 2.000000_f32;
            a_ajj[15] = 3.000000_f32;
            a_ajj[16] = 1.000000_f32;
            a_ajj[17] = 1.500000_f32;
            a_ajj[18] = 3.750000_f32;
            a_ajj[19] = 1.000000_f32;
            a_ajj[20] = -1.000000_f32;
            a_ajj[21] = -3.500000_f32;
            a_ajj[22] = 0.750000_f32;
            a_ajj[23] = -0.750000_f32;
            a_ajj[24] = -3.250000_f32;
            a_ajj[25] = 0.750000_f32;
            a_ajj[26] = -1.750000_f32;
            a_ajj[27] = -1.250000_f32;
            a_ajj[28] = -3.750000_f32;
            a_ajj[29] = 3.750000_f32;
            a_ajj[30] = 0.750000_f32;
            a_ajj[31] = 1.000000_f32;
            let mut a_ta: Vec<f32> = vec![0.0f32; 2048];
            a_ta[0] = -2.000000_f32;
            a_ta[1] = 2.750000_f32;
            a_ta[2] = 0.750000_f32;
            a_ta[3] = 0.750000_f32;
            a_ta[4] = -0.250000_f32;
            a_ta[5] = -2.250000_f32;
            a_ta[6] = -3.000000_f32;
            a_ta[7] = 1.000000_f32;
            a_ta[8] = 0.500000_f32;
            a_ta[9] = -0.250000_f32;
            a_ta[10] = 1.250000_f32;
            a_ta[11] = 3.250000_f32;
            a_ta[12] = -2.000000_f32;
            a_ta[13] = 1.250000_f32;
            a_ta[14] = 2.750000_f32;
            a_ta[15] = 0.250000_f32;
            a_ta[16] = 1.250000_f32;
            a_ta[17] = -3.000000_f32;
            a_ta[18] = 0.750000_f32;
            a_ta[19] = 2.750000_f32;
            a_ta[20] = 3.000000_f32;
            a_ta[21] = -3.000000_f32;
            a_ta[22] = 3.500000_f32;
            a_ta[23] = 1.500000_f32;
            a_ta[24] = 0.500000_f32;
            a_ta[25] = -0.750000_f32;
            a_ta[26] = 3.000000_f32;
            a_ta[27] = 0.250000_f32;
            a_ta[28] = -0.750000_f32;
            a_ta[29] = -3.750000_f32;
            a_ta[30] = 2.250000_f32;
            a_ta[31] = -1.500000_f32;
            intert(a_nl, a_nl1, a_nl2, a_nm, &mut a_ajj, &a_ta);
            out.push_str(&format!("CASE {:2}\n", 3));
            for (idx0, &val) in a_ajj.iter().enumerate() {
                if val == 0.0_f32 { continue; }
                out.push_str(&format!("     AJJ({:4})={:08X}\n", idx0 + 1, val.to_bits()));
            }
        }
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/intert.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
