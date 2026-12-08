//! Port of `vendor/nastran95/mis/fzy2.f` (`SUBROUTINE FZY2`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

#[allow(unused_mut, unused_variables, unused_assignments, unused_parens, clippy::all)]
/// Port of Fortran `SUBROUTINE FZY2`.
pub fn fzy2(xij: f32, x1: f32, x2: f32, eta: f32, zeta: f32, yb: f32, zb: f32, a: f32, beta2: f32, cbar: f32, k: f32, fzzr: &mut f32, fzzi: &mut f32, fzyr: &mut f32, fzyi: &mut f32, fyzr: &mut f32, fyzi: &mut f32, fyyr: &mut f32, fyyi: &mut f32) {
    let mut a2: f32 = 0.0f32;
    let mut arg1: f32 = 0.0f32;
    let mut arg2: f32 = 0.0f32;
    let mut capa: f32 = 0.0f32;
    let mut capdi: f32 = 0.0f32;
    let mut capdr: f32 = 0.0f32;
    let mut ct2: f32 = 0.0f32;
    let mut cth: f32 = 0.0f32;
    let mut delta: f32 = 0.0f32;
    let mut delta2: f32 = 0.0f32;
    let mut delta3: f32 = 0.0f32;
    let mut deno4: f32 = 0.0f32;
    let mut denom: f32 = 0.0f32;
    let mut dx: f32 = 0.0f32;
    let mut earg: f32 = 0.0f32;
    let mut eps: f32 = 0.0f32;
    let mut eq: f32 = 0.0f32;
    let mut fri: f32 = 0.0f32;
    let mut frr: f32 = 0.0f32;
    let mut fthi: f32 = 0.0f32;
    let mut fthr: f32 = 0.0f32;
    let mut gt: f32 = 0.0f32;
    let mut i1: f32 = 0.0_f32;
    let mut i10: f32 = 0.0_f32;
    let mut i11: f32 = 0.0_f32;
    let mut i2: f32 = 0.0_f32;
    let mut i3: f32 = 0.0_f32;
    let mut i4: f32 = 0.0_f32;
    let mut i5: f32 = 0.0_f32;
    let mut i6: f32 = 0.0_f32;
    let mut i7: f32 = 0.0_f32;
    let mut i8: f32 = 0.0_f32;
    let mut i9: f32 = 0.0_f32;
    let mut kbar: f32 = 0.0f32;
    let mut kbar2: f32 = 0.0f32;
    let mut kbar3: f32 = 0.0f32;
    let mut lastbr: i32 = 0i32;
    let mut le: i32 = 0i32;
    let mut m: f32 = 0.0f32;
    let mut ne: i32 = 0i32;
    let mut or: f32 = 0.0f32;
    let mut part1: f32 = 0.0f32;
    let mut qi: f32 = 0.0f32;
    let mut qr: f32 = 0.0f32;
    let mut ra1: f32 = 0.0f32;
    let mut ra12: f32 = 0.0f32;
    let mut ra13: f32 = 0.0f32;
    let mut ra2: f32 = 0.0f32;
    let mut ra22: f32 = 0.0f32;
    let mut ra23: f32 = 0.0f32;
    let mut raa: f32 = 0.0f32;
    let mut raa2: f32 = 0.0f32;
    let mut raa3: f32 = 0.0f32;
    let mut raa4: f32 = 0.0f32;
    let mut raij: f32 = 0.0f32;
    let mut raij2: f32 = 0.0f32;
    let mut rwig: f32 = 0.0f32;
    let mut rwig2: f32 = 0.0f32;
    let mut st2: f32 = 0.0f32;
    let mut sth: f32 = 0.0f32;
    let mut tau: f32 = 0.0f32;
    let mut tau2: f32 = 0.0f32;
    let mut test1: f32 = 0.0f32;
    let mut test2: f32 = 0.0f32;
    let mut trm1: f32 = 0.0f32;
    let mut trm2: f32 = 0.0f32;
    let mut xa: f32 = 0.0f32;
    let mut __label: i32 = 0;
    'dispatch: loop {
        match __label {
            0 => {
                m = f32::sqrt(1.0_f32 - beta2);
                if k <= 0.0001 && m <= 0.0001 {
                    __label = 110;
                    continue 'dispatch;
                }
                kbar = 2.0_f32 *k *m *a / cbar;
                kbar2 = kbar*kbar;
                __label = 120;
                continue 'dispatch;
            }
            110 => {
                kbar = 0.0_f32;
                kbar2 = 0.0_f32;
                __label = 120;
            }
            120 => {
                xa = 0.5_f32 * (x1 + x2);
                dx = x2 - x1;
                a2 = a * a;
                eps = 0.001_f32 * a2;
                if eta == yb && zeta == zb {
                    __label = 130;
                    continue 'dispatch;
                }
                raij2 = (eta-yb).powi(2) + (zeta-zb).powi(2);
                raij = f32::sqrt(raij2);
                cth = (eta- yb) / raij;
                sth = (zeta-zb) / raij;
                if raij2 > a2 {
                    __label = 150;
                    continue 'dispatch;
                }
                __label = 140;
                continue 'dispatch;
            }
            130 => {
                raij = 0.0_f32;
                raij2 = 0.0_f32;
                cth = 1.0_f32;
                sth = 0.0_f32;
                __label = 140;
            }
            140 => {
                rwig2 = a2;
                __label = 160;
                continue 'dispatch;
            }
            150 => {
                rwig2 = raij2;
                __label = 160;
            }
            160 => {
                raa = f32::sqrt((xa -xij).powi(2) + beta2*rwig2);
                ct2 = cth*cth;
                st2 = 0.0_f32;
                if f32::abs(sth) > 0.0001 {
                    st2 = sth*sth;
                }
                rwig = f32::sqrt(rwig2);
                raa2 = raa * raa;
                raa3 = raa * raa2;
                raa4 = raa * raa3;
                capa = m - (xa- xij) / raa;
                delta = dx / raa;
                delta2 = delta * delta;
                earg = 0.0_f32;
                if kbar <= 0.0001 {
                    __label = 180;
                    continue 'dispatch;
                }
                earg = kbar * (m * (xa-xij) - raa) / (beta2 * a);
                qr = f32::cos(earg) / (4.0_f32 * dx);
                qi = f32::sin(earg) / (4.0_f32 * dx);
                __label = 190;
                continue 'dispatch;
            }
            180 => {
                qr = 1.0_f32 / (4.0_f32 * dx);
                qi = 0.0_f32;
                __label = 190;
            }
            190 => {
                if delta > test1 {
                    __label = 240;
                    continue 'dispatch;
                }
                i1 = delta / raa2;
                trm1 = beta2 * a * i1;
                fthr = a * qr * trm1;
                fthi = a * qi * trm1;
                if kbar <= 0.0001 {
                    __label = 210;
                    continue 'dispatch;
                }
                i4 = delta / raa;
                trm2 = kbar * i4;
                fthr = fthr - a * qi * trm2;
                fthi = fthi + a * qr * trm2;
                __label = 210;
            }
            210 => {
                if raij2 > (a2+eps) {
                    __label = 220;
                    continue 'dispatch;
                }
                frr = fthr;
                fri = fthi;
                __label = 370;
                continue 'dispatch;
            }
            220 => {
                i6 = delta / raa4;
                trm1 = -3.0_f32 * a2 * beta2*beta2 * i6;
                capdr = raij2 * qr * trm1;
                capdi = raij2 * qi * trm1;
                if kbar <= 0.0001 {
                    __label = 230;
                    continue 'dispatch;
                }
                i9 = delta / raa3;
                trm1 = trm1 + kbar2 * i1;
                trm2 = -3.0_f32 * a * beta2 * kbar * i9;
                capdr = raij2 * (qr * trm1 - qi * trm2);
                capdi = raij2 * (qr * trm2 + qi * trm1);
                __label = 230;
            }
            230 => {
                frr = fthr + capdr;
                fri = fthi + capdi;
                __label = 370;
                continue 'dispatch;
            }
            240 => {
                if delta > test2 {
                    __label = 320;
                    continue 'dispatch;
                }
                lastbr = 0;
                tau = (xa - xij) / raa;
                tau2 = tau * tau;
                i1 = delta * (1.0_f32 - (-1.0_f32+5.0_f32*tau2)*delta2/8.0_f32) / raa2;
                __label = 250;
            }
            250 => {
                trm1 = a * beta2 * i1;
                fthr = a * qr * trm1;
                fthi = a * qi * trm1;
                if kbar <= 0.0001 {
                    __label = 270;
                    continue 'dispatch;
                }
                if lastbr != 0 {
                    __label = 350;
                    continue 'dispatch;
                }
                delta3 = delta * delta2;
                i2 = -(tau * delta3) / (4.0_f32 * raa);
                i3 = delta3 / 12.0_f32;
                i4 = delta * (1.0_f32 + (-1.0_f32+3.0_f32*tau2)*delta2/12.0_f32) / raa;
                i5 = -(tau * delta3) / 6.0_f32;
                __label = 260;
            }
            260 => {
                trm1 = trm1 - (kbar2 * capa * i5) / (a * beta2);
                trm2 = kbar * (capa * i2 + i4 - i3*beta2*rwig2/(2.0_f32*raa3) );
                fthr = a * (qr * trm1 - qi * trm2);
                fthi = a * (qr * trm2 + qi * trm1);
                __label = 270;
            }
            270 => {
                if raij2 > (a2+eps) {
                    __label = 280;
                    continue 'dispatch;
                }
                frr = fthr;
                fri = fthi;
                __label = 370;
                continue 'dispatch;
            }
            280 => {
                kbar3 = kbar*kbar2;
                if lastbr != 0 {
                    __label = 340;
                    continue 'dispatch;
                }
                i6 = delta * (1.0_f32 + 5.0_f32*(-1.0_f32+7.0_f32*tau2)*delta2/24.0_f32) / raa4;
                __label = 290;
            }
            290 => {
                trm1 = -3.0_f32 * a2 * beta2*beta2 * i6;
                capdr = raij2 * qr * trm1;
                capdi = raij2 * qi * trm1;
                if kbar <= 0.0001 {
                    __label = 310;
                    continue 'dispatch;
                }
                if lastbr != 0 {
                    __label = 360;
                    continue 'dispatch;
                }
                i7 = -5.0_f32 * tau * delta3 / (12.0_f32 * raa3);
                i8 = delta3 / (12.0_f32 * raa2);
                i9 = delta * (1.0_f32 + (-1.0_f32+6.0_f32*tau2)*delta2/6.0_f32) / raa3;
                i10 = -delta3 * tau / (3.0_f32 * raa2);
                __label = 300;
            }
            300 => {
                trm1 = trm1 + kbar2 * (i1 + 3.0_f32 * capa * i10);
                trm2 = 3.0_f32*a*beta2 * kbar * (-capa*i7 +i8*beta2*rwig2/(2.0_f32*raa3) -i9) + kbar3 * capa * i2 / (a * beta2);
                capdr = raij2 * (qr * trm1 - qi * trm2);
                capdi = raij2 * (qr * trm2 + qi * trm1);
                __label = 310;
            }
            310 => {
                frr = fthr + capdr;
                fri = fthi + capdi;
                __label = 370;
                continue 'dispatch;
            }
            320 => {
                lastbr = 1;
                rwig = f32::sqrt(rwig2);
                ra12 = (x1 - xij).powi(2) + beta2 * rwig2;
                ra22 = (x2 - xij).powi(2) + beta2 * rwig2;
                ra1 = f32::sqrt(ra12);
                ra2 = f32::sqrt(ra22);
                i1 = ((x2-xij)/ra2 - (x1-xij)/ra1) / (beta2*rwig2);
                __label = 250;
                continue 'dispatch;
            }
            340 => {
                ra13 = ra1 * ra12;
                ra23 = ra2 * ra22;
                i6 = ((x2-xij)/ra23-(x1-xij)/ra13 + 2.0_f32*i1)/(3.0_f32*beta2*rwig2);
                __label = 290;
                continue 'dispatch;
            }
            350 => {
                part1 = 0.5_f32 * dx * (xa - xij);
                i2 = -((part1+raa2)/ra2 + (part1-raa2)/ra1)/ (beta2*rwig2);
                denom = x1 - xij + ra1;
                i11 = f32::ln(f32::abs((x2 - xij + ra2) / denom));
                i3 = i11 - 2.0_f32*(xa - xij)*i2 - raa2 * i1;
                deno4 = f32::sqrt(beta2) * rwig;
                arg1 = (x2 - xij) / deno4;
                arg2 = (x1 - xij) / deno4;
                i4 = (f32::atan(arg1) - f32::atan(arg2)) / deno4;
                i5 = 0.5_f32 * f32::ln(ra22 / ra12) - (xa - xij) * i4;
                __label = 260;
                continue 'dispatch;
            }
            360 => {
                i7 = -(1.0_f32/ra23 - 1.0_f32/ra13) / 3.0_f32 - (xa - xij) * i6;
                i8 = i1 - 2.0_f32 * (xa - xij) * i7 - raa2 * i6;
                i9 = ((x2-xij)/ra22-(x1-xij)/ra12 + i4) / (2.0_f32*beta2*rwig2);
                i10 = -((part1 + raa2)/ra22 + (part1 - raa2)/ra12 + (xa - xij) * i4) / (2.0_f32 * beta2 * rwig2);
                __label = 300;
                continue 'dispatch;
            }
            370 => {
                (*fzzr) = ct2 * fthr + st2 * frr;
                (*fzzi) = ct2 * fthi + st2 * fri;
                (*fyyr) = st2 * fthr + ct2 * frr;
                (*fyyi) = st2 * fthi + ct2 * fri;
                if cth == 0.0 || sth == 0.0 {
                    __label = 400;
                    continue 'dispatch;
                }
                (*fzyr) = cth * sth * (frr - fthr);
                (*fzyi) = cth * sth * (fri - fthi);
                __label = 410;
                continue 'dispatch;
            }
            400 => {
                (*fzyr) = 0.0_f32;
                (*fzyi) = 0.0_f32;
                __label = 410;
            }
            410 => {
                (*fyzr) = (*fzyr);
                (*fyzi) = (*fzyi);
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
    fn fzy2_matches_gfortran_oracle_bit_exact() {
        let mut out = String::new();
        // ---- CASE 1 ----
        {
            let mut a_xij: f32 = 2.750000_f32;
            let mut a_x1: f32 = 2.750000_f32;
            let mut a_x2: f32 = -1.250000_f32;
            let mut a_eta: f32 = 2.250000_f32;
            let mut a_zeta: f32 = 2.250000_f32;
            let mut a_yb: f32 = 3.250000_f32;
            let mut a_zb: f32 = -1.500000_f32;
            let mut a_a: f32 = -2.250000_f32;
            let mut a_beta2: f32 = -0.500000_f32;
            let mut a_cbar: f32 = 0.750000_f32;
            let mut a_k: f32 = -2.250000_f32;
            let mut a_fzzr: f32 = -1.000000_f32;
            let mut a_fzzi: f32 = -2.750000_f32;
            let mut a_fzyr: f32 = -2.500000_f32;
            let mut a_fzyi: f32 = 3.000000_f32;
            let mut a_fyzr: f32 = 3.000000_f32;
            let mut a_fyzi: f32 = 1.000000_f32;
            let mut a_fyyr: f32 = 3.750000_f32;
            let mut a_fyyi: f32 = 3.250000_f32;
            fzy2(a_xij, a_x1, a_x2, a_eta, a_zeta, a_yb, a_zb, a_a, a_beta2, a_cbar, a_k, &mut a_fzzr, &mut a_fzzi, &mut a_fzyr, &mut a_fzyi, &mut a_fyzr, &mut a_fyzi, &mut a_fyyr, &mut a_fyyi);
            out.push_str(&format!("CASE {:2}\n", 1));
            out.push_str(&format!("    FZZR({:4})={:08X}\n", 1, a_fzzr.to_bits()));
            out.push_str(&format!("    FZZI({:4})={:08X}\n", 1, a_fzzi.to_bits()));
            out.push_str(&format!("    FZYR({:4})={:08X}\n", 1, a_fzyr.to_bits()));
            out.push_str(&format!("    FZYI({:4})={:08X}\n", 1, a_fzyi.to_bits()));
            out.push_str(&format!("    FYZR({:4})={:08X}\n", 1, a_fyzr.to_bits()));
            out.push_str(&format!("    FYZI({:4})={:08X}\n", 1, a_fyzi.to_bits()));
            out.push_str(&format!("    FYYR({:4})={:08X}\n", 1, a_fyyr.to_bits()));
            out.push_str(&format!("    FYYI({:4})={:08X}\n", 1, a_fyyi.to_bits()));
        }
        // ---- CASE 2 ----
        {
            let mut a_xij: f32 = 1.250000_f32;
            let mut a_x1: f32 = 2.000000_f32;
            let mut a_x2: f32 = -1.000000_f32;
            let mut a_eta: f32 = -2.000000_f32;
            let mut a_zeta: f32 = -3.250000_f32;
            let mut a_yb: f32 = 3.500000_f32;
            let mut a_zb: f32 = -3.000000_f32;
            let mut a_a: f32 = 1.750000_f32;
            let mut a_beta2: f32 = 1.750000_f32;
            let mut a_cbar: f32 = -2.750000_f32;
            let mut a_k: f32 = 3.000000_f32;
            let mut a_fzzr: f32 = -1.000000_f32;
            let mut a_fzzi: f32 = -3.750000_f32;
            let mut a_fzyr: f32 = -0.500000_f32;
            let mut a_fzyi: f32 = 3.500000_f32;
            let mut a_fyzr: f32 = -1.750000_f32;
            let mut a_fyzi: f32 = 3.750000_f32;
            let mut a_fyyr: f32 = -2.000000_f32;
            let mut a_fyyi: f32 = 2.000000_f32;
            fzy2(a_xij, a_x1, a_x2, a_eta, a_zeta, a_yb, a_zb, a_a, a_beta2, a_cbar, a_k, &mut a_fzzr, &mut a_fzzi, &mut a_fzyr, &mut a_fzyi, &mut a_fyzr, &mut a_fyzi, &mut a_fyyr, &mut a_fyyi);
            out.push_str(&format!("CASE {:2}\n", 2));
            out.push_str(&format!("    FZZR({:4})={:08X}\n", 1, a_fzzr.to_bits()));
            out.push_str(&format!("    FZZI({:4})={:08X}\n", 1, a_fzzi.to_bits()));
            out.push_str(&format!("    FZYR({:4})={:08X}\n", 1, a_fzyr.to_bits()));
            out.push_str(&format!("    FZYI({:4})={:08X}\n", 1, a_fzyi.to_bits()));
            out.push_str(&format!("    FYZR({:4})={:08X}\n", 1, a_fyzr.to_bits()));
            out.push_str(&format!("    FYZI({:4})={:08X}\n", 1, a_fyzi.to_bits()));
            out.push_str(&format!("    FYYR({:4})={:08X}\n", 1, a_fyyr.to_bits()));
            out.push_str(&format!("    FYYI({:4})={:08X}\n", 1, a_fyyi.to_bits()));
        }
        // ---- CASE 3 ----
        {
            let mut a_xij: f32 = 2.750000_f32;
            let mut a_x1: f32 = 2.500000_f32;
            let mut a_x2: f32 = -2.500000_f32;
            let mut a_eta: f32 = 2.750000_f32;
            let mut a_zeta: f32 = 1.250000_f32;
            let mut a_yb: f32 = -2.000000_f32;
            let mut a_zb: f32 = -1.500000_f32;
            let mut a_a: f32 = 0.750000_f32;
            let mut a_beta2: f32 = 1.000000_f32;
            let mut a_cbar: f32 = -3.000000_f32;
            let mut a_k: f32 = 0.750000_f32;
            let mut a_fzzr: f32 = 1.750000_f32;
            let mut a_fzzi: f32 = -1.750000_f32;
            let mut a_fzyr: f32 = -3.250000_f32;
            let mut a_fzyi: f32 = -2.250000_f32;
            let mut a_fyzr: f32 = -2.000000_f32;
            let mut a_fyzi: f32 = 1.250000_f32;
            let mut a_fyyr: f32 = -1.750000_f32;
            let mut a_fyyi: f32 = -3.250000_f32;
            fzy2(a_xij, a_x1, a_x2, a_eta, a_zeta, a_yb, a_zb, a_a, a_beta2, a_cbar, a_k, &mut a_fzzr, &mut a_fzzi, &mut a_fzyr, &mut a_fzyi, &mut a_fyzr, &mut a_fyzi, &mut a_fyyr, &mut a_fyyi);
            out.push_str(&format!("CASE {:2}\n", 3));
            out.push_str(&format!("    FZZR({:4})={:08X}\n", 1, a_fzzr.to_bits()));
            out.push_str(&format!("    FZZI({:4})={:08X}\n", 1, a_fzzi.to_bits()));
            out.push_str(&format!("    FZYR({:4})={:08X}\n", 1, a_fzyr.to_bits()));
            out.push_str(&format!("    FZYI({:4})={:08X}\n", 1, a_fzyi.to_bits()));
            out.push_str(&format!("    FYZR({:4})={:08X}\n", 1, a_fyzr.to_bits()));
            out.push_str(&format!("    FYZI({:4})={:08X}\n", 1, a_fyzi.to_bits()));
            out.push_str(&format!("    FYYR({:4})={:08X}\n", 1, a_fyyr.to_bits()));
            out.push_str(&format!("    FYYI({:4})={:08X}\n", 1, a_fyyi.to_bits()));
        }
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/fzy2.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
