//! Port of `vendor/nastran95/mds/khrfn1.f` (`FUNCTION KHRFN1`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

#[allow(unused_mut, unused_variables, unused_assignments, unused_parens, clippy::all)]
/// Port of Fortran `FUNCTION KHRFN1`.
pub fn khrfn1(word1: &[i32], i: i32, word2: &[i32], j: i32) -> i32 {
    let mut khrfn1: i32 = 0i32;
    let mut __eq_0 = etch_f77_rt::WordBuf::new(16);
    let mut __eq_1 = etch_f77_rt::WordBuf::new(16);
    let mut ii: i32 = 0i32;
    let mut jj: i32 = 0i32;
    __eq_0.set_i32(1, word1[etch_f77_rt::f_idx(1)]);
    __eq_1.set_i32(1, word2[etch_f77_rt::f_idx(1)]);
    ii = i32::abs(i);
    jj = i32::abs(j);
    { let __rhs = ((__eq_1.get_str(1, 4)).substr(jj, jj)).as_ref().clone(); let mut __tmp = __eq_0.get_str(1, 4); __tmp.set_substr(ii, ii, &__rhs); __eq_0.set_str_bytes((1 - 1) * 4, 4, &__tmp); }
    khrfn1 = __eq_0.get_i32(1);
    return khrfn1;
}

#[cfg(test)]
#[allow(unused_mut)]
mod rusty_parity_tests {
    use super::*;

    #[test]
    fn khrfn1_matches_gfortran_oracle_bit_exact() {
        let mut out = String::new();
        // ---- CASE 1 ----
        {
            let mut a_word1: Vec<i32> = vec![0i32; 2048];
            a_word1[0] = 825241648i32;
            a_word1[1] = 842084400i32;
            a_word1[2] = 858927408i32;
            a_word1[3] = 875770417i32;
            a_word1[4] = 842018864i32;
            a_word1[5] = 875769904i32;
            a_word1[6] = 926299440i32;
            a_word1[7] = 825243960i32;
            a_word1[8] = 825241648i32;
            a_word1[9] = 842084400i32;
            a_word1[10] = 858927408i32;
            a_word1[11] = 875770417i32;
            a_word1[12] = 842018864i32;
            a_word1[13] = 875769904i32;
            a_word1[14] = 926299440i32;
            a_word1[15] = 825243960i32;
            a_word1[16] = 825241648i32;
            a_word1[17] = 842084400i32;
            a_word1[18] = 858927408i32;
            a_word1[19] = 875770417i32;
            a_word1[20] = 842018864i32;
            a_word1[21] = 875769904i32;
            a_word1[22] = 926299440i32;
            a_word1[23] = 825243960i32;
            a_word1[24] = 825241648i32;
            a_word1[25] = 842084400i32;
            a_word1[26] = 858927408i32;
            a_word1[27] = 875770417i32;
            a_word1[28] = 842018864i32;
            a_word1[29] = 875769904i32;
            a_word1[30] = 926299440i32;
            a_word1[31] = 825243960i32;
            let mut a_i: i32 = 4i32;
            let mut a_word2: Vec<i32> = vec![0i32; 2048];
            a_word2[0] = 825241648i32;
            a_word2[1] = 842084400i32;
            a_word2[2] = 858927408i32;
            a_word2[3] = 875770417i32;
            a_word2[4] = 842018864i32;
            a_word2[5] = 875769904i32;
            a_word2[6] = 926299440i32;
            a_word2[7] = 825243960i32;
            a_word2[8] = 825241648i32;
            a_word2[9] = 842084400i32;
            a_word2[10] = 858927408i32;
            a_word2[11] = 875770417i32;
            a_word2[12] = 842018864i32;
            a_word2[13] = 875769904i32;
            a_word2[14] = 926299440i32;
            a_word2[15] = 825243960i32;
            a_word2[16] = 825241648i32;
            a_word2[17] = 842084400i32;
            a_word2[18] = 858927408i32;
            a_word2[19] = 875770417i32;
            a_word2[20] = 842018864i32;
            a_word2[21] = 875769904i32;
            a_word2[22] = 926299440i32;
            a_word2[23] = 825243960i32;
            a_word2[24] = 825241648i32;
            a_word2[25] = 842084400i32;
            a_word2[26] = 858927408i32;
            a_word2[27] = 875770417i32;
            a_word2[28] = 842018864i32;
            a_word2[29] = 875769904i32;
            a_word2[30] = 926299440i32;
            a_word2[31] = 825243960i32;
            let mut a_j: i32 = 3i32;
            let res_val = khrfn1(&a_word1, a_i, &a_word2, a_j);
            out.push_str(&format!("CASE {:2}\n", 1));
            out.push_str(&format!("     RET({:4})={:08X}\n", 1, res_val as u32));
        }
        // ---- CASE 2 ----
        {
            let mut a_word1: Vec<i32> = vec![0i32; 2048];
            a_word1[0] = 842084400i32;
            a_word1[1] = 858927408i32;
            a_word1[2] = 875770417i32;
            a_word1[3] = 842018864i32;
            a_word1[4] = 875769904i32;
            a_word1[5] = 926299440i32;
            a_word1[6] = 825243960i32;
            a_word1[7] = 825241648i32;
            a_word1[8] = 842084400i32;
            a_word1[9] = 858927408i32;
            a_word1[10] = 875770417i32;
            a_word1[11] = 842018864i32;
            a_word1[12] = 875769904i32;
            a_word1[13] = 926299440i32;
            a_word1[14] = 825243960i32;
            a_word1[15] = 825241648i32;
            a_word1[16] = 842084400i32;
            a_word1[17] = 858927408i32;
            a_word1[18] = 875770417i32;
            a_word1[19] = 842018864i32;
            a_word1[20] = 875769904i32;
            a_word1[21] = 926299440i32;
            a_word1[22] = 825243960i32;
            a_word1[23] = 825241648i32;
            a_word1[24] = 842084400i32;
            a_word1[25] = 858927408i32;
            a_word1[26] = 875770417i32;
            a_word1[27] = 842018864i32;
            a_word1[28] = 875769904i32;
            a_word1[29] = 926299440i32;
            a_word1[30] = 825243960i32;
            a_word1[31] = 825241648i32;
            let mut a_i: i32 = 1i32;
            let mut a_word2: Vec<i32> = vec![0i32; 2048];
            a_word2[0] = 842084400i32;
            a_word2[1] = 858927408i32;
            a_word2[2] = 875770417i32;
            a_word2[3] = 842018864i32;
            a_word2[4] = 875769904i32;
            a_word2[5] = 926299440i32;
            a_word2[6] = 825243960i32;
            a_word2[7] = 825241648i32;
            a_word2[8] = 842084400i32;
            a_word2[9] = 858927408i32;
            a_word2[10] = 875770417i32;
            a_word2[11] = 842018864i32;
            a_word2[12] = 875769904i32;
            a_word2[13] = 926299440i32;
            a_word2[14] = 825243960i32;
            a_word2[15] = 825241648i32;
            a_word2[16] = 842084400i32;
            a_word2[17] = 858927408i32;
            a_word2[18] = 875770417i32;
            a_word2[19] = 842018864i32;
            a_word2[20] = 875769904i32;
            a_word2[21] = 926299440i32;
            a_word2[22] = 825243960i32;
            a_word2[23] = 825241648i32;
            a_word2[24] = 842084400i32;
            a_word2[25] = 858927408i32;
            a_word2[26] = 875770417i32;
            a_word2[27] = 842018864i32;
            a_word2[28] = 875769904i32;
            a_word2[29] = 926299440i32;
            a_word2[30] = 825243960i32;
            a_word2[31] = 825241648i32;
            let mut a_j: i32 = 1i32;
            let res_val = khrfn1(&a_word1, a_i, &a_word2, a_j);
            out.push_str(&format!("CASE {:2}\n", 2));
            out.push_str(&format!("     RET({:4})={:08X}\n", 1, res_val as u32));
        }
        // ---- CASE 3 ----
        {
            let mut a_word1: Vec<i32> = vec![0i32; 2048];
            a_word1[0] = 858927408i32;
            a_word1[1] = 875770417i32;
            a_word1[2] = 842018864i32;
            a_word1[3] = 875769904i32;
            a_word1[4] = 926299440i32;
            a_word1[5] = 825243960i32;
            a_word1[6] = 825241648i32;
            a_word1[7] = 842084400i32;
            a_word1[8] = 858927408i32;
            a_word1[9] = 875770417i32;
            a_word1[10] = 842018864i32;
            a_word1[11] = 875769904i32;
            a_word1[12] = 926299440i32;
            a_word1[13] = 825243960i32;
            a_word1[14] = 825241648i32;
            a_word1[15] = 842084400i32;
            a_word1[16] = 858927408i32;
            a_word1[17] = 875770417i32;
            a_word1[18] = 842018864i32;
            a_word1[19] = 875769904i32;
            a_word1[20] = 926299440i32;
            a_word1[21] = 825243960i32;
            a_word1[22] = 825241648i32;
            a_word1[23] = 842084400i32;
            a_word1[24] = 858927408i32;
            a_word1[25] = 875770417i32;
            a_word1[26] = 842018864i32;
            a_word1[27] = 875769904i32;
            a_word1[28] = 926299440i32;
            a_word1[29] = 825243960i32;
            a_word1[30] = 825241648i32;
            a_word1[31] = 842084400i32;
            let mut a_i: i32 = 4i32;
            let mut a_word2: Vec<i32> = vec![0i32; 2048];
            a_word2[0] = 858927408i32;
            a_word2[1] = 875770417i32;
            a_word2[2] = 842018864i32;
            a_word2[3] = 875769904i32;
            a_word2[4] = 926299440i32;
            a_word2[5] = 825243960i32;
            a_word2[6] = 825241648i32;
            a_word2[7] = 842084400i32;
            a_word2[8] = 858927408i32;
            a_word2[9] = 875770417i32;
            a_word2[10] = 842018864i32;
            a_word2[11] = 875769904i32;
            a_word2[12] = 926299440i32;
            a_word2[13] = 825243960i32;
            a_word2[14] = 825241648i32;
            a_word2[15] = 842084400i32;
            a_word2[16] = 858927408i32;
            a_word2[17] = 875770417i32;
            a_word2[18] = 842018864i32;
            a_word2[19] = 875769904i32;
            a_word2[20] = 926299440i32;
            a_word2[21] = 825243960i32;
            a_word2[22] = 825241648i32;
            a_word2[23] = 842084400i32;
            a_word2[24] = 858927408i32;
            a_word2[25] = 875770417i32;
            a_word2[26] = 842018864i32;
            a_word2[27] = 875769904i32;
            a_word2[28] = 926299440i32;
            a_word2[29] = 825243960i32;
            a_word2[30] = 825241648i32;
            a_word2[31] = 842084400i32;
            let mut a_j: i32 = 3i32;
            let res_val = khrfn1(&a_word1, a_i, &a_word2, a_j);
            out.push_str(&format!("CASE {:2}\n", 3));
            out.push_str(&format!("     RET({:4})={:08X}\n", 1, res_val as u32));
        }
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/khrfn1.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
