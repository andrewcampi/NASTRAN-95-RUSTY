//! Port of `vendor/nastran95/mds/k2b.f` (`SUBROUTINE K2B`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

#[allow(unused_mut, unused_variables, unused_assignments, unused_parens, clippy::all)]
fn k2b_impl(__entry: i32, k: &mut [etch_f77_rt::FStr], b: &mut [i32], n: i32) {
    let mut __eq_0 = etch_f77_rt::WordBuf::new(16);
    let mut d4: etch_f77_rt::FStr = etch_f77_rt::FStr::from_str(4, "    ");
    let mut i: i32 = 0i32;
    let mut __label: i32 = __entry;
    'dispatch: loop {
        match __label {
            0 => {
                { let __rhs = (d4).as_ref().clone(); __eq_0.set_str_bytes((1 - 1) * 4, 4, &__rhs); }
                i = 1;
                __label = 10;
            }
            10 => {
                { let __rhs = (k[etch_f77_rt::f_idx(i)]).as_ref().clone(); __eq_0.set_str_bytes((1 - 1) * 4, 1, &__rhs); }
                b[etch_f77_rt::f_idx(i)] = __eq_0.get_i32(1);
                i = i + 1;
                if i <= n {
                    __label = 10;
                    continue 'dispatch;
                }
                return;
            }
            3000000 => {
                // =================
                // TO MERGE FROM ONE-CHARACTER BCD WORDS TO A CHARACTER STRING
                // SAME RESULT AS
                // WRITE (Kn,10) B
                // 10 FORMAT (nA1)      WHERE Kn IS IN CHARACTER*n
                i = 1;
                __label = 20;
            }
            20 => {
                __eq_0.set_i32(1, b[etch_f77_rt::f_idx(i)]);
                { let __rhs = (__eq_0.get_str(1, 1)).as_ref().clone(); k[etch_f77_rt::f_idx(i)].assign(&__rhs); }
                i = i + 1;
                if i <= n {
                    __label = 20;
                    continue 'dispatch;
                }
                return;
            }
            _ => break,
        }
    }
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_parens, clippy::all)]
/// Port of Fortran `SUBROUTINE K2B`.
pub fn k2b(k: &mut [etch_f77_rt::FStr], b: &mut [i32], n: i32) {
    k2b_impl(0, k, b, n)
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_parens, clippy::all)]
/// Port of Fortran `ENTRY B2K` (inside `K2B`).
pub fn b2k(b: &mut [i32], k: &mut [etch_f77_rt::FStr], n: i32) {
    k2b_impl(3000000, k, b, n)
}

#[cfg(test)]
#[allow(unused_mut)]
mod rusty_parity_tests {
    use super::*;

    #[test]
    fn k2b_matches_gfortran_oracle_bit_exact() {
        let mut out = String::new();
        // ---- CASE 1 ----
        {
            let mut a_k: Vec<etch_f77_rt::FStr> = vec![etch_f77_rt::FStr::new(1); 2048];
            a_k[0] = etch_f77_rt::FStr::from_str(1, "A");
            a_k[1] = etch_f77_rt::FStr::from_str(1, "A");
            a_k[2] = etch_f77_rt::FStr::from_str(1, "A");
            a_k[3] = etch_f77_rt::FStr::from_str(1, "A");
            a_k[4] = etch_f77_rt::FStr::from_str(1, "A");
            a_k[5] = etch_f77_rt::FStr::from_str(1, "A");
            a_k[6] = etch_f77_rt::FStr::from_str(1, "A");
            a_k[7] = etch_f77_rt::FStr::from_str(1, "A");
            a_k[8] = etch_f77_rt::FStr::from_str(1, "A");
            a_k[9] = etch_f77_rt::FStr::from_str(1, "A");
            a_k[10] = etch_f77_rt::FStr::from_str(1, "A");
            a_k[11] = etch_f77_rt::FStr::from_str(1, "A");
            a_k[12] = etch_f77_rt::FStr::from_str(1, "A");
            a_k[13] = etch_f77_rt::FStr::from_str(1, "A");
            a_k[14] = etch_f77_rt::FStr::from_str(1, "A");
            a_k[15] = etch_f77_rt::FStr::from_str(1, "A");
            a_k[16] = etch_f77_rt::FStr::from_str(1, "A");
            a_k[17] = etch_f77_rt::FStr::from_str(1, "A");
            a_k[18] = etch_f77_rt::FStr::from_str(1, "A");
            a_k[19] = etch_f77_rt::FStr::from_str(1, "A");
            a_k[20] = etch_f77_rt::FStr::from_str(1, "A");
            a_k[21] = etch_f77_rt::FStr::from_str(1, "A");
            a_k[22] = etch_f77_rt::FStr::from_str(1, "A");
            a_k[23] = etch_f77_rt::FStr::from_str(1, "A");
            a_k[24] = etch_f77_rt::FStr::from_str(1, "A");
            a_k[25] = etch_f77_rt::FStr::from_str(1, "A");
            a_k[26] = etch_f77_rt::FStr::from_str(1, "A");
            a_k[27] = etch_f77_rt::FStr::from_str(1, "A");
            a_k[28] = etch_f77_rt::FStr::from_str(1, "A");
            a_k[29] = etch_f77_rt::FStr::from_str(1, "A");
            a_k[30] = etch_f77_rt::FStr::from_str(1, "A");
            a_k[31] = etch_f77_rt::FStr::from_str(1, "A");
            let mut a_b: Vec<i32> = vec![0i32; 2048];
            a_b[0] = 1i32;
            a_b[1] = 2i32;
            a_b[2] = 3i32;
            a_b[3] = 4i32;
            a_b[4] = 1i32;
            a_b[5] = 2i32;
            a_b[6] = 3i32;
            a_b[7] = 4i32;
            a_b[8] = 1i32;
            a_b[9] = 2i32;
            a_b[10] = 3i32;
            a_b[11] = 4i32;
            a_b[12] = 1i32;
            a_b[13] = 2i32;
            a_b[14] = 3i32;
            a_b[15] = 4i32;
            a_b[16] = 1i32;
            a_b[17] = 2i32;
            a_b[18] = 3i32;
            a_b[19] = 4i32;
            a_b[20] = 1i32;
            a_b[21] = 2i32;
            a_b[22] = 3i32;
            a_b[23] = 4i32;
            a_b[24] = 1i32;
            a_b[25] = 2i32;
            a_b[26] = 3i32;
            a_b[27] = 4i32;
            a_b[28] = 1i32;
            a_b[29] = 2i32;
            a_b[30] = 3i32;
            a_b[31] = 4i32;
            let mut a_n: i32 = 4i32;
            k2b(&mut a_k, &mut a_b, a_n);
            out.push_str(&format!("CASE {:2}\n", 1));
            for (idx0, val) in a_k.iter().enumerate() {
                if val.as_str().trim().is_empty() { continue; }
                out.push_str(&format!("       K({:4})=[{}]\n", idx0 + 1, val.as_str()));
            }
            for (idx0, &val) in a_b.iter().enumerate() {
                if val == 0i32 { continue; }
                out.push_str(&format!("       B({:4})={:08X}\n", idx0 + 1, val as u32));
            }
        }
        // ---- CASE 2 ----
        {
            let mut a_k: Vec<etch_f77_rt::FStr> = vec![etch_f77_rt::FStr::new(1); 2048];
            a_k[0] = etch_f77_rt::FStr::from_str(1, "A");
            a_k[1] = etch_f77_rt::FStr::from_str(1, "A");
            a_k[2] = etch_f77_rt::FStr::from_str(1, "A");
            a_k[3] = etch_f77_rt::FStr::from_str(1, "A");
            a_k[4] = etch_f77_rt::FStr::from_str(1, "A");
            a_k[5] = etch_f77_rt::FStr::from_str(1, "A");
            a_k[6] = etch_f77_rt::FStr::from_str(1, "A");
            a_k[7] = etch_f77_rt::FStr::from_str(1, "A");
            a_k[8] = etch_f77_rt::FStr::from_str(1, "A");
            a_k[9] = etch_f77_rt::FStr::from_str(1, "A");
            a_k[10] = etch_f77_rt::FStr::from_str(1, "A");
            a_k[11] = etch_f77_rt::FStr::from_str(1, "A");
            a_k[12] = etch_f77_rt::FStr::from_str(1, "A");
            a_k[13] = etch_f77_rt::FStr::from_str(1, "A");
            a_k[14] = etch_f77_rt::FStr::from_str(1, "A");
            a_k[15] = etch_f77_rt::FStr::from_str(1, "A");
            a_k[16] = etch_f77_rt::FStr::from_str(1, "A");
            a_k[17] = etch_f77_rt::FStr::from_str(1, "A");
            a_k[18] = etch_f77_rt::FStr::from_str(1, "A");
            a_k[19] = etch_f77_rt::FStr::from_str(1, "A");
            a_k[20] = etch_f77_rt::FStr::from_str(1, "A");
            a_k[21] = etch_f77_rt::FStr::from_str(1, "A");
            a_k[22] = etch_f77_rt::FStr::from_str(1, "A");
            a_k[23] = etch_f77_rt::FStr::from_str(1, "A");
            a_k[24] = etch_f77_rt::FStr::from_str(1, "A");
            a_k[25] = etch_f77_rt::FStr::from_str(1, "A");
            a_k[26] = etch_f77_rt::FStr::from_str(1, "A");
            a_k[27] = etch_f77_rt::FStr::from_str(1, "A");
            a_k[28] = etch_f77_rt::FStr::from_str(1, "A");
            a_k[29] = etch_f77_rt::FStr::from_str(1, "A");
            a_k[30] = etch_f77_rt::FStr::from_str(1, "A");
            a_k[31] = etch_f77_rt::FStr::from_str(1, "A");
            let mut a_b: Vec<i32> = vec![0i32; 2048];
            a_b[0] = 4i32;
            a_b[1] = 1i32;
            a_b[2] = 2i32;
            a_b[3] = 3i32;
            a_b[4] = 4i32;
            a_b[5] = 1i32;
            a_b[6] = 2i32;
            a_b[7] = 3i32;
            a_b[8] = 4i32;
            a_b[9] = 1i32;
            a_b[10] = 2i32;
            a_b[11] = 3i32;
            a_b[12] = 4i32;
            a_b[13] = 1i32;
            a_b[14] = 2i32;
            a_b[15] = 3i32;
            a_b[16] = 4i32;
            a_b[17] = 1i32;
            a_b[18] = 2i32;
            a_b[19] = 3i32;
            a_b[20] = 4i32;
            a_b[21] = 1i32;
            a_b[22] = 2i32;
            a_b[23] = 3i32;
            a_b[24] = 4i32;
            a_b[25] = 1i32;
            a_b[26] = 2i32;
            a_b[27] = 3i32;
            a_b[28] = 4i32;
            a_b[29] = 1i32;
            a_b[30] = 2i32;
            a_b[31] = 3i32;
            let mut a_n: i32 = 3i32;
            k2b(&mut a_k, &mut a_b, a_n);
            out.push_str(&format!("CASE {:2}\n", 2));
            for (idx0, val) in a_k.iter().enumerate() {
                if val.as_str().trim().is_empty() { continue; }
                out.push_str(&format!("       K({:4})=[{}]\n", idx0 + 1, val.as_str()));
            }
            for (idx0, &val) in a_b.iter().enumerate() {
                if val == 0i32 { continue; }
                out.push_str(&format!("       B({:4})={:08X}\n", idx0 + 1, val as u32));
            }
        }
        // ---- CASE 3 ----
        {
            let mut a_k: Vec<etch_f77_rt::FStr> = vec![etch_f77_rt::FStr::new(1); 2048];
            a_k[0] = etch_f77_rt::FStr::from_str(1, "A");
            a_k[1] = etch_f77_rt::FStr::from_str(1, "A");
            a_k[2] = etch_f77_rt::FStr::from_str(1, "A");
            a_k[3] = etch_f77_rt::FStr::from_str(1, "A");
            a_k[4] = etch_f77_rt::FStr::from_str(1, "A");
            a_k[5] = etch_f77_rt::FStr::from_str(1, "A");
            a_k[6] = etch_f77_rt::FStr::from_str(1, "A");
            a_k[7] = etch_f77_rt::FStr::from_str(1, "A");
            a_k[8] = etch_f77_rt::FStr::from_str(1, "A");
            a_k[9] = etch_f77_rt::FStr::from_str(1, "A");
            a_k[10] = etch_f77_rt::FStr::from_str(1, "A");
            a_k[11] = etch_f77_rt::FStr::from_str(1, "A");
            a_k[12] = etch_f77_rt::FStr::from_str(1, "A");
            a_k[13] = etch_f77_rt::FStr::from_str(1, "A");
            a_k[14] = etch_f77_rt::FStr::from_str(1, "A");
            a_k[15] = etch_f77_rt::FStr::from_str(1, "A");
            a_k[16] = etch_f77_rt::FStr::from_str(1, "A");
            a_k[17] = etch_f77_rt::FStr::from_str(1, "A");
            a_k[18] = etch_f77_rt::FStr::from_str(1, "A");
            a_k[19] = etch_f77_rt::FStr::from_str(1, "A");
            a_k[20] = etch_f77_rt::FStr::from_str(1, "A");
            a_k[21] = etch_f77_rt::FStr::from_str(1, "A");
            a_k[22] = etch_f77_rt::FStr::from_str(1, "A");
            a_k[23] = etch_f77_rt::FStr::from_str(1, "A");
            a_k[24] = etch_f77_rt::FStr::from_str(1, "A");
            a_k[25] = etch_f77_rt::FStr::from_str(1, "A");
            a_k[26] = etch_f77_rt::FStr::from_str(1, "A");
            a_k[27] = etch_f77_rt::FStr::from_str(1, "A");
            a_k[28] = etch_f77_rt::FStr::from_str(1, "A");
            a_k[29] = etch_f77_rt::FStr::from_str(1, "A");
            a_k[30] = etch_f77_rt::FStr::from_str(1, "A");
            a_k[31] = etch_f77_rt::FStr::from_str(1, "A");
            let mut a_b: Vec<i32> = vec![0i32; 2048];
            a_b[0] = 3i32;
            a_b[1] = 4i32;
            a_b[2] = 1i32;
            a_b[3] = 2i32;
            a_b[4] = 3i32;
            a_b[5] = 4i32;
            a_b[6] = 1i32;
            a_b[7] = 2i32;
            a_b[8] = 3i32;
            a_b[9] = 4i32;
            a_b[10] = 1i32;
            a_b[11] = 2i32;
            a_b[12] = 3i32;
            a_b[13] = 4i32;
            a_b[14] = 1i32;
            a_b[15] = 2i32;
            a_b[16] = 3i32;
            a_b[17] = 4i32;
            a_b[18] = 1i32;
            a_b[19] = 2i32;
            a_b[20] = 3i32;
            a_b[21] = 4i32;
            a_b[22] = 1i32;
            a_b[23] = 2i32;
            a_b[24] = 3i32;
            a_b[25] = 4i32;
            a_b[26] = 1i32;
            a_b[27] = 2i32;
            a_b[28] = 3i32;
            a_b[29] = 4i32;
            a_b[30] = 1i32;
            a_b[31] = 2i32;
            let mut a_n: i32 = 6i32;
            k2b(&mut a_k, &mut a_b, a_n);
            out.push_str(&format!("CASE {:2}\n", 3));
            for (idx0, val) in a_k.iter().enumerate() {
                if val.as_str().trim().is_empty() { continue; }
                out.push_str(&format!("       K({:4})=[{}]\n", idx0 + 1, val.as_str()));
            }
            for (idx0, &val) in a_b.iter().enumerate() {
                if val == 0i32 { continue; }
                out.push_str(&format!("       B({:4})={:08X}\n", idx0 + 1, val as u32));
            }
        }
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/k2b.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
