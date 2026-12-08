//! Port of `vendor/nastran95/mis/iapd.f` (`FUNCTION IAPD`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

#[allow(unused_mut, unused_variables, unused_assignments, clippy::all)]
/// Port of Fortran `FUNCTION IAPD`.
pub fn iapd(i: i32, j: i32, nc: i32, ncrd: i32) -> i32 {
    let mut iapd: i32 = 0i32;
    let mut __label: i32 = 0;
    'dispatch: loop {
        match __label {
            0 => {
                if j != 1 {
                    __label = 10;
                    continue 'dispatch;
                }
                iapd = ncrd+1;
                if i == 1 {
                    return iapd;
                }
                iapd = iapd+1;
                if i == 2 {
                    return iapd;
                }
                iapd = 3+3*(i-2)+ncrd;
                return iapd;
            }
            10 => {
                if j != 2 {
                    __label = 20;
                    continue 'dispatch;
                }
                iapd = 3+ncrd;
                if i == 1 {
                    return iapd;
                }
                iapd = 4+ncrd;
                if i == 2 {
                    return iapd;
                }
                iapd = 4+3*(i-2)+ncrd;
                return iapd;
            }
            20 => {
                iapd = j+nc*(2*j-3)+ncrd;
                if i == 1 {
                    return iapd;
                }
                iapd = iapd+1;
                if i == 2 {
                    return iapd;
                }
                iapd = iapd+2*(i-2);
                return iapd;
            }
            _ => break,
        }
    }
    iapd
}

#[cfg(test)]
#[allow(unused_mut)]
mod rusty_parity_tests {
    use super::*;

    #[test]
    fn iapd_matches_gfortran_oracle_bit_exact() {
        let mut out = String::new();
        // ---- CASE 1 ----
        {
            let mut a_i: i32 = 3i32;
            let mut a_j: i32 = 5i32;
            let mut a_nc: i32 = 2i32;
            let mut a_ncrd: i32 = 3i32;
            let res_val = iapd(a_i, a_j, a_nc, a_ncrd);
            out.push_str(&format!("CASE {:2}\n", 1));
            out.push_str(&format!("     RET({:4})={:08X}\n", 1, res_val as u32));
        }
        // ---- CASE 2 ----
        {
            let mut a_i: i32 = 0i32;
            let mut a_j: i32 = 0i32;
            let mut a_nc: i32 = 0i32;
            let mut a_ncrd: i32 = 0i32;
            let res_val = iapd(a_i, a_j, a_nc, a_ncrd);
            out.push_str(&format!("CASE {:2}\n", 2));
            out.push_str(&format!("     RET({:4})={:08X}\n", 1, res_val as u32));
        }
        // ---- CASE 3 ----
        {
            let mut a_i: i32 = -3i32;
            let mut a_j: i32 = -3i32;
            let mut a_nc: i32 = -2i32;
            let mut a_ncrd: i32 = -1i32;
            let res_val = iapd(a_i, a_j, a_nc, a_ncrd);
            out.push_str(&format!("CASE {:2}\n", 3));
            out.push_str(&format!("     RET({:4})={:08X}\n", 1, res_val as u32));
        }
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/iapd.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
