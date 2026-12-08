//! Port of `vendor/nastran95/mis/idf2.f` (`SUBROUTINE IDF2`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

#[allow(unused_mut, unused_variables, unused_assignments, unused_parens, clippy::all)]
/// Port of Fortran `SUBROUTINE IDF2`.
pub fn idf2(ee: f32, e2: f32, eta01: f32, zet01: f32, a2r: f32, a2i: f32, b2r: f32, b2i: f32, c2r: f32, c2i: f32, r1sqx: f32, diijr: &mut f32, diiji: &mut f32) {
    let mut alpha: f32 = 0.0f32;
    let mut arga: f32 = 0.0f32;
    let mut argt: f32 = 0.0f32;
    let mut atana: f32 = 0.0f32;
    let mut azet: f32 = 0.0f32;
    let mut coef: f32 = 0.0f32;
    let mut den2: f32 = 0.0f32;
    let mut den3: f32 = 0.0f32;
    let mut dena: f32 = 0.0f32;
    let mut denb: f32 = 0.0f32;
    let mut deno: f32 = 0.0f32;
    let mut eps: f32 = 0.0f32;
    let mut eta02: f32 = 0.0f32;
    let mut fac2a: f32 = 0.0f32;
    let mut fac2b: f32 = 0.0f32;
    let mut fac3a: f32 = 0.0f32;
    let mut fac3b: f32 = 0.0f32;
    let mut faci: f32 = 0.0f32;
    let mut facr: f32 = 0.0f32;
    let mut funct: f32 = 0.0f32;
    let mut le: i32 = 0i32;
    let mut parn: f32 = 0.0f32;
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
    let mut up1i: f32 = 0.0f32;
    let mut up1r: f32 = 0.0f32;
    let mut up2i: f32 = 0.0f32;
    let mut up2r: f32 = 0.0f32;
    let mut zet02: f32 = 0.0f32;
    let mut __label: i32 = 0;
    'dispatch: loop {
        match __label {
            0 => {
                // ***   INTEGRATES THE NONPLANAR PARTS OF THE INCREMENTAL
                // OSCILLATORY KERNELS FOR UNSTEADY CASES
                eps = 0.0001_f32;
                azet = f32::abs(zet01);
                deno = r1sqx-e2;
                parn = (eta01).powi(2) + (zet01).powi(2);
                facr = parn*a2r + eta01*b2r + c2r;
                faci = parn*a2i + eta01*b2i + c2i;
                eta02 = (eta01).powi(2);
                zet02 = (zet01).powi(2);
                if (azet/ee) <= 0.001 {
                    __label = 120;
                    continue 'dispatch;
                }
                test0 = f32::abs((r1sqx-e2)/(2.0_f32*ee*azet));
                if test0 > 0.1 {
                    __label = 120;
                    continue 'dispatch;
                }
                den2 = (eta01+ee).powi(2)+zet02;
                den3 = (eta01-ee).powi(2)+zet02;
                fac2a = r1sqx*eta01+(eta02-zet02)*ee;
                fac3a = r1sqx*eta01-(eta02-zet02)*ee;
                fac2b = r1sqx+eta01*ee;
                fac3b = r1sqx-eta01*ee;
                trm2r = (fac2a*a2r+fac2b*b2r+(eta01+ee)*c2r)/den2;
                trm2i = (fac2a*a2i+fac2b*b2i+(eta01+ee)*c2i)/den2;
                trm3r = -(fac3a*a2r+fac3b*b2r+(eta01-ee)*c2r)/den3;
                trm3i = -(fac3a*a2i+fac3b*b2i+(eta01-ee)*c2i)/den3;
                if test0 <= 0.0001 {
                    __label = 110;
                    continue 'dispatch;
                }
                coef = (2.0_f32*ee)/(r1sqx-e2);
                arga = coef*zet01;
                test = f32::abs(arga);
                if test > 0.3 {
                    __label = 90;
                    continue 'dispatch;
                }
                s = (arga).powi(2);
                ser = 1.0_f32/3.0_f32+s*(-1.0_f32/5.0_f32+s*(1.0_f32/7.0_f32+s*(-1.0_f32/9.0_f32+s*(1.0_f32/11.0_f32-s/13.0_f32))));
                alpha = e2*((coef).powi(2))*ser;
                funct = coef*(1.0_f32-alpha*((zet01).powi(2))/e2);
                __label = 100;
                continue 'dispatch;
            }
            90 => {
                argt = coef*azet;
                atana = f32::atan(argt);
                funct = atana/azet;
                __label = 100;
            }
            100 => {
                trm1r = facr*funct;
                trm1i = faci*funct;
                (*diijr) = (trm1r + trm2r + trm3r)/(2.0_f32*zet02);
                (*diiji) = (trm1i + trm2i + trm3i)/(2.0_f32*zet02);
                __label = 170;
                continue 'dispatch;
            }
            110 => {
                funct = 0.0_f32;
                __label = 100;
                continue 'dispatch;
            }
            120 => {
                dena = (eta01+ee).powi(2) + (zet01).powi(2);
                denb = (eta01-ee).powi(2) + (zet01).powi(2);
                up1r = 2.0_f32*(e2*a2r + c2r);
                up1i = 2.0_f32*(e2*a2i + c2i);
                up2r = 4.0_f32*e2*eta01*b2r;
                up2i = 4.0_f32*e2*eta01*b2i;
                trm1r = (up1r *(r1sqx+e2) + up2r )/(dena*denb);
                trm1i = (up1i *(r1sqx+e2) + up2i )/(dena*denb);
                if (azet/ee) <= 0.001 {
                    __label = 130;
                    continue 'dispatch;
                }
                coef = (2.0_f32*ee)/(r1sqx-e2);
                arga = coef*zet01;
                test = f32::abs(arga);
                if test > 0.3 {
                    __label = 125;
                    continue 'dispatch;
                }
                s = (arga).powi(2);
                ser = 1.0_f32/3.0_f32+s*(-1.0_f32/5.0_f32+s*(1.0_f32/7.0_f32+s*(-1.0_f32/9.0_f32+s*(1.0_f32/11.0_f32-s/13.0_f32))));
                alpha = e2*((coef).powi(2))*ser;
                funct = coef*(1.0_f32-alpha*((zet01).powi(2))/e2);
                __label = 140;
                continue 'dispatch;
            }
            125 => {
                argt = coef*azet;
                atana = f32::atan(argt);
                funct = atana/azet;
                alpha = (e2/zet02)*(1.0_f32-funct*(deno/(2.0_f32*ee)));
                __label = 140;
                continue 'dispatch;
            }
            130 => {
                alpha = ((2.0_f32*e2)/(eta02-e2)).powi(2);
                __label = 140;
            }
            140 => {
                trm2r = -alpha*facr/e2;
                trm2i = -alpha*faci/e2;
                (*diijr) = ee*(trm1r + trm2r)/deno;
                (*diiji) = ee*(trm1i + trm2i)/deno;
                __label = 170;
            }
            170 => {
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
    fn idf2_matches_gfortran_oracle_bit_exact() {
        let mut out = String::new();
        // ---- CASE 1 ----
        {
            let mut a_ee: f32 = -0.250000_f32;
            let mut a_e2: f32 = 1.000000_f32;
            let mut a_eta01: f32 = -0.250000_f32;
            let mut a_zet01: f32 = 0.250000_f32;
            let mut a_a2r: f32 = 1.000000_f32;
            let mut a_a2i: f32 = 0.250000_f32;
            let mut a_b2r: f32 = 0.750000_f32;
            let mut a_b2i: f32 = -1.500000_f32;
            let mut a_c2r: f32 = -3.500000_f32;
            let mut a_c2i: f32 = -1.250000_f32;
            let mut a_r1sqx: f32 = 0.250000_f32;
            let mut a_diijr: f32 = 1.500000_f32;
            let mut a_diiji: f32 = 3.750000_f32;
            idf2(a_ee, a_e2, a_eta01, a_zet01, a_a2r, a_a2i, a_b2r, a_b2i, a_c2r, a_c2i, a_r1sqx, &mut a_diijr, &mut a_diiji);
            out.push_str(&format!("CASE {:2}\n", 1));
            out.push_str(&format!("   DIIJR({:4})={:08X}\n", 1, a_diijr.to_bits()));
            out.push_str(&format!("   DIIJI({:4})={:08X}\n", 1, a_diiji.to_bits()));
        }
        // ---- CASE 2 ----
        {
            let mut a_ee: f32 = -2.250000_f32;
            let mut a_e2: f32 = 1.500000_f32;
            let mut a_eta01: f32 = 1.750000_f32;
            let mut a_zet01: f32 = -1.250000_f32;
            let mut a_a2r: f32 = 2.000000_f32;
            let mut a_a2i: f32 = -1.750000_f32;
            let mut a_b2r: f32 = -2.750000_f32;
            let mut a_b2i: f32 = 2.500000_f32;
            let mut a_c2r: f32 = -3.500000_f32;
            let mut a_c2i: f32 = -2.250000_f32;
            let mut a_r1sqx: f32 = -0.250000_f32;
            let mut a_diijr: f32 = -0.500000_f32;
            let mut a_diiji: f32 = 0.000000_f32;
            idf2(a_ee, a_e2, a_eta01, a_zet01, a_a2r, a_a2i, a_b2r, a_b2i, a_c2r, a_c2i, a_r1sqx, &mut a_diijr, &mut a_diiji);
            out.push_str(&format!("CASE {:2}\n", 2));
            out.push_str(&format!("   DIIJR({:4})={:08X}\n", 1, a_diijr.to_bits()));
            out.push_str(&format!("   DIIJI({:4})={:08X}\n", 1, a_diiji.to_bits()));
        }
        // ---- CASE 3 ----
        {
            let mut a_ee: f32 = 2.250000_f32;
            let mut a_e2: f32 = -1.750000_f32;
            let mut a_eta01: f32 = 3.000000_f32;
            let mut a_zet01: f32 = 2.250000_f32;
            let mut a_a2r: f32 = -0.250000_f32;
            let mut a_a2i: f32 = -1.500000_f32;
            let mut a_b2r: f32 = -1.500000_f32;
            let mut a_b2i: f32 = 3.000000_f32;
            let mut a_c2r: f32 = -3.750000_f32;
            let mut a_c2i: f32 = 2.000000_f32;
            let mut a_r1sqx: f32 = -0.250000_f32;
            let mut a_diijr: f32 = -3.250000_f32;
            let mut a_diiji: f32 = -1.000000_f32;
            idf2(a_ee, a_e2, a_eta01, a_zet01, a_a2r, a_a2i, a_b2r, a_b2i, a_c2r, a_c2i, a_r1sqx, &mut a_diijr, &mut a_diiji);
            out.push_str(&format!("CASE {:2}\n", 3));
            out.push_str(&format!("   DIIJR({:4})={:08X}\n", 1, a_diijr.to_bits()));
            out.push_str(&format!("   DIIJI({:4})={:08X}\n", 1, a_diiji.to_bits()));
        }
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/idf2.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
