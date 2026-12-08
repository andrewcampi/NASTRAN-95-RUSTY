//! Port of `vendor/nastran95/mis/cnstdd.f` (`SUBROUTINE CNSTDD`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

#[allow(unused_mut, unused_variables, unused_assignments, clippy::all)]
/// Port of Fortran `SUBROUTINE CNSTDD`.
pub fn cnstdd(ctx: &mut crate::commons::Context) {
    let mut d0: f32 = 0.0f32;
    // PI IS THE SINGLE PRECISION VALUE OF PI
    ctx.condas.set_f32(1, (3.141592653589793238462643e0_f64) as f32);
    // DPI IS THE DOUBLE PRECISION VALUE OF PI
    ctx.condad.set_f64(1, 3.141592653589793238462643e0_f64);
    // TWOPI IS THE SINGLE PRECISION VALUE OF 2*PI
    ctx.condas.set_f32(2, (6.283185307179586476925287e0_f64) as f32);
    // D2PI IS THE DOUBLE PRECISION VALUE OF 2*PI
    ctx.condad.set_f64(3, 6.283185307179586476925287e0_f64);
    // RADEG IS THE SINGLE PRECISION CONVERSION FACTOR FROM RADIANS TO
    // DEGREES
    ctx.condas.set_f32(3, (57.295779513082320876798155e0_f64) as f32);
    // RADDEG IS THE DOUBLE PRECISION CONVERSION FACTOR FROM RADIANS TO
    // DEGREES
    ctx.condad.set_f64(5, 57.295779513082320876798155e0_f64);
    // DEGRA IS THE SINGLE PRECISIONCONVERSION FACTOR FROM DEGREES TO
    // RADIANS
    ctx.condas.set_f32(4, (0.017453292519943295769237e0_f64) as f32);
    // DEGRAD IS THE DOUBLE PRECISION CONVERSION FACTOR FROM DEGREES TO
    // RADIANS
    ctx.condad.set_f64(7, 0.017453292519943295769237e0_f64);
    // S4PISQ IS THE SINGLE PRECISION VALUE OF 4*PI**2
    ctx.condas.set_f32(5, (39.478417604357434475337964e0_f64) as f32);
    // D4PISQ IS THE DOUBLE PRECISION VALUE OF 4*PI**2
    ctx.condad.set_f64(9, 39.478417604357434475337964e0_f64);
    return;
}

#[cfg(test)]
#[allow(unused_mut)]
mod rusty_parity_tests {
    use super::*;

    #[test]
    fn cnstdd_matches_gfortran_oracle_bit_exact() {
        let mut out = String::new();
        // ---- CASE 1 ----
        {
            let mut ctx = crate::commons::Context::new();
            ctx.condad = etch_f77_rt::WordBuf::new(2048);
            ctx.condad.set_i32(1, 1);
            ctx.condad.set_i32(2, 2);
            ctx.condad.set_i32(3, 3);
            ctx.condad.set_i32(4, 4);
            ctx.condad.set_i32(5, 5);
            ctx.condad.set_i32(6, 6);
            ctx.condad.set_i32(7, 0);
            ctx.condad.set_i32(8, 1);
            ctx.condad.set_i32(9, 2);
            ctx.condad.set_i32(10, 3);
            ctx.condad.set_i32(11, 4);
            ctx.condad.set_i32(12, 5);
            ctx.condad.set_i32(13, 6);
            ctx.condad.set_i32(14, 0);
            ctx.condad.set_i32(15, 1);
            ctx.condad.set_i32(16, 2);
            ctx.condas = etch_f77_rt::WordBuf::new(2048);
            ctx.condas.set_i32(1, 1);
            ctx.condas.set_i32(2, 2);
            ctx.condas.set_i32(3, 3);
            ctx.condas.set_i32(4, 4);
            ctx.condas.set_i32(5, 5);
            ctx.condas.set_i32(6, 6);
            ctx.condas.set_i32(7, 0);
            ctx.condas.set_i32(8, 1);
            ctx.condas.set_i32(9, 2);
            ctx.condas.set_i32(10, 3);
            ctx.condas.set_i32(11, 4);
            ctx.condas.set_i32(12, 5);
            ctx.condas.set_i32(13, 6);
            ctx.condas.set_i32(14, 0);
            ctx.condas.set_i32(15, 1);
            ctx.condas.set_i32(16, 2);
            cnstdd(&mut ctx);
            out.push_str(&format!("CASE {:2}\n", 1));
            for w in 1..=2048i32 {
                let v = ctx.condad.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  CONDAD({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.condas.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  CONDAS({:4})={:08X}\n", w, v as u32));
                }
            }
        }
        // ---- CASE 2 ----
        {
            let mut ctx = crate::commons::Context::new();
            ctx.condad = etch_f77_rt::WordBuf::new(2048);
            ctx.condad.set_i32(1, 4);
            ctx.condad.set_i32(2, 5);
            ctx.condad.set_i32(3, 6);
            ctx.condad.set_i32(4, 0);
            ctx.condad.set_i32(5, 1);
            ctx.condad.set_i32(6, 2);
            ctx.condad.set_i32(7, 3);
            ctx.condad.set_i32(8, 4);
            ctx.condad.set_i32(9, 5);
            ctx.condad.set_i32(10, 6);
            ctx.condad.set_i32(11, 0);
            ctx.condad.set_i32(12, 1);
            ctx.condad.set_i32(13, 2);
            ctx.condad.set_i32(14, 3);
            ctx.condad.set_i32(15, 4);
            ctx.condad.set_i32(16, 5);
            ctx.condas = etch_f77_rt::WordBuf::new(2048);
            ctx.condas.set_i32(1, 4);
            ctx.condas.set_i32(2, 5);
            ctx.condas.set_i32(3, 6);
            ctx.condas.set_i32(4, 0);
            ctx.condas.set_i32(5, 1);
            ctx.condas.set_i32(6, 2);
            ctx.condas.set_i32(7, 3);
            ctx.condas.set_i32(8, 4);
            ctx.condas.set_i32(9, 5);
            ctx.condas.set_i32(10, 6);
            ctx.condas.set_i32(11, 0);
            ctx.condas.set_i32(12, 1);
            ctx.condas.set_i32(13, 2);
            ctx.condas.set_i32(14, 3);
            ctx.condas.set_i32(15, 4);
            ctx.condas.set_i32(16, 5);
            cnstdd(&mut ctx);
            out.push_str(&format!("CASE {:2}\n", 2));
            for w in 1..=2048i32 {
                let v = ctx.condad.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  CONDAD({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.condas.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  CONDAS({:4})={:08X}\n", w, v as u32));
                }
            }
        }
        // ---- CASE 3 ----
        {
            let mut ctx = crate::commons::Context::new();
            ctx.condad = etch_f77_rt::WordBuf::new(2048);
            ctx.condad.set_i32(1, 0);
            ctx.condad.set_i32(2, 1);
            ctx.condad.set_i32(3, 2);
            ctx.condad.set_i32(4, 3);
            ctx.condad.set_i32(5, 4);
            ctx.condad.set_i32(6, 5);
            ctx.condad.set_i32(7, 6);
            ctx.condad.set_i32(8, 0);
            ctx.condad.set_i32(9, 1);
            ctx.condad.set_i32(10, 2);
            ctx.condad.set_i32(11, 3);
            ctx.condad.set_i32(12, 4);
            ctx.condad.set_i32(13, 5);
            ctx.condad.set_i32(14, 6);
            ctx.condad.set_i32(15, 0);
            ctx.condad.set_i32(16, 1);
            ctx.condas = etch_f77_rt::WordBuf::new(2048);
            ctx.condas.set_i32(1, 0);
            ctx.condas.set_i32(2, 1);
            ctx.condas.set_i32(3, 2);
            ctx.condas.set_i32(4, 3);
            ctx.condas.set_i32(5, 4);
            ctx.condas.set_i32(6, 5);
            ctx.condas.set_i32(7, 6);
            ctx.condas.set_i32(8, 0);
            ctx.condas.set_i32(9, 1);
            ctx.condas.set_i32(10, 2);
            ctx.condas.set_i32(11, 3);
            ctx.condas.set_i32(12, 4);
            ctx.condas.set_i32(13, 5);
            ctx.condas.set_i32(14, 6);
            ctx.condas.set_i32(15, 0);
            ctx.condas.set_i32(16, 1);
            cnstdd(&mut ctx);
            out.push_str(&format!("CASE {:2}\n", 3));
            for w in 1..=2048i32 {
                let v = ctx.condad.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  CONDAD({:4})={:08X}\n", w, v as u32));
                }
            }
            for w in 1..=2048i32 {
                let v = ctx.condas.get_i32(w);
                if v != 0 {
                    out.push_str(&format!("  CONDAS({:4})={:08X}\n", w, v as u32));
                }
            }
        }
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/cnstdd.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
