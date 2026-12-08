//! Port of `vendor/nastran95/mis/subi.f` (`SUBROUTINE SUBI`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

#[allow(unused_mut, unused_variables, unused_assignments, clippy::all)]
/// Port of Fortran `SUBROUTINE SUBI`.
pub fn subi(da: f32, dzb: f32, dyb: f32, dar: f32, deta: f32, dzeta: f32, dcgam: f32, dsgam: f32, dee: f32, dxi: f32, tl: f32, detai: &mut f32, dzetai: &mut f32, dcgami: &mut f32, dsgami: &mut f32, deei: &mut f32, dtlami: &mut f32, dmuy: &mut f32, dmuz: &mut f32, infl: i32, ioutfl: &mut i32) {
    let mut abar: f32 = 0.0f32;
    let mut abar2: f32 = 0.0f32;
    let mut costh: f32 = 0.0f32;
    let mut ct2: f32 = 0.0f32;
    let mut ct3: f32 = 0.0f32;
    let mut delxi: f32 = 0.0f32;
    let mut dxi1: f32 = 0.0f32;
    let mut dxi2: f32 = 0.0f32;
    let mut dybm: f32 = 0.0f32;
    let mut dybp: f32 = 0.0f32;
    let mut dzbm: f32 = 0.0f32;
    let mut dzbp: f32 = 0.0f32;
    let mut eps: f32 = 0.0f32;
    let mut eta1: f32 = 0.0f32;
    let mut eta2: f32 = 0.0f32;
    let mut etai1: f32 = 0.0f32;
    let mut etai2: f32 = 0.0f32;
    let mut igo: i32 = 0i32;
    let mut par3: f32 = 0.0f32;
    let mut paren: f32 = 0.0f32;
    let mut part1: f32 = 0.0f32;
    let mut part2: f32 = 0.0f32;
    let mut psqr: f32 = 0.0f32;
    let mut rho12: f32 = 0.0f32;
    let mut rho2: f32 = 0.0f32;
    let mut rho22: f32 = 0.0f32;
    let mut rho4: f32 = 0.0f32;
    let mut sinth: f32 = 0.0f32;
    let mut st2: f32 = 0.0f32;
    let mut st3: f32 = 0.0f32;
    let mut tedif: f32 = 0.0f32;
    let mut trm1: f32 = 0.0f32;
    let mut trm2: f32 = 0.0f32;
    let mut xetai: f32 = 0.0f32;
    let mut xzetai: f32 = 0.0f32;
    let mut ycbar: f32 = 0.0f32;
    let mut zcbar: f32 = 0.0f32;
    let mut zeta1: f32 = 0.0f32;
    let mut zeta2: f32 = 0.0f32;
    let mut zeti1: f32 = 0.0f32;
    let mut zeti2: f32 = 0.0f32;
    let mut __label: i32 = 0;
    'dispatch: loop {
        match __label {
            0 => {
                // COMPUTES THE IMAGE POINT COORDINATES INSIDE ASSOCIATED BODIES AND
                // THE  MU-Z  MU-Y  ELEMENTS USED IN SUBROUTINE FWMW
                eps = 0.1_f32*dee;
                *dmuy = 0.0_f32;
                *dmuz = 0.0_f32;
                igo = 1;
                psqr = f32::sqrt((((deta-dyb)*dar)).powi(2) + ((dzeta-dzb)).powi(2));
                costh = (deta -dyb)*dar/psqr;
                sinth = (dzeta-dzb)/psqr;
                ct2 = costh*costh;
                st2 = sinth*sinth;
                ct3 = costh*ct2;
                st3 = sinth*st2;
                ycbar = da*(1.0_f32-dar*dar)*ct3 + dyb;
                zcbar = da*(dar*dar-1.0_f32)*st3/dar + dzb;
                paren = st2 + dar*dar*ct2;
                par3 = paren*(paren).powi(2);
                abar = da*f32::sqrt(par3)/dar;
                abar2 = abar*abar;
                if infl != 0 {
                    __label = 300;
                    continue 'dispatch;
                }
                eta1 = deta - dee*dcgam;
                eta2 = deta + dee*dcgam;
                zeta1 = dzeta - dee*dsgam;
                zeta2 = dzeta + dee*dsgam;
                rho12 = ((eta1 - ycbar)).powi(2) + ((zeta1-zcbar)).powi(2);
                rho22 = ((eta2 - ycbar)).powi(2) + ((zeta2-zcbar)).powi(2);
                etai1 = ycbar + (eta1-ycbar)*abar2/rho12;
                etai2 = ycbar + (eta2-ycbar)*abar2/rho22;
                zeti1 = zcbar + (zeta1-zcbar)*abar2/rho12;
                zeti2 = zcbar + (zeta2-zcbar)*abar2/rho22;
                *deei = f32::sqrt(((etai2-etai1)).powi(2) + ((zeti2-zeti1)).powi(2))/2.0_f32;
                *detai = (etai1 + etai2)/2.0_f32;
                *dzetai = (zeti1 + zeti2)/2.0_f32;
                *dcgami = -(etai2 - etai1)/(2.0_f32**deei);
                *dsgami = -(zeti2 - zeti1)/(2.0_f32**deei);
                dxi1 = dxi - dee*tl;
                dxi2 = dxi + dee*tl;
                delxi = dxi1 - dxi2;
                *dtlami = delxi/(2.0_f32**deei);
                if f32::abs(dar-1.0_f32) <= 0.0001 {
                    __label = 420;
                    continue 'dispatch;
                }
                __label = 301;
                continue 'dispatch;
            }
            300 => {
                rho2 = ((deta-ycbar)).powi(2) + ((dzeta-zcbar)).powi(2);
                rho4 = rho2*rho2;
                *detai = ycbar + (deta -ycbar)*abar2/rho2;
                *dzetai = zcbar + (dzeta-zcbar)*abar2/rho2;
                __label = 301;
            }
            301 => {
                match igo {
                    1 => { __label = 302; continue 'dispatch; }
                    2 => { __label = 303; continue 'dispatch; }
                    3 => { __label = 304; continue 'dispatch; }
                    _ => {}
                }
                __label = 302;
            }
            302 => {
                xetai = *detai;
                xzetai = *dzetai;
                __label = 307;
                continue 'dispatch;
            }
            303 => {
                xetai = etai1;
                xzetai = zeti1;
                __label = 307;
                continue 'dispatch;
            }
            304 => {
                xetai = etai2;
                xzetai = zeti2;
                __label = 307;
            }
            307 => {
                if dar < 1.0 {
                    __label = 310;
                    continue 'dispatch;
                }
                dybm = dyb - eps;
                dybp = dyb + eps;
                if deta >= dyb && xetai < dybm {
                    __label = 325;
                    continue 'dispatch;
                }
                if deta <= dyb && xetai > dybp {
                    __label = 325;
                    continue 'dispatch;
                }
                __label = 320;
                continue 'dispatch;
            }
            310 => {
                dzbm = dzb - eps;
                dzbp = dzb + eps;
                if dzeta >= dzb && xzetai < dzbm {
                    __label = 325;
                    continue 'dispatch;
                }
                if dzeta <= dzb && xzetai > dzbp {
                    __label = 325;
                    continue 'dispatch;
                }
                __label = 320;
            }
            320 => {
                part1 = (((xetai - dyb)/da)).powi(2);
                part2 = (((xzetai - dzb)/(da*dar))).powi(2);
                tedif = part1 + part2 - 1.0_f32;
                if infl == 0 {
                    __label = 400;
                    continue 'dispatch;
                }
                if tedif <= eps {
                    __label = 330;
                    continue 'dispatch;
                }
                __label = 325;
            }
            325 => {
                *ioutfl = 0;
                __label = 500;
                continue 'dispatch;
            }
            330 => {
                *ioutfl = 1;
                trm1 = ((deta-ycbar)).powi(2) - ((dzeta-zcbar)).powi(2);
                trm2 = 2.0_f32*(deta-ycbar)*(dzeta-zcbar);
                *dmuy = -(-dsgam*trm1 + dcgam*trm2)*abar2/rho4;
                *dmuz = -(-dsgam*trm2 - dcgam*trm1)*abar2/rho4;
                __label = 500;
                continue 'dispatch;
            }
            400 => {
                if tedif > eps {
                    __label = 325;
                    continue 'dispatch;
                }
                if igo == 3 {
                    __label = 420;
                    continue 'dispatch;
                }
                igo = igo + 1;
                __label = 301;
                continue 'dispatch;
            }
            420 => {
                *ioutfl = 1;
                __label = 500;
            }
            500 => {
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
    fn subi_matches_gfortran_oracle_bit_exact() {
        let mut out = String::new();
        // ---- CASE 1 ----
        {
            let mut a_da: f32 = -3.000000_f32;
            let mut a_dzb: f32 = 2.250000_f32;
            let mut a_dyb: f32 = -2.000000_f32;
            let mut a_dar: f32 = 2.500000_f32;
            let mut a_deta: f32 = 0.750000_f32;
            let mut a_dzeta: f32 = 3.500000_f32;
            let mut a_dcgam: f32 = 3.250000_f32;
            let mut a_dsgam: f32 = -1.500000_f32;
            let mut a_dee: f32 = -3.500000_f32;
            let mut a_dxi: f32 = -2.750000_f32;
            let mut a_tl: f32 = -2.250000_f32;
            let mut a_detai: f32 = 0.500000_f32;
            let mut a_dzetai: f32 = 0.250000_f32;
            let mut a_dcgami: f32 = -0.500000_f32;
            let mut a_dsgami: f32 = -2.500000_f32;
            let mut a_deei: f32 = -2.250000_f32;
            let mut a_dtlami: f32 = 1.000000_f32;
            let mut a_dmuy: f32 = -2.500000_f32;
            let mut a_dmuz: f32 = -1.750000_f32;
            let mut a_infl: i32 = 5i32;
            let mut a_ioutfl: i32 = 4i32;
            subi(a_da, a_dzb, a_dyb, a_dar, a_deta, a_dzeta, a_dcgam, a_dsgam, a_dee, a_dxi, a_tl, &mut a_detai, &mut a_dzetai, &mut a_dcgami, &mut a_dsgami, &mut a_deei, &mut a_dtlami, &mut a_dmuy, &mut a_dmuz, a_infl, &mut a_ioutfl);
            out.push_str(&format!("CASE {:2}\n", 1));
            out.push_str(&format!("   DETAI({:4})={:08X}\n", 1, a_detai.to_bits()));
            out.push_str(&format!("  DZETAI({:4})={:08X}\n", 1, a_dzetai.to_bits()));
            out.push_str(&format!("  DCGAMI({:4})={:08X}\n", 1, a_dcgami.to_bits()));
            out.push_str(&format!("  DSGAMI({:4})={:08X}\n", 1, a_dsgami.to_bits()));
            out.push_str(&format!("    DEEI({:4})={:08X}\n", 1, a_deei.to_bits()));
            out.push_str(&format!("  DTLAMI({:4})={:08X}\n", 1, a_dtlami.to_bits()));
            out.push_str(&format!("    DMUY({:4})={:08X}\n", 1, a_dmuy.to_bits()));
            out.push_str(&format!("    DMUZ({:4})={:08X}\n", 1, a_dmuz.to_bits()));
            out.push_str(&format!("  IOUTFL({:4})={:08X}\n", 1, a_ioutfl as u32));
        }
        // ---- CASE 2 ----
        {
            let mut a_da: f32 = -0.250000_f32;
            let mut a_dzb: f32 = -3.250000_f32;
            let mut a_dyb: f32 = 3.500000_f32;
            let mut a_dar: f32 = 1.500000_f32;
            let mut a_deta: f32 = -0.500000_f32;
            let mut a_dzeta: f32 = -2.000000_f32;
            let mut a_dcgam: f32 = -2.750000_f32;
            let mut a_dsgam: f32 = 2.250000_f32;
            let mut a_dee: f32 = -3.500000_f32;
            let mut a_dxi: f32 = -2.250000_f32;
            let mut a_tl: f32 = -2.000000_f32;
            let mut a_detai: f32 = -1.000000_f32;
            let mut a_dzetai: f32 = -3.500000_f32;
            let mut a_dcgami: f32 = -2.750000_f32;
            let mut a_dsgami: f32 = -0.250000_f32;
            let mut a_deei: f32 = 3.500000_f32;
            let mut a_dtlami: f32 = 2.250000_f32;
            let mut a_dmuy: f32 = -2.000000_f32;
            let mut a_dmuz: f32 = 1.000000_f32;
            let mut a_infl: i32 = 0i32;
            let mut a_ioutfl: i32 = 0i32;
            subi(a_da, a_dzb, a_dyb, a_dar, a_deta, a_dzeta, a_dcgam, a_dsgam, a_dee, a_dxi, a_tl, &mut a_detai, &mut a_dzetai, &mut a_dcgami, &mut a_dsgami, &mut a_deei, &mut a_dtlami, &mut a_dmuy, &mut a_dmuz, a_infl, &mut a_ioutfl);
            out.push_str(&format!("CASE {:2}\n", 2));
            out.push_str(&format!("   DETAI({:4})={:08X}\n", 1, a_detai.to_bits()));
            out.push_str(&format!("  DZETAI({:4})={:08X}\n", 1, a_dzetai.to_bits()));
            out.push_str(&format!("  DCGAMI({:4})={:08X}\n", 1, a_dcgami.to_bits()));
            out.push_str(&format!("  DSGAMI({:4})={:08X}\n", 1, a_dsgami.to_bits()));
            out.push_str(&format!("    DEEI({:4})={:08X}\n", 1, a_deei.to_bits()));
            out.push_str(&format!("  DTLAMI({:4})={:08X}\n", 1, a_dtlami.to_bits()));
            out.push_str(&format!("    DMUY({:4})={:08X}\n", 1, a_dmuy.to_bits()));
            out.push_str(&format!("    DMUZ({:4})={:08X}\n", 1, a_dmuz.to_bits()));
            out.push_str(&format!("  IOUTFL({:4})={:08X}\n", 1, a_ioutfl as u32));
        }
        // ---- CASE 3 ----
        {
            let mut a_da: f32 = -3.250000_f32;
            let mut a_dzb: f32 = -3.750000_f32;
            let mut a_dyb: f32 = -1.250000_f32;
            let mut a_dar: f32 = -1.000000_f32;
            let mut a_deta: f32 = 0.250000_f32;
            let mut a_dzeta: f32 = 3.000000_f32;
            let mut a_dcgam: f32 = 0.750000_f32;
            let mut a_dsgam: f32 = 0.750000_f32;
            let mut a_dee: f32 = 0.250000_f32;
            let mut a_dxi: f32 = 1.000000_f32;
            let mut a_tl: f32 = -3.000000_f32;
            let mut a_detai: f32 = -1.250000_f32;
            let mut a_dzetai: f32 = 2.500000_f32;
            let mut a_dcgami: f32 = -1.750000_f32;
            let mut a_dsgami: f32 = 1.500000_f32;
            let mut a_deei: f32 = 0.500000_f32;
            let mut a_dtlami: f32 = 2.000000_f32;
            let mut a_dmuy: f32 = -2.250000_f32;
            let mut a_dmuz: f32 = -1.750000_f32;
            let mut a_infl: i32 = -3i32;
            let mut a_ioutfl: i32 = -4i32;
            subi(a_da, a_dzb, a_dyb, a_dar, a_deta, a_dzeta, a_dcgam, a_dsgam, a_dee, a_dxi, a_tl, &mut a_detai, &mut a_dzetai, &mut a_dcgami, &mut a_dsgami, &mut a_deei, &mut a_dtlami, &mut a_dmuy, &mut a_dmuz, a_infl, &mut a_ioutfl);
            out.push_str(&format!("CASE {:2}\n", 3));
            out.push_str(&format!("   DETAI({:4})={:08X}\n", 1, a_detai.to_bits()));
            out.push_str(&format!("  DZETAI({:4})={:08X}\n", 1, a_dzetai.to_bits()));
            out.push_str(&format!("  DCGAMI({:4})={:08X}\n", 1, a_dcgami.to_bits()));
            out.push_str(&format!("  DSGAMI({:4})={:08X}\n", 1, a_dsgami.to_bits()));
            out.push_str(&format!("    DEEI({:4})={:08X}\n", 1, a_deei.to_bits()));
            out.push_str(&format!("  DTLAMI({:4})={:08X}\n", 1, a_dtlami.to_bits()));
            out.push_str(&format!("    DMUY({:4})={:08X}\n", 1, a_dmuy.to_bits()));
            out.push_str(&format!("    DMUZ({:4})={:08X}\n", 1, a_dmuz.to_bits()));
            out.push_str(&format!("  IOUTFL({:4})={:08X}\n", 1, a_ioutfl as u32));
        }
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/subi.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
