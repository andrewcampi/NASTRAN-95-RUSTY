//! Port of `vendor/nastran95/mis/snpdf.f` (`SUBROUTINE SNPDF`).
//!
//! Generated deterministically by **Rusty** (Etch Labs).
//! See the matching reasoning trace under `traces/` for every lifting decision.

#[allow(unused_mut, unused_variables, unused_assignments, clippy::all)]
/// Port of Fortran `SUBROUTINE SNPDF`.
pub fn snpdf(sl: f32, cl: f32, tl: f32, sgs: f32, cgs: f32, sgr: f32, cgr: f32, x0: f32, y0: f32, z0: f32, ee: f32, dij: &mut f32, beta: f32, cv: f32) {
    let mut acab: f32 = 0.0f32;
    let mut acbb: f32 = 0.0f32;
    let mut cab: f32 = 0.0f32;
    let mut cacb: f32 = 0.0f32;
    let mut cao: f32 = 0.0f32;
    let mut caoone: f32 = 0.0f32;
    let mut cave: f32 = 0.0f32;
    let mut cbb: f32 = 0.0f32;
    let mut cbi: f32 = 0.0f32;
    let mut clb: f32 = 0.0f32;
    let mut clcgs: f32 = 0.0f32;
    let mut clsgs: f32 = 0.0f32;
    let mut db2: f32 = 0.0f32;
    let mut dbx: f32 = 0.0f32;
    let mut dby: f32 = 0.0f32;
    let mut dbz: f32 = 0.0f32;
    let mut di2: f32 = 0.0f32;
    let mut do2: f32 = 0.0f32;
    let mut ex: f32 = 0.0f32;
    let mut ey: f32 = 0.0f32;
    let mut ez: f32 = 0.0f32;
    let mut onecbi: f32 = 0.0f32;
    let mut ricab: f32 = 0.0f32;
    let mut rimag: f32 = 0.0f32;
    let mut rix: f32 = 0.0f32;
    let mut riy: f32 = 0.0f32;
    let mut riz: f32 = 0.0f32;
    let mut romag: f32 = 0.0f32;
    let mut rox: f32 = 0.0f32;
    let mut roy: f32 = 0.0f32;
    let mut roz: f32 = 0.0f32;
    let mut slb: f32 = 0.0f32;
    let mut sqtlb: f32 = 0.0f32;
    let mut test1: f32 = 0.0f32;
    let mut test2: f32 = 0.0f32;
    let mut tlb: f32 = 0.0f32;
    let mut vby: f32 = 0.0f32;
    let mut vbz: f32 = 0.0f32;
    let mut viy: f32 = 0.0f32;
    let mut viz: f32 = 0.0f32;
    let mut voy: f32 = 0.0f32;
    let mut voz: f32 = 0.0f32;
    let mut vy: f32 = 0.0f32;
    let mut vz: f32 = 0.0f32;
    let mut ww: f32 = 0.0f32;
    let mut x0b: f32 = 0.0f32;
    let mut __label: i32 = 0;
    'dispatch: loop {
        match __label {
            0 => {
                // SNPDF CALCULATES THE STEADY PART OF THE INFLUENCE COEFFICIENT
                // MATRIX ELEMENTS
                test1 = 0.9999_f32;
                test2 = 0.0001_f32*ee;
                // ***  TEST1 AND TEST2  SERVE AS A MEASURE OF  'NEARNESS'  WITH
                // RESPECT TO THE BOUND-  AND TRAILING VORTICES RESPECTIVELY - SEE
                // TESTS BELOW
                // NOTE THAT THE MACH NUMBER EFFECT IS ACCOUNTED FOR BY STRETCHING
                // THE  X-COORDINATES AND THE  SWEEP ANGLE OF THE BOUND VORTEX LINE
                tlb = tl/beta;
                sqtlb = f32::sqrt(1.0_f32+(tlb).powi(2));
                slb = tlb/sqtlb;
                clb = 1.0_f32/sqtlb;
                cave = cv;
                clsgs = clb*sgs;
                clcgs = clb*cgs;
                ex = ee*tlb;
                ey = ee*cgs;
                ez = ee*sgs;
                x0b = x0/beta;
                rix = x0b+ ex;
                riy = y0 + ey;
                riz = z0 + ez;
                rimag = f32::sqrt((rix).powi(2) + (riy).powi(2) + (riz).powi(2));
                rox = x0b- ex;
                roy = y0 - ey;
                roz = z0 - ez;
                romag = f32::sqrt((rox).powi(2) + (roy).powi(2) + (roz).powi(2));
                cab = (rix*slb+ riy*clcgs + riz*clsgs)/rimag;
                cbb = (rox*slb+ roy*clcgs + roz*clsgs)/romag;
                cbi = -rix/rimag;
                cao = rox/romag;
                ricab = rimag*cab;
                dbx = rix - ricab*slb;
                dby = riy - ricab*clcgs;
                dbz = riz - ricab*clsgs;
                db2 = (dbx).powi(2) + (dby).powi(2) + (dbz).powi(2);
                di2 = (riy).powi(2) + (riz).powi(2);
                do2 = (roy).powi(2) + (roz).powi(2);
                acab = f32::abs(cab);
                acbb = f32::abs(cbb);
                // ***  THE FOLLOWING IS A TEST TO SEE IF THE RECEIVING POINT LIES ON
                // OR NEAR THE BOUND VORTEX  --  IF SO, THE CONTRIBUTION OF THE BOUND
                // VORTEX IS SET TO ZERO
                if acab > test1 {
                    __label = 30;
                    continue 'dispatch;
                }
                if acbb > test1 {
                    __label = 30;
                    continue 'dispatch;
                }
                cacb = (cab-cbb)/db2;
                __label = 60;
                continue 'dispatch;
            }
            30 => {
                if etch_f77_rt::arith_cmp(cab*cbb) < 0 {
                    __label = 40;
                } else {
                    __label = 50;
                }
                continue 'dispatch;
            }
            40 => {
                cacb = 0.0_f32;
                __label = 60;
                continue 'dispatch;
            }
            50 => {
                cacb = 0.5_f32*f32::abs((1.0_f32/(rimag).powi(2))-(1.0_f32/(romag).powi(2)));
                __label = 60;
            }
            60 => {
                vby = cacb*(dbx*clsgs - dbz*slb);
                vbz = cacb*(dby*slb - dbx*clcgs);
                // ***  TEST TO SEE IF THE RECEIVING POINT LIES ON OR NEAR THE
                // INBOARD TRAILING VORTEX  --  IF SO, THE CONTRIBUTION OF THE
                // INBOARD TRAILING VORTEX IS SET TO ZERO
                if di2 > test2 {
                    __label = 62;
                    continue 'dispatch;
                }
                viy = 0.0_f32;
                viz = 0.0_f32;
                __label = 64;
                continue 'dispatch;
            }
            62 => {
                onecbi = (1.0_f32-cbi)/di2;
                viy = onecbi*riz;
                viz = -onecbi*riy;
                __label = 64;
            }
            64 => {
                // ***  TEST TO SEE IF THE RECEIVING POINT LIES ON OR NEAR THE
                // OUTBOARD TRAILING VORTEX  --  IF SO, THE CONTRIBUTION OF THE
                // OUTBOARD TRAILING VORTEX IS SET TO ZERO
                if do2 > test2 {
                    __label = 66;
                    continue 'dispatch;
                }
                voy = 0.0_f32;
                voz = 0.0_f32;
                __label = 68;
                continue 'dispatch;
            }
            66 => {
                caoone = (1.0_f32+cao)/do2;
                voy = -caoone*roz;
                voz = caoone*roy;
                __label = 68;
            }
            68 => {
                vy = vby + viy + voy;
                vz = vbz + viz + voz;
                ww = vy*sgr - vz*cgr;
                *dij = ww*cave/25.132741_f32;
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
    fn snpdf_matches_gfortran_oracle_bit_exact() {
        let mut out = String::new();
        // ---- CASE 1 ----
        {
            let mut a_sl: f32 = -3.500000_f32;
            let mut a_cl: f32 = 3.000000_f32;
            let mut a_tl: f32 = -0.250000_f32;
            let mut a_sgs: f32 = -1.250000_f32;
            let mut a_cgs: f32 = -0.250000_f32;
            let mut a_sgr: f32 = -2.000000_f32;
            let mut a_cgr: f32 = -0.250000_f32;
            let mut a_x0: f32 = 2.000000_f32;
            let mut a_y0: f32 = -1.250000_f32;
            let mut a_z0: f32 = 1.250000_f32;
            let mut a_ee: f32 = 2.750000_f32;
            let mut a_dij: f32 = -3.250000_f32;
            let mut a_beta: f32 = -2.000000_f32;
            let mut a_cv: f32 = 3.750000_f32;
            snpdf(a_sl, a_cl, a_tl, a_sgs, a_cgs, a_sgr, a_cgr, a_x0, a_y0, a_z0, a_ee, &mut a_dij, a_beta, a_cv);
            out.push_str(&format!("CASE {:2}\n", 1));
            out.push_str(&format!("     DIJ({:4})={:08X}\n", 1, a_dij.to_bits()));
        }
        // ---- CASE 2 ----
        {
            let mut a_sl: f32 = 0.000000_f32;
            let mut a_cl: f32 = 2.750000_f32;
            let mut a_tl: f32 = -1.500000_f32;
            let mut a_sgs: f32 = -0.750000_f32;
            let mut a_cgs: f32 = 0.250000_f32;
            let mut a_sgr: f32 = -3.500000_f32;
            let mut a_cgr: f32 = 3.000000_f32;
            let mut a_x0: f32 = -2.250000_f32;
            let mut a_y0: f32 = 1.000000_f32;
            let mut a_z0: f32 = -2.500000_f32;
            let mut a_ee: f32 = -3.250000_f32;
            let mut a_dij: f32 = 1.000000_f32;
            let mut a_beta: f32 = -1.750000_f32;
            let mut a_cv: f32 = 3.000000_f32;
            snpdf(a_sl, a_cl, a_tl, a_sgs, a_cgs, a_sgr, a_cgr, a_x0, a_y0, a_z0, a_ee, &mut a_dij, a_beta, a_cv);
            out.push_str(&format!("CASE {:2}\n", 2));
            out.push_str(&format!("     DIJ({:4})={:08X}\n", 1, a_dij.to_bits()));
        }
        // ---- CASE 3 ----
        {
            let mut a_sl: f32 = -0.500000_f32;
            let mut a_cl: f32 = -2.750000_f32;
            let mut a_tl: f32 = 2.250000_f32;
            let mut a_sgs: f32 = -1.000000_f32;
            let mut a_cgs: f32 = 3.250000_f32;
            let mut a_sgr: f32 = -0.250000_f32;
            let mut a_cgr: f32 = 1.750000_f32;
            let mut a_x0: f32 = 1.750000_f32;
            let mut a_y0: f32 = -1.000000_f32;
            let mut a_z0: f32 = -2.250000_f32;
            let mut a_ee: f32 = 2.000000_f32;
            let mut a_dij: f32 = -1.000000_f32;
            let mut a_beta: f32 = 0.750000_f32;
            let mut a_cv: f32 = 2.500000_f32;
            snpdf(a_sl, a_cl, a_tl, a_sgs, a_cgs, a_sgr, a_cgr, a_x0, a_y0, a_z0, a_ee, &mut a_dij, a_beta, a_cv);
            out.push_str(&format!("CASE {:2}\n", 3));
            out.push_str(&format!("     DIJ({:4})={:08X}\n", 1, a_dij.to_bits()));
        }
        let golden_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../parity/golden/snpdf.txt");
        let golden = std::fs::read_to_string(golden_path).expect("oracle golden must exist");
        assert_eq!(out, golden, "Rust output must match gfortran oracle bit-for-bit");
    }
}
