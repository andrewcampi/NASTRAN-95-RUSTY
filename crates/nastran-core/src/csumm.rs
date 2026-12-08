//! Port of `vendor/nastran95/mis/csumm.f` (`SUBROUTINE CSUMM`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

#[allow(unused_mut, unused_variables, unused_assignments, unused_parens, clippy::all)]
fn csumm_impl(__entry: i32, d1: &mut f64, d2: &mut f64, id1: &mut i32, d3: &mut f64, d4: &mut f64, id2: &mut i32, d5: &mut f64, d6: &mut f64, id5: &mut i32) {
    let mut d20: f32 = 0.0f32;
    let mut factor: f32 = 0.0f32;
    let mut id20: i32 = 0i32;
    let mut mult: i32 = 0i32;
    let mut t1: f64 = 0.0f64;
    let mut t10: f32 = 0.0f32;
    let mut t11: f32 = 0.0f32;
    let mut t110: f32 = 0.0f32;
    let mut t2: f64 = 0.0f64;
    let mut t3: f64 = 0.0f64;
    let mut t4: f64 = 0.0f64;
    let mut __label: i32 = __entry;
    'dispatch: loop {
        match __label {
            0 => {
                mult = i32::abs((*id1)-(*id2));
                if mult <= 38 {
                    factor = (10.0_f32).powi(mult);
                }
                t1 = (*d1);
                t2 = (*d2);
                t3 = (*d3);
                t4 = (*d4);
                (*id5) = (*id1);
                match etch_f77_rt::arith_cmp((*id1)-(*id2)) {
                    -1 => { __label = 30; }
                    0 => { __label = 50; }
                    _ => { __label = 20; }
                }
                continue 'dispatch;
            }
            30 => {
                if mult > 38 {
                    __label = 40;
                    continue 'dispatch;
                }
                t3 = t3*(factor as f64);
                t4 = t4*(factor as f64);
                __label = 50;
                continue 'dispatch;
            }
            20 => {
                if mult > 38 {
                    __label = 35;
                    continue 'dispatch;
                }
                t1 = t1*(factor as f64);
                t2 = t2*(factor as f64);
                (*id5) = (*id2);
                __label = 50;
                continue 'dispatch;
            }
            35 => {
                (*d5) = (*d3);
                (*d6) = (*d4);
                (*id5) = (*id2);
                __label = 70;
                continue 'dispatch;
            }
            40 => {
                (*d5) = (*d1);
                (*d6) = (*d2);
                __label = 70;
                continue 'dispatch;
            }
            50 => {
                (*d5) = t1 +t3;
                (*d6) = t2 + t4;
                __label = 70;
            }
            70 => {
                return;
            }
            3000000 => {
                // COMPUTES COMPLEX SQRT = SCALED
                (*id2) = (*id1);
                (*d3) = (*d1);
                (*d4) = (*d2);
                if etch_f77_rt::f_mod_i32((*id1), 2) == 0 {
                    __label = 100;
                    continue 'dispatch;
                }
                (*id2) = (*id2) -1;
                if (*id2) < 0 {
                    __label = 105;
                    continue 'dispatch;
                }
                __label = 101;
            }
            101 => {
                (*d3) = (*d3)*10.0_f64;
                (*d4) = (*d4)*10.0_f64;
                __label = 100;
            }
            100 => {
                (*id2) = (*id2)/2;
                t1 = f64::sqrt((*d3)*(*d3) +(*d4)*(*d4));
                t2 = f64::sqrt(f64::abs((*d3)+t1)/2.0_f64);
                t3 = f64::sqrt(f64::abs(-(*d3)+t1)/2.0_f64);
                (*d3) = t2;
                (*d4) = t3;
                if (*d2) == 0.0e0_f64 {
                    __label = 70;
                    continue 'dispatch;
                }
                (*d4) = etch_f77_rt::f_dsign(t3, (*d2));
                __label = 70;
                continue 'dispatch;
            }
            105 => {
                // NEGATIVE EXPONENT
                (*id2) = (*id2)+1;
                __label = 101;
                continue 'dispatch;
            }
            3000001 => {
                t1 = f64::max(f64::abs((*d1)), f64::abs((*d2)));
                if t1 == 0.0e0_f64 {
                    __label = 70;
                    continue 'dispatch;
                }
                __label = 4125;
            }
            4125 => {
                if t1 > 10.0e0_f64 {
                    __label = 4153;
                    continue 'dispatch;
                }
                __label = 4126;
            }
            4126 => {
                if t1 < 1.0e0_f64 {
                    __label = 4140;
                    continue 'dispatch;
                }
                __label = 70;
                continue 'dispatch;
            }
            4153 => {
                (*d1) = (*d1)*0.1e0_f64;
                (*d2) = (*d2)*0.1e0_f64;
                t1 = t1*0.1e0_f64;
                (*id1) = (*id1)+1;
                __label = 4125;
                continue 'dispatch;
            }
            4140 => {
                (*d1) = (*d1)*10.0e0_f64;
                (*d2) = (*d2)*10.0e0_f64;
                t1 = t1*10.0e0_f64;
                (*id1) = (*id1)-1;
                __label = 4126;
                continue 'dispatch;
            }
            _ => break,
        }
    }
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_parens, clippy::all)]
/// Port of Fortran `SUBROUTINE CSUMM`.
pub fn csumm(d1: &mut f64, d2: &mut f64, id1: &mut i32, d3: &mut f64, d4: &mut f64, id2: &mut i32, d5: &mut f64, d6: &mut f64, id5: &mut i32) {
    csumm_impl(0, d1, d2, id1, d3, d4, id2, d5, d6, id5)
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_parens, clippy::all)]
/// Port of Fortran `ENTRY CSQRTN` (inside `CSUMM`).
pub fn csqrtn(d1: &mut f64, d2: &mut f64, id1: &mut i32, d3: &mut f64, d4: &mut f64, id2: &mut i32) {
    let mut _unused_d5: f64 = 0.0f64;
    let mut _unused_d6: f64 = 0.0f64;
    let mut _unused_id5: i32 = 0i32;
    csumm_impl(3000000, d1, d2, id1, d3, d4, id2, &mut _unused_d5, &mut _unused_d6, &mut _unused_id5)
}

#[allow(unused_mut, unused_variables, unused_assignments, unused_parens, clippy::all)]
/// Port of Fortran `ENTRY CDETM3` (inside `CSUMM`).
pub fn cdetm3(d1: &mut f64, d2: &mut f64, id1: &mut i32) {
    let mut _unused_d3: f64 = 0.0f64;
    let mut _unused_d4: f64 = 0.0f64;
    let mut _unused_id2: i32 = 0i32;
    let mut _unused_d5: f64 = 0.0f64;
    let mut _unused_d6: f64 = 0.0f64;
    let mut _unused_id5: i32 = 0i32;
    csumm_impl(3000001, d1, d2, id1, &mut _unused_d3, &mut _unused_d4, &mut _unused_id2, &mut _unused_d5, &mut _unused_d6, &mut _unused_id5)
}

#[cfg(test)]
#[allow(unused_mut)]
mod rusty_parity_tests {
    use super::*;

    #[test]
    fn csumm_matches_gfortran_oracle_bit_exact() {
        let mut out = String::new();
        // ---- CASE 1 ----
        {
            let mut a_d1: f64 = 1.500000_f64;
            let mut a_d2: f64 = -1.500000_f64;
            let mut a_id1: i32 = 2i32;
            let mut a_d3: f64 = 0.500000_f64;
            let mut a_d4: f64 = 3.000000_f64;
            let mut a_id2: i32 = 4i32;
            let mut a_d5: f64 = 3.250000_f64;
            let mut a_d6: f64 = -0.250000_f64;
            let mut a_id5: i32 = 3i32;
            csumm(&mut a_d1, &mut a_d2, &mut a_id1, &mut a_d3, &mut a_d4, &mut a_id2, &mut a_d5, &mut a_d6, &mut a_id5);
            out.push_str(&format!("CASE {:2}\n", 1));
            out.push_str(&format!("      D1({:4})={:016X}\n", 1, a_d1.to_bits()));
            out.push_str(&format!("      D2({:4})={:016X}\n", 1, a_d2.to_bits()));
            out.push_str(&format!("     ID1({:4})={:08X}\n", 1, a_id1 as u32));
            out.push_str(&format!("      D3({:4})={:016X}\n", 1, a_d3.to_bits()));
            out.push_str(&format!("      D4({:4})={:016X}\n", 1, a_d4.to_bits()));
            out.push_str(&format!("     ID2({:4})={:08X}\n", 1, a_id2 as u32));
            out.push_str(&format!("      D5({:4})={:016X}\n", 1, a_d5.to_bits()));
            out.push_str(&format!("      D6({:4})={:016X}\n", 1, a_d6.to_bits()));
            out.push_str(&format!("     ID5({:4})={:08X}\n", 1, a_id5 as u32));
        }
        // ---- CASE 2 ----
        {
            let mut a_d1: f64 = 2.250000_f64;
            let mut a_d2: f64 = 2.750000_f64;
            let mut a_id1: i32 = 0i32;
            let mut a_d3: f64 = -1.250000_f64;
            let mut a_d4: f64 = 1.000000_f64;
            let mut a_id2: i32 = 0i32;
            let mut a_d5: f64 = -2.250000_f64;
            let mut a_d6: f64 = 3.500000_f64;
            let mut a_id5: i32 = 0i32;
            csumm(&mut a_d1, &mut a_d2, &mut a_id1, &mut a_d3, &mut a_d4, &mut a_id2, &mut a_d5, &mut a_d6, &mut a_id5);
            out.push_str(&format!("CASE {:2}\n", 2));
            out.push_str(&format!("      D1({:4})={:016X}\n", 1, a_d1.to_bits()));
            out.push_str(&format!("      D2({:4})={:016X}\n", 1, a_d2.to_bits()));
            out.push_str(&format!("     ID1({:4})={:08X}\n", 1, a_id1 as u32));
            out.push_str(&format!("      D3({:4})={:016X}\n", 1, a_d3.to_bits()));
            out.push_str(&format!("      D4({:4})={:016X}\n", 1, a_d4.to_bits()));
            out.push_str(&format!("     ID2({:4})={:08X}\n", 1, a_id2 as u32));
            out.push_str(&format!("      D5({:4})={:016X}\n", 1, a_d5.to_bits()));
            out.push_str(&format!("      D6({:4})={:016X}\n", 1, a_d6.to_bits()));
            out.push_str(&format!("     ID5({:4})={:08X}\n", 1, a_id5 as u32));
        }
        // ---- CASE 3 ----
        {
            let mut a_d1: f64 = -2.500000_f64;
            let mut a_d2: f64 = 0.500000_f64;
            let mut a_id1: i32 = -1i32;
            let mut a_d3: f64 = 3.500000_f64;
            let mut a_d4: f64 = -1.000000_f64;
            let mut a_id2: i32 = -3i32;
            let mut a_d5: f64 = -3.250000_f64;
            let mut a_d6: f64 = 2.000000_f64;
            let mut a_id5: i32 = -3i32;
            csumm(&mut a_d1, &mut a_d2, &mut a_id1, &mut a_d3, &mut a_d4, &mut a_id2, &mut a_d5, &mut a_d6, &mut a_id5);
            out.push_str(&format!("CASE {:2}\n", 3));
            out.push_str(&format!("      D1({:4})={:016X}\n", 1, a_d1.to_bits()));
            out.push_str(&format!("      D2({:4})={:016X}\n", 1, a_d2.to_bits()));
            out.push_str(&format!("     ID1({:4})={:08X}\n", 1, a_id1 as u32));
            out.push_str(&format!("      D3({:4})={:016X}\n", 1, a_d3.to_bits()));
            out.push_str(&format!("      D4({:4})={:016X}\n", 1, a_d4.to_bits()));
            out.push_str(&format!("     ID2({:4})={:08X}\n", 1, a_id2 as u32));
            out.push_str(&format!("      D5({:4})={:016X}\n", 1, a_d5.to_bits()));
            out.push_str(&format!("      D6({:4})={:016X}\n", 1, a_d6.to_bits()));
            out.push_str(&format!("     ID5({:4})={:08X}\n", 1, a_id5 as u32));
        }
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/csumm.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
