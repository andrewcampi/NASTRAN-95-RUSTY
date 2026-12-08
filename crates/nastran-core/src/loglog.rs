//! Port of `vendor/nastran95/mis/loglog.f` (`SUBROUTINE LOGLOG`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

#[allow(unused_mut, unused_variables, unused_assignments, clippy::all)]
fn loglog_impl(__entry: i32, a: f32, b: f32, c: f32, d: f32, e: f32, f: &mut f32) {
    let mut aa: f32 = 0.0f32;
    let mut bb: f32 = 0.0f32;
    let mut cc: f32 = 0.0f32;
    let mut dd: f32 = 0.0f32;
    let mut ee: f32 = 0.0f32;
    let mut __label: i32 = __entry;
    'dispatch: loop {
        match __label {
            0 => {
                // WRITTEN BY G.CHAN/UNISYS  7/92, THE 1992 SUMMER OLYMPIC WEEK
                // LOG-LOG TABLE LOOKUP           10 +------+------+------+--+
                // D                 *
                // INPUT : A,B, C,D, AND E         8 +------+-------/-----+--+
                // OUTPUT: F                                       /
                // /
                // ALL A,B,C,D,E,F IN LOG          4 +------+----/-+------+--+
                // SCALE                           F            *
                // /
                // LINEAR EVALUATION ON LOG        2 +------+-/-----+------+--+
                // SCALE (NO POLYNOMIAL            B         *
                // EVALUATION)
                // 1 +------+------+------+--+
                // 1      2A  E  4 C    8  10
                aa = f32::log10(a);
                bb = f32::log10(b);
                cc = f32::log10(c) - aa;
                dd = f32::log10(d) - bb;
                ee = f32::log10(e) - aa;
                *f = (10.0_f32).powf((ee*dd/cc + bb));
                return;
            }
            3000000 => {
                // ==========================
                // SEMI-LOG TABLE LOOKUP       10 +--+--+--+--+--+--+--+--+--+
                // D                *
                // INPUT : A,B, C,D, AND E      8 +--+--+--+--+-/+--+--+--+--+
                // OUTPUT: F                                   /
                // /
                // A,C,E IN LINEAR SCALE        4 +--+--+--+-/+--+--+--+--+--+
                // B,D,F IN LOG SCALE           F           *
                // /
                // 2 +--+--+-/+--+--+--+--+--+--+
                // B        *
                // 1 +--+--+--+--+--+--+--+--+--+
                // 0  1  2A 3E 4  C  6  7  8  9
                bb = f32::log10(b);
                cc = c - a;
                dd = f32::log10(d) - bb;
                ee = e - a;
                *f = (10.0_f32).powf((ee*dd/cc + bb));
                return;
            }
            3000001 => {
                // ==========================
                // LOG-SEMI TABLE LOOKUP          10 +-----+-----+-----+--+
                // D                 *
                // INPUT:  A,B, C,D, AND E         8 +-----+-----+--/--+--+
                // OUTPUT: F                                       /
                // 6 +-----+-----+/----+--+
                // A,C,E IN LOG SCALE                            /
                // B,D,F IN LINEAR SCALE           4 +-----+----/+-----+--+
                // F           *
                // 2 +-----+--/--+-----+--+
                // B         *
                // 0 +-----+-----+-----+--+
                // 1     2 A E 4   C 8  10
                aa = f32::log10(a);
                cc = f32::log10(c) - aa;
                dd = d - b;
                ee = f32::log10(e) - aa;
                *f = ee*dd/cc + b;
                return;
            }
            _ => break,
        }
    }
}

#[allow(unused_mut, unused_variables, unused_assignments, clippy::all)]
/// Port of Fortran `SUBROUTINE LOGLOG`.
pub fn loglog(a: f32, b: f32, c: f32, d: f32, e: f32, f: &mut f32) {
    loglog_impl(0, a, b, c, d, e, f)
}

#[allow(unused_mut, unused_variables, unused_assignments, clippy::all)]
/// Port of Fortran `ENTRY SMILOG` (inside `LOGLOG`).
pub fn smilog(a: f32, b: f32, c: f32, d: f32, e: f32, f: &mut f32) {
    loglog_impl(3000000, a, b, c, d, e, f)
}

#[allow(unused_mut, unused_variables, unused_assignments, clippy::all)]
/// Port of Fortran `ENTRY LOGSMI` (inside `LOGLOG`).
pub fn logsmi(a: f32, b: f32, c: f32, d: f32, e: f32, f: &mut f32) {
    loglog_impl(3000001, a, b, c, d, e, f)
}

#[cfg(test)]
#[allow(unused_mut)]
mod rusty_parity_tests {
    use super::*;

    #[test]
    fn loglog_matches_gfortran_oracle_bit_exact() {
        let mut out = String::new();
        // ---- CASE 1 ----
        {
            let mut a_a: f32 = -0.250000_f32;
            let mut a_b: f32 = 3.750000_f32;
            let mut a_c: f32 = -3.250000_f32;
            let mut a_d: f32 = 1.750000_f32;
            let mut a_e: f32 = -2.250000_f32;
            let mut a_f: f32 = 1.250000_f32;
            loglog(a_a, a_b, a_c, a_d, a_e, &mut a_f);
            out.push_str(&format!("CASE {:2}\n", 1));
            out.push_str(&format!("       F({:4})={:08X}\n", 1, a_f.to_bits()));
        }
        // ---- CASE 2 ----
        {
            let mut a_a: f32 = 2.250000_f32;
            let mut a_b: f32 = 0.250000_f32;
            let mut a_c: f32 = -0.750000_f32;
            let mut a_d: f32 = 1.250000_f32;
            let mut a_e: f32 = 3.500000_f32;
            let mut a_f: f32 = 3.000000_f32;
            loglog(a_a, a_b, a_c, a_d, a_e, &mut a_f);
            out.push_str(&format!("CASE {:2}\n", 2));
            out.push_str(&format!("       F({:4})={:08X}\n", 1, a_f.to_bits()));
        }
        // ---- CASE 3 ----
        {
            let mut a_a: f32 = 2.750000_f32;
            let mut a_b: f32 = 3.000000_f32;
            let mut a_c: f32 = 0.500000_f32;
            let mut a_d: f32 = -1.500000_f32;
            let mut a_e: f32 = -0.500000_f32;
            let mut a_f: f32 = -2.250000_f32;
            loglog(a_a, a_b, a_c, a_d, a_e, &mut a_f);
            out.push_str(&format!("CASE {:2}\n", 3));
            out.push_str(&format!("       F({:4})={:08X}\n", 1, a_f.to_bits()));
        }
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/loglog.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
