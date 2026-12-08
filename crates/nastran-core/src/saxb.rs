//! Port of `vendor/nastran95/mis/saxb.f` (`SUBROUTINE SAXB`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

#[allow(unused_mut, unused_variables, unused_assignments, clippy::all)]
fn saxb_impl(__entry: i32, a: &[f32], b: &[f32], c: &mut [f32]) {
    let mut d: [f32; 3] = [0.0f32; 3];
    let mut __label: i32 = __entry;
    'dispatch: loop {
        match __label {
            0 => {
                // *****
                // SINGLE-PRECISION VERSION
                // THIS ROUTINE PERFORMS A X B INTO C.  (C MAY OVERLAP A OR B IN CORE.)
                // *****
                d[etch_f77_rt::f_idx(1)] = a[etch_f77_rt::f_idx(2)]*b[etch_f77_rt::f_idx(3)] - a[etch_f77_rt::f_idx(3)]*b[etch_f77_rt::f_idx(2)];
                d[etch_f77_rt::f_idx(2)] = a[etch_f77_rt::f_idx(3)]*b[etch_f77_rt::f_idx(1)] - a[etch_f77_rt::f_idx(1)]*b[etch_f77_rt::f_idx(3)];
                d[etch_f77_rt::f_idx(3)] = a[etch_f77_rt::f_idx(1)]*b[etch_f77_rt::f_idx(2)] - a[etch_f77_rt::f_idx(2)]*b[etch_f77_rt::f_idx(1)];
                c[etch_f77_rt::f_idx(1)] = d[etch_f77_rt::f_idx(1)];
                c[etch_f77_rt::f_idx(2)] = d[etch_f77_rt::f_idx(2)];
                c[etch_f77_rt::f_idx(3)] = d[etch_f77_rt::f_idx(3)];
                return;
            }
            3000000 => {
                // THIS ROUTINE PERFORMS A + B INTO C.
                // *****
                c[etch_f77_rt::f_idx(1)] = a[etch_f77_rt::f_idx(1)] + b[etch_f77_rt::f_idx(1)];
                c[etch_f77_rt::f_idx(2)] = a[etch_f77_rt::f_idx(2)] + b[etch_f77_rt::f_idx(2)];
                c[etch_f77_rt::f_idx(3)] = a[etch_f77_rt::f_idx(3)] + b[etch_f77_rt::f_idx(3)];
                return;
            }
            3000001 => {
                // THIS ROUTINE PERFORMS A - B INTO C.
                // *****
                c[etch_f77_rt::f_idx(1)] = a[etch_f77_rt::f_idx(1)] - b[etch_f77_rt::f_idx(1)];
                c[etch_f77_rt::f_idx(2)] = a[etch_f77_rt::f_idx(2)] - b[etch_f77_rt::f_idx(2)];
                c[etch_f77_rt::f_idx(3)] = a[etch_f77_rt::f_idx(3)] - b[etch_f77_rt::f_idx(3)];
                return;
            }
            _ => break,
        }
    }
}

#[allow(unused_mut, unused_variables, unused_assignments, clippy::all)]
/// Port of Fortran `SUBROUTINE SAXB`.
pub fn saxb(a: &[f32], b: &[f32], c: &mut [f32]) {
    saxb_impl(0, a, b, c)
}

#[allow(unused_mut, unused_variables, unused_assignments, clippy::all)]
/// Port of Fortran `ENTRY SAPB` (inside `SAXB`).
pub fn sapb(a: &[f32], b: &[f32], c: &mut [f32]) {
    saxb_impl(3000000, a, b, c)
}

#[allow(unused_mut, unused_variables, unused_assignments, clippy::all)]
/// Port of Fortran `ENTRY SAMB` (inside `SAXB`).
pub fn samb(a: &[f32], b: &[f32], c: &mut [f32]) {
    saxb_impl(3000001, a, b, c)
}

#[cfg(test)]
#[allow(unused_mut)]
mod rusty_parity_tests {
    use super::*;

    #[test]
    fn saxb_matches_gfortran_oracle_bit_exact() {
        let mut out = String::new();
        // ---- CASE 1 ----
        {
            let mut a_a: [f32; 3] = [0.0f32; 3];
            a_a[0] = -3.250000_f32;
            a_a[1] = 0.750000_f32;
            a_a[2] = -1.500000_f32;
            let mut a_b: [f32; 3] = [0.0f32; 3];
            a_b[0] = 0.500000_f32;
            a_b[1] = 3.000000_f32;
            a_b[2] = 0.500000_f32;
            let mut a_c: [f32; 3] = [0.0f32; 3];
            a_c[0] = 2.000000_f32;
            a_c[1] = -3.250000_f32;
            a_c[2] = 2.750000_f32;
            saxb(&a_a, &a_b, &mut a_c);
            out.push_str(&format!("CASE {:2}\n", 1));
            for (idx0, &val) in a_c.iter().enumerate() {
                out.push_str(&format!("       C({:4})={:08X}\n", idx0 + 1, val.to_bits()));
            }
        }
        // ---- CASE 2 ----
        {
            let mut a_a: [f32; 3] = [0.0f32; 3];
            a_a[0] = 0.000000_f32;
            a_a[1] = 0.000000_f32;
            a_a[2] = 0.000000_f32;
            let mut a_b: [f32; 3] = [0.0f32; 3];
            a_b[0] = 0.000000_f32;
            a_b[1] = 0.000000_f32;
            a_b[2] = 0.000000_f32;
            let mut a_c: [f32; 3] = [0.0f32; 3];
            a_c[0] = 0.000000_f32;
            a_c[1] = 0.000000_f32;
            a_c[2] = 0.000000_f32;
            saxb(&a_a, &a_b, &mut a_c);
            out.push_str(&format!("CASE {:2}\n", 2));
            for (idx0, &val) in a_c.iter().enumerate() {
                out.push_str(&format!("       C({:4})={:08X}\n", idx0 + 1, val.to_bits()));
            }
        }
        // ---- CASE 3 ----
        {
            let mut a_a: [f32; 3] = [0.0f32; 3];
            a_a[0] = 1.000000_f32;
            a_a[1] = -1.500000_f32;
            a_a[2] = 2.250000_f32;
            let mut a_b: [f32; 3] = [0.0f32; 3];
            a_b[0] = 3.000000_f32;
            a_b[1] = -0.500000_f32;
            a_b[2] = 3.500000_f32;
            let mut a_c: [f32; 3] = [0.0f32; 3];
            a_c[0] = -3.750000_f32;
            a_c[1] = -2.750000_f32;
            a_c[2] = 2.500000_f32;
            saxb(&a_a, &a_b, &mut a_c);
            out.push_str(&format!("CASE {:2}\n", 3));
            for (idx0, &val) in a_c.iter().enumerate() {
                out.push_str(&format!("       C({:4})={:08X}\n", idx0 + 1, val.to_bits()));
            }
        }
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/saxb.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
