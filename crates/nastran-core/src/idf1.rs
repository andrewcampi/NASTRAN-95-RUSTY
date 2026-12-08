//! Port of `vendor/nastran95/mis/idf1.f` (`SUBROUTINE IDF1`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

#[allow(unused_mut, unused_variables, unused_assignments, unused_parens, clippy::all)]
/// Port of Fortran `SUBROUTINE IDF1`.
pub fn idf1(ee: f32, e2: f32, eta01: f32, zet01: f32, are: f32, aim: f32, bre: f32, bim: f32, cre: f32, cim: f32, r1sqx: f32, xiijr: &mut f32, xiiji: &mut f32) {
    let mut alarg2: f32 = 0.0f32;
    let mut alpha: f32 = 0.0f32;
    let mut arg2: f32 = 0.0f32;
    let mut arga: f32 = 0.0f32;
    let mut argt: f32 = 0.0f32;
    let mut atana: f32 = 0.0f32;
    let mut azet: f32 = 0.0f32;
    let mut coef: f32 = 0.0f32;
    let mut down: f32 = 0.0f32;
    let mut faci: f32 = 0.0f32;
    let mut facr: f32 = 0.0f32;
    let mut funct: f32 = 0.0f32;
    let mut le: i32 = 0i32;
    let mut parn: f32 = 0.0f32;
    let mut parni: f32 = 0.0f32;
    let mut parnr: f32 = 0.0f32;
    let mut pi: f32 = 0.0f32;
    let mut s: f32 = 0.0f32;
    let mut ser: f32 = 0.0f32;
    let mut test: f32 = 0.0f32;
    let mut test0: f32 = 0.0f32;
    let mut test00: f32 = 0.0f32;
    let mut trm1i: f32 = 0.0f32;
    let mut trm1r: f32 = 0.0f32;
    let mut trm2i: f32 = 0.0f32;
    let mut trm2r: f32 = 0.0f32;
    let mut trm3i: f32 = 0.0f32;
    let mut trm3r: f32 = 0.0f32;
    let mut up: f32 = 0.0f32;
    let mut __label: i32 = 0;
    'dispatch: loop {
        match __label {
            0 => {
                // ***   INTEGRATES THE PLANAR PARTS OF THE INCREMENTAL
                // OSCILLATORY KERNELS FOR UNSTEADY CASES
                pi = 3.1415926_f32;
                parn = (eta01).powi(2) - (zet01).powi(2);
                facr = parn*are + eta01*bre + cre;
                faci = parn*aim + eta01*bim + cim;
                parnr = bre/2.0_f32 + eta01*are;
                parni = bim/2.0_f32 + eta01*aim;
                up = (eta01-ee).powi(2) + (zet01).powi(2);
                down = (eta01+ee).powi(2) + (zet01).powi(2);
                arg2 = up/down;
                alarg2 = f32::ln(arg2);
                trm2r = parnr * f32::ln(arg2);
                trm2i = parni * f32::ln(arg2);
                trm3r = 2.0_f32*ee* are;
                trm3i = 2.0_f32*ee* aim;
                azet = f32::abs(zet01);
                if (azet/ee) <= 0.001 {
                    __label = 100;
                    continue 'dispatch;
                }
                test0 = f32::abs((r1sqx-e2)/(2.0_f32*ee*azet));
                if test0 <= 0.0001 {
                    __label = 110;
                    continue 'dispatch;
                }
                coef = (2.0_f32*ee)/(r1sqx-e2);
                arga = coef*zet01;
                test = f32::abs(arga);
                if test <= 0.3 {
                    __label = 120;
                    continue 'dispatch;
                }
                argt = coef*azet;
                atana = f32::atan(argt);
                funct = atana/azet;
                __label = 170;
                continue 'dispatch;
            }
            100 => {
                funct = (2.0_f32*ee)/((eta01).powi(2)-e2);
                __label = 170;
                continue 'dispatch;
            }
            110 => {
                funct = 0.0_f32;
                __label = 170;
                continue 'dispatch;
            }
            120 => {
                s = (arga).powi(2);
                ser = 1.0_f32/3.0_f32+s*(-1.0_f32/5.0_f32+s*(1.0_f32/7.0_f32+s*(-1.0_f32/9.0_f32+s*(1.0_f32/11.0_f32-s/13.0_f32))));
                alpha = e2*((coef).powi(2))*ser;
                funct = coef*(1.0_f32-alpha*((zet01).powi(2))/e2);
                __label = 170;
            }
            170 => {
                trm1r = facr * funct;
                trm1i = faci * funct;
                (*xiijr) = trm1r + trm2r + trm3r;
                (*xiiji) = trm1i + trm2i + trm3i;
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
    fn idf1_matches_gfortran_oracle_bit_exact() {
        let mut out = String::new();
        // ---- CASE 1 ----
        {
            let mut a_ee: f32 = -0.750000_f32;
            let mut a_e2: f32 = -2.000000_f32;
            let mut a_eta01: f32 = -2.250000_f32;
            let mut a_zet01: f32 = 0.750000_f32;
            let mut a_are: f32 = 3.250000_f32;
            let mut a_aim: f32 = -2.250000_f32;
            let mut a_bre: f32 = -1.500000_f32;
            let mut a_bim: f32 = -2.750000_f32;
            let mut a_cre: f32 = 3.250000_f32;
            let mut a_cim: f32 = 1.250000_f32;
            let mut a_r1sqx: f32 = 3.500000_f32;
            let mut a_xiijr: f32 = 1.250000_f32;
            let mut a_xiiji: f32 = 0.750000_f32;
            idf1(a_ee, a_e2, a_eta01, a_zet01, a_are, a_aim, a_bre, a_bim, a_cre, a_cim, a_r1sqx, &mut a_xiijr, &mut a_xiiji);
            out.push_str(&format!("CASE {:2}\n", 1));
            out.push_str(&format!("   XIIJR({:4})={:08X}\n", 1, a_xiijr.to_bits()));
            out.push_str(&format!("   XIIJI({:4})={:08X}\n", 1, a_xiiji.to_bits()));
        }
        // ---- CASE 2 ----
        {
            let mut a_ee: f32 = 0.500000_f32;
            let mut a_e2: f32 = 3.500000_f32;
            let mut a_eta01: f32 = -2.750000_f32;
            let mut a_zet01: f32 = 3.750000_f32;
            let mut a_are: f32 = -1.250000_f32;
            let mut a_aim: f32 = -3.500000_f32;
            let mut a_bre: f32 = -0.750000_f32;
            let mut a_bim: f32 = 3.000000_f32;
            let mut a_cre: f32 = 2.250000_f32;
            let mut a_cim: f32 = 1.000000_f32;
            let mut a_r1sqx: f32 = -2.750000_f32;
            let mut a_xiijr: f32 = -2.500000_f32;
            let mut a_xiiji: f32 = 1.000000_f32;
            idf1(a_ee, a_e2, a_eta01, a_zet01, a_are, a_aim, a_bre, a_bim, a_cre, a_cim, a_r1sqx, &mut a_xiijr, &mut a_xiiji);
            out.push_str(&format!("CASE {:2}\n", 2));
            out.push_str(&format!("   XIIJR({:4})={:08X}\n", 1, a_xiijr.to_bits()));
            out.push_str(&format!("   XIIJI({:4})={:08X}\n", 1, a_xiiji.to_bits()));
        }
        // ---- CASE 3 ----
        {
            let mut a_ee: f32 = -2.500000_f32;
            let mut a_e2: f32 = -1.750000_f32;
            let mut a_eta01: f32 = -0.750000_f32;
            let mut a_zet01: f32 = 0.250000_f32;
            let mut a_are: f32 = -1.750000_f32;
            let mut a_aim: f32 = -2.750000_f32;
            let mut a_bre: f32 = -2.000000_f32;
            let mut a_bim: f32 = 3.250000_f32;
            let mut a_cre: f32 = -0.500000_f32;
            let mut a_cim: f32 = 1.500000_f32;
            let mut a_r1sqx: f32 = -1.250000_f32;
            let mut a_xiijr: f32 = 2.750000_f32;
            let mut a_xiiji: f32 = 3.500000_f32;
            idf1(a_ee, a_e2, a_eta01, a_zet01, a_are, a_aim, a_bre, a_bim, a_cre, a_cim, a_r1sqx, &mut a_xiijr, &mut a_xiiji);
            out.push_str(&format!("CASE {:2}\n", 3));
            out.push_str(&format!("   XIIJR({:4})={:08X}\n", 1, a_xiijr.to_bits()));
            out.push_str(&format!("   XIIJI({:4})={:08X}\n", 1, a_xiiji.to_bits()));
        }
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/idf1.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
